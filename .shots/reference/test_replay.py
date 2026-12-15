"""Reject a different clock, changed inputs or mismatched interaction steps."""
import unittest

from replay import enable_loop_sync, plan
from native_capture import CaptureError


class ReplayTests(unittest.TestCase):
    def setUp(self):
        self.fields = ['page=Button', 'section=Usage', 'preview=component',
                       'theme=light', 'motion=full', 'input=move:20,10 wait:32']
        self.native = dict(request=dict(lines=self.fields), capture=dict(
            frames=dict(count=4, fps=60, clock='gpui-test-dispatcher'),
            logical_size_px=dict(width=40, height=20), dpr=2, settle_ms=0))
        self.csv = ('frame,step,elapsed_us\n0000.png,0,0\n0001.png,1,16666\n'
                    '0002.png,2,33333\n0003.png,2,50000\n')

    def test_pinned_demo(self):
        job = plan(self.native, self.csv)
        self.assertEqual(job['demo'], 'button/basic')
        self.assertEqual(job['actions'], ['move:20,10', 'wait:32'])
        self.assertEqual(job['frames'][-1], ['0003.png', '2', '50000'])

    def test_only_passive_full_motion_loops_can_be_remounted(self):
        job = dict(demo='progress-bar/indeterminate', motion='full',
                   actions=['move:-1,-1', 'exit', 'wait:1700'])
        for change in (dict(motion='reduce'), dict(demo='button/basic'),
                       dict(actions=['click:10,10', 'wait:1700'])):
            invalid = {**job, **change}
            with self.assertRaisesRegex(ValueError, 'full-motion loop'):
                enable_loop_sync(invalid)
            self.assertNotIn('syncLoop', invalid)
        enable_loop_sync(job)
        self.assertTrue(job['syncLoop'])

    def test_replay_preserves_the_native_stage(self):
        self.assertEqual(plan(self.native, self.csv)['stage'], 'dotted')
        self.native['capture']['stage'] = 'plain'
        self.assertEqual(plan(self.native, self.csv)['stage'], 'plain')
        self.native['capture']['stage'] = 'unknown'
        with self.assertRaisesRegex(ValueError, 'stage'):
            plan(self.native, self.csv)

    def test_skeleton_loops_are_limited_to_tagged_passive_examples(self):
        for demo in ('basic', 'animation-types', 'grid', 'single-shimmer',
                     'list', 'text-content', 'user-profile'):
            job = dict(demo='skeleton/' + demo, motion='full',
                       actions=['move:-1,-1', 'exit', 'wait:2100'])
            enable_loop_sync(job)
            self.assertTrue(job['syncLoop'])
        for change in (dict(demo='skeleton/loading'), dict(motion='reduce'),
                       dict(actions=['move:1,1', 'exit', 'wait:2100'])):
            with self.assertRaises(ValueError):
                enable_loop_sync({**job, **change})

    def test_text_insertion_keeps_the_native_step_and_rejects_unknown_syntax(self):
        self.fields[0:2] = ['page=Text Field', 'section=Validation']
        self.fields[-1] = 'input=type:a_2 wait:32'
        job = plan(self.native, self.csv)
        self.assertEqual(job['demo'], 'textfield/validation')
        self.assertEqual(job['actions'], ['type:a_2', 'wait:32'])
        for token in ['type:', 'type:a:b', 'type:hello!', 'type:a+b']:
            self.fields[-1] = f'input={token} wait:32'
            with self.assertRaisesRegex(ValueError, 'unsupported input'):
                plan(self.native, self.csv)

    def test_keyboard_steps_preserve_timestamps_and_modifiers(self):
        for token, code, number, modifiers in [('tab', 'Tab', 9, 0), ('shift-tab', 'Tab', 9, 8),
                                                ('space', 'Space', 32, 0), ('down', 'ArrowDown', 40, 0)]:
            self.fields[-1] = f'input=key:{token} wait:32'
            job = plan(self.native, self.csv)
            self.assertEqual(job['keyboard'], {'1': dict(key=' ' if token == 'space' else code,
                                                         code=code, windowsVirtualKeyCode=number,
                                                         modifiers=modifiers)})
            self.assertEqual(job['frames'][1], ['0001.png', '1', '16666'])

    def test_rejects_unsupported_steps_and_specimens(self):
        self.fields[-1] = 'input=key:cmd-q wait:32'
        with self.assertRaisesRegex(ValueError, 'unsupported input'):
            plan(self.native, self.csv)
        self.fields[-1] = 'input=key:tab wait:32'
        self.fields.append('specimen=a')
        with self.assertRaisesRegex(ValueError, 'component preview'):
            plan(self.native, self.csv)

    def test_rejects_stale_or_duplicate_frames(self):
        with self.assertRaises(CaptureError):
            plan(self.native, self.csv.replace('33333', '33332'))
        with self.assertRaisesRegex(ValueError, 'frame name'):
            plan(self.native, self.csv.replace('0003.png', '0001.png'))
        with self.assertRaisesRegex(ValueError, 'count'):
            plan(self.native, self.csv.rsplit('0003', 1)[0])


if __name__ == "__main__":
    unittest.main()
