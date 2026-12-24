"""The changed-files check may run too much, but must never miss a mapping."""
from pathlib import Path
import subprocess
import unittest

import check_changed as check

ROOT = Path(__file__).resolve().parent.parent
SUITES = {p.name: p.read_text(encoding='utf-8') for p in (ROOT / check.TESTS).glob('suite_*.rs')}
ALL = ['fmt', 'scripts', 'parity', 'regen', 'isolation', 'deny', 'clippy']


class PlanTests(unittest.TestCase):
    def packages(self, *paths):
        return [name for name, suites in check.plan(paths, SUITES)[1] if suites is None]

    def test_component_source_runs_every_component_suite_and_the_dependents(self):
        checks, tests, _ = check.plan(['crates/herogpui-components/src/button.rs'], SUITES)
        self.assertEqual(checks, ['fmt', 'parity', 'regen', 'clippy'])
        self.assertEqual(tests, [(name, None) for name in
                                 ('herogpui-components', 'herogpui', 'herogpui-gallery', *check.EXAMPLES)])

    def test_lower_crates_reach_every_crate_above_them(self):
        self.assertEqual(self.packages('crates/herogpui-core/src/color.rs')[0], 'herogpui-core')
        self.assertIn('herogpui-gallery', self.packages('crates/herogpui-theme/src/layout.rs'))

    def test_a_test_module_runs_only_the_suite_that_links_it(self):
        tests = check.plan([check.TESTS + 'buttons.rs'], SUITES)[1]
        self.assertEqual(tests, [('herogpui-components', ['suite_controls'])])
        tests = check.plan([check.TESTS + 'suite_fields.rs'], SUITES)[1]
        self.assertEqual(tests, [('herogpui-components', ['suite_fields'])])

    def test_every_test_module_maps_to_a_suite(self):
        modules = [p.name for p in (ROOT / check.TESTS).glob('*.rs') if p.name not in SUITES]
        self.assertGreater(len(modules), 50)
        self.assertEqual([m for m in modules if not check.suites_of(m, SUITES)], [])

    def test_shared_harness_and_unlinked_tests_run_every_suite(self):
        every = sorted(Path(name).stem for name in SUITES)
        self.assertEqual(check.plan([check.TESTS + 'harness/mod.rs'], SUITES)[1],
                         [('herogpui-components', every)])
        for name in ('harness/not_linked.rs', 'not_linked.rs'):
            self.assertEqual(self.packages(check.TESTS + name), ['herogpui-components'])

    def test_build_inputs_and_unknown_paths_run_everything(self):
        for path in ('Cargo.lock', '.cargo/config.toml', 'gallery/Cargo.toml', 'crates/herogpui-core/Cargo.toml',
                     '.shots/run-tests.sh', 'something/new.xyz', 'crates/brand-new/src/lib.rs'):
            with self.subTest(path=path):
                checks, tests, _ = check.plan([path], SUITES)
                self.assertEqual(checks, ALL)
                self.assertEqual([name for name, _ in tests], check.DEPENDENTS['herogpui-core'])

    def test_every_tracked_path_selects_something(self):
        tracked = subprocess.run(['git', 'ls-files', '-z'], cwd=ROOT, capture_output=True,
                                 text=True, encoding='utf-8', check=True).stdout.split('\0')
        for path in filter(None, tracked):
            checks, tests, _ = check.plan([path], SUITES)
            self.assertTrue(checks or tests, path)

    def test_crate_table_matches_the_workspace(self):
        crates = {p.parent.name for p in (ROOT / 'crates').glob('*/Cargo.toml')}
        self.assertEqual(set(check.DEPENDENTS), crates)

    def test_examples_table_matches_the_workspace_and_runs_their_tests(self):
        names = {p.parent.name for p in (ROOT / 'examples').glob('*/Cargo.toml')}
        self.assertEqual(set(check.EXAMPLES), {'herogpui-example-' + name for name in names})
        self.assertEqual(self.packages('examples/form/tests/actions.rs'), ['herogpui-example-form'])
        self.assertIn('herogpui-example-form', self.packages('crates/herogpui/src/lib.rs'))

    def test_the_source_scan_runs_for_every_crate_it_reads(self):
        for path in ('gallery/src/app.rs', 'crates/herogpui/src/lib.rs', 'crates/herogpui-web/src/lib.rs'):
            tests = check.plan([path], SUITES)[1]
            self.assertIn(('herogpui-components', ['suite_foundations']), tests, path)

    def test_what_is_left_to_ci_is_named(self):
        paths = ['gallery/src/app.rs', 'web/src/x.tsx', '.shots/rebuild.ps1']
        tests = check.plan(paths, SUITES)[1]
        self.assertEqual(len(check.not_run(paths, tests, False)), 4)
        self.assertEqual(len(check.not_run(paths, tests, True)), 3)
        self.assertEqual(len(check.not_run(paths, tests, True, web_ready=False)), 4)
        self.assertEqual(check.not_run(['docs/agents/gallery.md'], [], False), [])

    def test_a_changed_script_runs_its_self_test(self):
        read = lambda path: (ROOT / path).read_text(encoding='utf-8')
        self.assertEqual(check.self_tests(['.shots/design_audit.py', '.shots/lint.sh', '.shots/seed_target.py',
                                           '.shots/check_changed.py'], read),
                         ['.shots/design_audit.py', '.shots/lint.sh'])

    def test_the_sweep_is_skipped_unless_asked_for(self):
        for sweep in (False, True):
            _, builds = check.commands(*check.plan(['gallery/src/app.rs'], SUITES, sweep))
            argv = next(argv for _, argv, _ in builds if 'herogpui-gallery' in argv)
            self.assertEqual(argv[-2:] == ['--skip', check.SWEEP], not sweep)


if __name__ == '__main__':
    unittest.main()
