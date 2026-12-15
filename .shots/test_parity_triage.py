"""Focused positive and negative fixtures for the development triage reader."""
from pathlib import Path
import json
import tempfile
import unittest

import parity_triage as triage


class TriageTests(unittest.TestCase):
    def test_output_cannot_replace_baseline_batches_or_other_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            batch = root / 'batch.json'
            for source in [batch, root / 'tagged-360x640.json', root / 'supplemental-1024x681.json']:
                with self.assertRaisesRegex(ValueError, 'capture report'):
                    triage.check_output(source, root, [batch])
            other = root / 'evidence.json'
            other.write_text('{"status":"measured-gap"}', encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'not a triage report'):
                triage.check_output(other, root, [])
            report = root / 'triage.json'
            triage.check_output(report, root, [])
            report.write_text(json.dumps(dict(purpose=triage.PURPOSE)), encoding='utf-8')
            triage.check_output(report, root, [])

    def test_layout_is_bound_to_viewport_and_reference_digest(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            directory = root / 'tagged-360x640'
            directory.mkdir()
            doc = dict(corpus='tagged', version='3.2.7',
                       viewport=dict(width=360, height=640, deviceScaleFactor=2),
                       results=[dict(theme='light', id='button/full-width', sha256='abc',
                                     stable=True, scrollWidth=400, boxes=[])])
            path = directory / 'manifest.json'
            path.write_text(json.dumps(doc), encoding='utf-8')
            layouts = triage.reference_layouts(root)
            key = ('tagged', '360x640', 'light', 'button/full-width')
            self.assertTrue(layouts[(*key, 'abc')]['horizontalOverflow'])
            self.assertNotIn((*key, 'other'), layouts)
            doc['viewport']['width'] = 640
            path.write_text(json.dumps(doc), encoding='utf-8')
            triage.read.cache_clear()
            with self.assertRaisesRegex(ValueError, 'incompatible reference layout'):
                triage.reference_layouts(root)

    def test_duplicate_mapping_is_not_silently_overwritten(self):
        with self.assertRaisesRegex(ValueError, 'duplicate key'):
            triage.unique([('field/a', 'field/b'), ('field/a', 'field/c')])

    def test_supplemental_history_cannot_be_promoted_or_reassigned(self):
        path = triage.EVIDENCE / 'local-compositions.json'
        rows = list(triage.batches(path))
        self.assertTrue(rows)
        self.assertTrue(all(row['corpus'] == 'supplemental' for *_, row in rows))
        doc = json.loads(path.read_text(encoding='utf-8'))
        first = next(iter(doc['cases'].values()))
        first['sourceSHA256'] = '0' * 64
        with tempfile.TemporaryDirectory() as directory:
            bad = Path(directory) / 'bad.json'
            bad.write_text(json.dumps(doc), encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'mismatched supplemental'):
                list(triage.batches(bad))

    def test_build_requires_all_three_identifiers(self):
        identity = dict(inputsSha256='source', nativeBinarySha256='binary', artifactSha256='wasm')
        self.assertEqual(triage.build_status(identity, identity), 'local-build-match')
        for key in identity:
            self.assertEqual(triage.build_status({**identity, key: 'other'}, identity), 'obsolete')
            self.assertEqual(triage.build_status({**identity, key: None}, identity), 'unidentified')

    def test_no_join_across_states_or_dimensions(self):
        config = dict(motion='reduce', stage='plain', theme='dark',
                      viewport=dict(width=360., height=640., deviceScaleFactor=2, mobile=False))
        spec = dict(section='select/usage', state='rest', configuration=config)
        link = triage.resting_link(spec)
        self.assertEqual(link, 'select/usage/360x640/dark/rest')
        self.assertIsNone(triage.resting_link(dict(spec, state='pointer-sequence')))
        for change in [dict(motion='full'), dict(theme='light'), dict(stage='dotted'),
                       dict(viewport=dict(config['viewport'], deviceScaleFactor=1)),
                       dict(viewport=dict(config['viewport'], width=640))]:
            self.assertNotEqual(link, triage.resting_link(dict(spec, configuration={**config, **change})))

    def test_mismatched_or_missing_references_are_flagged(self):
        a = dict(candidate='button/basic', corpus='tagged', referenceSHA256='a')
        flags, _ = triage.summarize([a], 'button/basic')
        self.assertNotIn('conflicting-mapping', flags)
        self.assertIn('missing-nativeWeb', flags)
        for b in [dict(a, candidate='button/usage'), dict(a, referenceSHA256='b')]:
            self.assertIn('conflicting-mapping', triage.summarize([a, b], 'button/basic')[0])
        self.assertIn('missing-observation', triage.summarize([], None)[0])
        self.assertIn('no-tagged-mapping', triage.summarize([dict(a, corpus='supplemental')], None)[0])

    def test_stale_file_and_conflicting_run(self):
        with tempfile.TemporaryDirectory() as directory:
            file = Path(directory) / 'test.json'
            file.write_text('{"runs":{"select/usage/press":{"theme":"dark"}}}', encoding='utf-8')
            ref = dict(path=str(file), run='select/usage/press', sha256=triage.sha(file))
            row = dict(port=dict(module='select', gallerySection='Usage'),
                       id=ref['run'], state='press', status='measured-gap',
                       upstream=dict(tag=triage.PINNED_RELEASE), configuration=dict(theme='light'),
                       evidence=dict(native=[ref]))
            def flags():
                return triage.interaction(row, {'select/usage'}, {})['flags']
            self.assertIn('conflicting-theme', flags())
            self.assertIn('missing-native', flags())
            row['configuration']['theme'] = 'dark'
            self.assertNotIn('conflicting-theme', flags())
            self.assertNotIn('missing-native', flags())
            ref['run'] = 'missing'
            self.assertIn('unresolved-run', flags())
            ref['sha256'] = 'other'
            self.assertIn('stale-native-file', flags())
            self.assertIn('missing-native', flags())

    def test_delta_requires_identical_reference_and_current_output(self):
        a = dict(corpus='tagged', referenceSHA256='proof', nativeWeb=dict(absoluteError=10))
        b = dict(a, build='local-build-match', nativeWeb=dict(absoluteError=4))
        case = dict(section='select/usage', viewport='360x640', observations=[a,b], flags=[])
        stats = triage.deltas({'case':case})
        self.assertEqual(stats['all']['nativeWeb'], dict(before=10, after=4, cases=1, better=1))
        b['referenceSHA256'] = 'other'
        self.assertFalse(triage.deltas({'case':case}))
        b.update(referenceSHA256='proof', build='obsolete')
        self.assertFalse(triage.deltas({'case':case}))


if __name__ == '__main__':
    unittest.main()
