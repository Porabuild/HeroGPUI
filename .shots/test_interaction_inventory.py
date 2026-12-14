"""Evidence freshness regressions, using isolated source/artifact fixtures."""
from copy import deepcopy
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import interaction_inventory as inventory

SOURCE_SNAPSHOT = inventory.source_snapshot


class InventoryTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.examples = {'button': [{'heading': 'Usage', 'code': 'Button::new("a")', 'description': 'One'}]}
        for path, data in ((inventory.EXAMPLES, self.examples),
                           (inventory.REFERENCE, {'button': {'version': '3.2.7'}}),
                           (inventory.CATALOG, {'components': {'button': {}}})):
            self.write_json(path, data)
        self.snapshot = {'sha256': 'initial', 'files': {'button.rs': 'first'}}
        self.mock = patch.object(inventory, 'source_snapshot', side_effect=lambda root: deepcopy(self.snapshot))
        self.mock.start()
        self.addCleanup(self.mock.stop)
        self.old = {'schema_version': 1, 'gallery_sections': {}, 'upstream': {'target_tag': 'v3.2.7'}}

    def write_json(self, path, data):
        path = self.root / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(data))

    def current(self):
        return inventory.refresh_gallery(self.old, self.root)

    def test_hashed_driver_files_have_identical_checkout_bytes(self):
        checkout = self.root / 'checkout'
        checkout.mkdir()
        attributes = Path(__file__).resolve().parents[1] / '.gitattributes'
        (checkout / '.gitattributes').write_bytes(attributes.read_bytes())
        (checkout / 'control.ps1').write_bytes(b'Write-Host "control"\r\n')
        (checkout / 'run-tests.sh').write_bytes(b'#!/bin/bash\nexit 0\n')
        for path in ('Cargo.lock', 'index.html', 'OFL.txt', 'icon.svg', 'pnpm-lock.yaml', 'run.json'):
            (checkout / path).write_bytes(b'hashed input\n')

        def git(*args):
            return subprocess.run(['git', '-C', str(checkout), *args], check=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout

        git('init', '-q')
        git('-c', 'core.autocrlf=false', 'add', '.')
        for path in ('.gitattributes', 'control.ps1', 'run-tests.sh',
                     'Cargo.lock', 'index.html', 'OFL.txt', 'icon.svg', 'pnpm-lock.yaml', 'run.json'):
            with self.subTest(path=path):
                unix = git('-c', 'core.autocrlf=false', 'cat-file', '--filters', ':' + path)
                windows = git('-c', 'core.autocrlf=true', 'cat-file', '--filters', ':' + path)
                self.assertEqual(unix, windows)
                self.assertEqual(unix, (checkout / path).read_bytes())

    def test_refresh_is_idempotent_and_keeps_reviewed_sections(self):
        self.old = self.current()
        self.old['gallery_sections']['button'][0]['status'] = 'specified'
        self.assertEqual(self.current(), self.old)

    def test_refresh_seeds_each_gallery_section_as_unreviewed_specimen(self):
        current = self.current()
        self.assertEqual(len(current['specimens']), 1)
        specimen = current['specimens'][0]
        self.assertEqual(specimen['id'], 'gallery/button/usage')
        self.assertEqual(specimen['status'], 'unreviewed')
        self.assertEqual(specimen['scope'], 'gallery-section')
        self.assertEqual(specimen['port']['gallerySection'], 'Usage')
        self.assertIsNone(specimen['upstream']['source'])
        self.assertEqual(specimen['evidence'], {
            'upstream': [], 'native': [], 'wasm': [], 'tests': [],
        })

    def test_manual_specimens_survive_gallery_refresh(self):
        self.old = self.current()
        manual = {'id': 'button/primary/keyboard-focus', 'status': 'specified'}
        self.old['specimens'].insert(0, manual)
        current = self.current()
        self.assertEqual(current['specimens'][0], manual)
        self.assertEqual(len(current['specimens']), 2)

    def test_description_or_import_changes_invalidate_even_with_same_code(self):
        self.old = self.current()
        self.old['gallery_sections']['button'][0]['status'] = 'verified'
        for key, value in [('description', 'Changed'), ('imports', 'use herogpui::Button;')]:
            rows = deepcopy(self.examples)
            rows['button'][0][key] = value
            self.write_json(inventory.EXAMPLES, rows)
            row = self.current()['gallery_sections']['button'][0]
            self.assertEqual(row['status'], 'unreviewed')
            self.assertEqual(row['history'][-1]['status'], 'verified')
            self.assertEqual(row['code_sha256'], self.old['gallery_sections']['button'][0]['code_sha256'])

    def test_source_change_invalidates_specimen_and_retains_evidence(self):
        self.old = self.current()
        self.old['specimens'] = [{'id': 'button/light', 'status': 'verified', 'evidence': {'native': ['retained']}}]
        self.snapshot['sha256'] = 'changed'
        current = self.current()
        self.assertEqual(current['specimens'][0]['status'], 'implemented-unverified')
        self.assertEqual(current['specimens'][0]['review_history'][0]['status'], 'verified')
        self.assertEqual(current['specimens'][0]['evidence']['native'], ['retained'])
        self.assertEqual(inventory.refresh_gallery(current, self.root), current)

    def test_removed_sections_are_retained_once_as_history(self):
        self.old = self.current()
        self.write_json(inventory.EXAMPLES, {'button': [{'heading': 'Replacement', 'code': 'new'}]})
        current = self.current()
        self.assertEqual(current['retired_gallery_sections']['button'][0]['heading'], 'Usage')
        self.assertEqual(inventory.refresh_gallery(current, self.root), current)

    def test_empty_missing_and_duplicate_sections_fail(self):
        for data in ({}, {'other': self.examples['button']}, {'button': []},
                     {'button': self.examples['button'] * 2}):
            self.write_json(inventory.EXAMPLES, data)
            with self.assertRaises(ValueError):
                self.current()

    def test_wrong_reference_version_fails(self):
        self.write_json(inventory.REFERENCE, {'button': {'version': '3.2.5'}})
        with self.assertRaisesRegex(ValueError, 'version'):
            self.current()

    def test_verified_requires_current_files_for_all_surfaces(self):
        current = self.current()
        evidence_file = self.root / 'capture.png'
        evidence_file.write_bytes(b'fixture evidence')
        record = {'path': 'capture.png', 'sha256': inventory.digest(evidence_file.read_bytes())}
        specimen = {'id': 'button/light', 'status': 'verified', 'verified_snapshot': current['verification_sha256'],
                    'evidence': {name: [record] for name in ('upstream', 'native', 'wasm', 'tests')}}
        current['specimens'] = [specimen]
        inventory.validate_specimens(current, self.root)
        for surface in specimen['evidence']:
            broken = deepcopy(current)
            broken['specimens'][0]['evidence'][surface] = []
            with self.assertRaisesRegex(ValueError, 'missing'):
                inventory.validate_specimens(broken, self.root)
        evidence_file.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'stale'):
            inventory.validate_specimens(current, self.root)

    def test_verified_run_must_resolve_and_match_the_requested_state(self):
        current = self.current()
        path = self.root / 'recording.json'
        ref = {'path': path.name, 'run': 'button/usage/press'}
        state = dict(theme='dark', viewport={'width': 360}, motion='full', fps=60)
        current['specimens'] = [dict(
            id='button/usage/press', status='verified', port=dict(gallerySection='Usage'),
            verified_snapshot=current['verification_sha256'], configuration=state,
            evidence={k: [ref] for k in ('upstream', 'native', 'wasm', 'tests')})]

        def validate(run):
            path.write_text(json.dumps({'runs': {'button/usage/press': run}}))
            ref['sha256'] = inventory.digest(path.read_bytes())
            inventory.validate_specimens(current, self.root)

        validate(dict(state, section='Usage'))
        validate([state, state])
        for value in (None, True, {}, [], [None], 'unrelated'):
            with self.assertRaisesRegex(ValueError, 'unresolved-run'):
                validate(value)
        for field, value in [('theme', 'light'), ('section', 'Sizes'), ('fps', 120),
                             ('motion', 'reduce'), ('viewport', {'width': 1024})]:
            with self.assertRaisesRegex(ValueError, 'conflicting-' + field):
                validate([state, {field: value}])
        for name in ('', None, 'missing'):
            ref['run'] = name
            with self.assertRaisesRegex(ValueError, 'unresolved-run'):
                validate(state)

    def test_run_paths_reject_ambiguous_and_duplicate_keys(self):
        run = {'fps': 60}
        self.assertEqual(inventory.evidence_run({'runs': {'a/b': {'c.d': run}}}, 'a/b/c.d'), run)
        for doc in ({'a/b': run, 'a': {'b': run}}, {'a/b': run, 'runs': {'a/b': run}}):
            with self.assertRaisesRegex(ValueError, 'ambiguous'):
                inventory.evidence_run(doc, 'a/b')
        with self.assertRaisesRegex(ValueError, 'duplicate key'):
            json.loads('{"runs": {}, "runs": {}}', object_pairs_hook=inventory.unique)

    def test_duplicate_unknown_status_and_wrong_snapshot_fail(self):
        current = self.current()
        for rows in ([{'id': 'same', 'status': 'specified'}] * 2,
                     [{'id': 'a', 'status': 'looks-fine'}],
                     [{'id': 'a', 'status': 'verified', 'verified_snapshot': 'wrong'}]):
            current['specimens'] = rows
            with self.assertRaises(ValueError):
                inventory.validate_specimens(current, self.root)

    def test_real_snapshot_includes_gallery_manifest_preview_host_and_assets(self):
        self.write_input_files()
        paths = ('crates/herogpui-components/src/button.rs',
                 'web/src/components/preview/gallery-frame.tsx',
                 'gallery/assets/icon.svg', 'crates/herogpui-web/fonts/font.ttf',
                 'gallery/Cargo.toml', '.shots/control.ps1', '.shots/run-tests.sh',
                 '.shots/parity_report.py', '.shots/ax_dump.swift', '.shots/reference/capture.mjs',
                 '.shots/reference/supplemental/button/press-handler.tsx',
                 '.shots/reference/candidates.json', '.shots/reference/sources.py')
        for name in paths:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('original')
        previous = SOURCE_SNAPSHOT(self.root)
        for name in paths:
            (self.root / name).write_text('modified')
            current = SOURCE_SNAPSHOT(self.root)
            self.assertNotEqual(current['sha256'], previous['sha256'], name)
            previous = current

    def test_snapshot_ignores_build_output_directories(self):
        self.write_input_files()
        source = self.root / 'crates/herogpui-components/src/button.rs'
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text('source')
        previous = SOURCE_SNAPSHOT(self.root)
        artifact = self.root / 'crates/herogpui-components/target/debug/build/out/generated.rs'
        artifact.parent.mkdir(parents=True, exist_ok=True)
        artifact.write_text('generated')
        self.assertEqual(SOURCE_SNAPSHOT(self.root), previous)

    def write_input_files(self):
        for name in inventory.INPUT_FILES:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('fixture')

    def test_write_failure_preserves_original_inventory(self):
        path = self.root / 'evidence.json'
        path.write_bytes(b'{"original": true}')
        with patch.object(inventory.os, 'fsync', side_effect=OSError('simulated full disk')):
            with self.assertRaises(OSError):
                inventory.write_json_atomic(path, {'new': 'content'})
        self.assertEqual(path.read_bytes(), b'{"original": true}')
        self.assertEqual(list(self.root.glob('.evidence.json.*')), [])
        inventory.write_json_atomic(path, {'new': 'content'})
        self.assertEqual(inventory.read_json(path), {'new': 'content'})

    def upstream_fixture(self):
        directories = [self.root / name for name in ('target', 'baseline')]
        for directory, version in zip(directories, ('3.2.7', '3.2.5')):
            package = directory / 'packages/react/package.json'
            package.parent.mkdir(parents=True)
            package.write_text(json.dumps({'version': version}))
            source = directory / 'packages/react/src/button.tsx'
            source.parent.mkdir(parents=True)
            source.write_text(version)
        target, baseline = directories
        demo = target / 'apps/docs/src/demos/en/button/basic.tsx'
        demo.parent.mkdir(parents=True)
        demo.write_text('default example')
        current = self.current()
        current['upstream']['baseline_tag'] = 'v3.2.5'
        current['source_change_roots'] = ['packages/react/src']
        current['source_changes'] = []
        current['upstream_demos'] = {}
        return inventory.refresh_upstream(current, target, baseline), target, baseline

    def test_upstream_change_invalidates_review_even_with_unchanged_local_sources(self):
        current, target, baseline = self.upstream_fixture()
        current['specimens'] = [{'id': 'button/light', 'status': 'verified',
                                'verified_snapshot': current['verification_sha256'], 'evidence': {}}]
        original = current['verification_sha256']
        (target / 'packages/react/src/button.tsx').write_text('changed upstream')
        changed = inventory.refresh_upstream(current, target, baseline)
        self.assertNotEqual(changed['verification_sha256'], original)
        self.assertEqual(changed['specimens'][0]['status'], 'implemented-unverified')
        self.assertEqual(changed['specimens'][0]['review_history'][0]['status'], 'verified')
        inventory.validate_specimens(changed, self.root)

    def test_removed_upstream_records_keep_review_history_once(self):
        current, target, baseline = self.upstream_fixture()
        current['source_changes'][0]['evidence'] = 'source review'
        current['upstream_demos']['button'][0]['evidence'] = 'demo review'
        (target / 'packages/react/src/button.tsx').write_text('3.2.5')
        (target / 'apps/docs/src/demos/en/button/basic.tsx').unlink()
        (target / 'apps/docs/src/demos/en/button/replacement.tsx').write_text('replacement')
        changed = inventory.refresh_upstream(current, target, baseline)
        self.assertEqual(changed['retired_source_changes'][0]['evidence'], 'source review')
        self.assertEqual(changed['retired_upstream_demos']['button'][0]['evidence'], 'demo review')
        self.assertEqual(inventory.refresh_upstream(changed, target, baseline), changed)

    def write_run(self, name, data):
        self.write_json(inventory.RUNS / name, data)

    def test_scripted_runs_are_indexed_with_currency_and_counts(self):
        self.write_json(inventory.WASM_PARITY, {'inputsSha256': 'key-now'})
        self.write_run('interaction-sweep.json', {
            'kind': 'interaction-sweep', 'source_sha256': 'initial',
            'sections': [{'id': 'gallery/button/usage', 'result': 'pass'}]})
        self.write_run('wasm-smoke.json', {
            'kind': 'wasm-smoke', 'artifact': {'inputsSha256': 'key-old'},
            'examples': [{'id': 'gallery/button/usage', 'light': 'pass', 'dark': 'fail'}]})
        runs = {row['kind']: row for row in self.current()['scripted_runs']}
        self.assertTrue(runs['interaction-sweep']['current'])
        self.assertEqual(runs['interaction-sweep']['passing_ids'], ['gallery/button/usage'])
        self.assertFalse(runs['wasm-smoke']['current'])
        self.assertEqual(runs['wasm-smoke']['failing_ids'], ['gallery/button/usage'])
        self.snapshot['sha256'] = 'changed'
        runs = {row['kind']: row for row in self.current()['scripted_runs']}
        self.assertFalse(runs['interaction-sweep']['current'])

    def test_rerecorded_run_does_not_invalidate_reviews(self):
        self.write_run('interaction-sweep.json', {
            'kind': 'interaction-sweep', 'source_sha256': 'initial',
            'sections': [{'id': 'gallery/button/usage', 'result': 'pass'}]})
        first = self.current()
        self.write_run('interaction-sweep.json', {
            'kind': 'interaction-sweep', 'source_sha256': 'initial',
            'sections': [{'id': 'gallery/button/usage', 'result': 'fail'}]})
        second = inventory.refresh_gallery(first, self.root)
        self.assertEqual(first['verification_sha256'], second['verification_sha256'])
        self.assertNotEqual(first['scripted_runs'], second['scripted_runs'])

    def test_unknown_ids_tampered_and_orphan_runs_fail(self):
        self.write_run('interaction-sweep.json', {
            'kind': 'interaction-sweep', 'source_sha256': 'initial',
            'sections': [{'id': 'gallery/button/nope', 'result': 'pass'}]})
        with self.assertRaisesRegex(ValueError, 'unknown section ids'):
            self.current()
        self.write_run('interaction-sweep.json', {
            'kind': 'interaction-sweep', 'source_sha256': 'initial',
            'sections': [{'id': 'gallery/button/usage', 'result': 'pass'}]})
        current = self.current()
        inventory.validate_runs(current, self.root)
        self.write_run('interaction-sweep.json', {'kind': 'interaction-sweep', 'sections': []})
        with self.assertRaisesRegex(ValueError, 'stale scripted run'):
            inventory.validate_runs(current, self.root)
        self.write_run('extra.json', {'kind': 'interaction-sweep', 'sections': []})
        with self.assertRaisesRegex(ValueError, 'out of date'):
            inventory.validate_runs(current, self.root)


if __name__ == '__main__':
    unittest.main()
