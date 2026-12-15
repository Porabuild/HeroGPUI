"""Evidence freshness regressions, using isolated source/artifact fixtures."""
from copy import deepcopy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import interaction_inventory as inventory

SOURCE_SNAPSHOT = inventory.source_snapshot


class InventoryTests(unittest.TestCase):
    RETAINED = {'path': 'capture.json', 'sha256': 'retained'}

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.examples = {'button': [{'heading': 'Usage', 'code': 'Button::new("a")', 'description': 'One'}]}
        for path, data in ((inventory.EXAMPLES, self.examples),
                           (inventory.REFERENCE, {'button': {'version': '3.2.7'}}),
                           (inventory.CATALOG, {'components': {'button': {}}})):
            self.write_json(path, data)
        self.snapshot = {'sha256': 'initial', 'files': {
            'crates/herogpui-components/src/button.rs': 'button-1',
            'crates/herogpui-components/src/util.rs': 'util-1',
            'Cargo.toml': 'cargo-1',
        }}
        self.mock = patch.object(inventory, 'source_snapshot', side_effect=lambda root: deepcopy(self.snapshot))
        self.mock.start()
        self.addCleanup(self.mock.stop)
        self.old = {'schema_version': 1, 'gallery_sections': {}, 'upstream': {'target_tag': 'v3.2.7'}}

    def write_json(self, path, data):
        path = self.root / path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(data), encoding='utf-8')

    def current(self):
        return inventory.refresh_gallery(self.old, self.root)

    def refresh(self, inv):
        return inventory.refresh_gallery(inv, self.root)

    def verified(self, inv, row):
        """Add a specimen the way a reviewer does: record its scoped fingerprint."""
        row = {'status': 'verified', 'evidence': {}, **row}
        row['inputs'] = {'sha256': inventory.specimen_fingerprint(inv, row)}
        row['verified_snapshot'] = row['inputs']['sha256']
        inv['specimens'].append(row)
        return row

    def add_badge(self):
        """Second component, so one's edits can be told apart from the other's."""
        self.examples['badge'] = [{'heading': 'Usage', 'code': 'Badge::new("a")', 'description': 'One'}]
        self.write_json(inventory.EXAMPLES, self.examples)
        self.write_json(inventory.REFERENCE, {'button': {'version': '3.2.7'}, 'badge': {'version': '3.2.7'}})
        self.write_json(inventory.CATALOG, {'components': {'button': {}, 'badge': {}}})
        self.snapshot['files']['crates/herogpui-components/src/badge.rs'] = 'badge-1'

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

    def reviewed(self, module='button', status='platform-limited', sid=None):
        """Refreshed inventory holding one reviewed specimen for `module`."""
        inv = self.current()
        inv['specimens'].append({'id': sid or f'{module}/state', 'scope': 'component-state', 'status': status,
                                 'port': {'module': module, 'gallerySection': 'Usage'},
                                 'evidence': {'native': [dict(self.RETAINED)]}})
        return self.refresh(inv)

    def specimen(self, inv, sid):
        return next(row for row in inv['specimens'] if row['id'] == sid)

    def test_global_input_change_invalidates_every_reviewed_specimen(self):
        self.add_badge()
        inv = self.reviewed('button')
        inv['specimens'].append({'id': 'badge/state', 'scope': 'component-state', 'status': 'intentional-deviation',
                                 'port': {'module': 'badge', 'gallerySection': 'Usage'}, 'evidence': {}})
        self.old = self.refresh(inv)
        self.assertEqual(self.specimen(self.old, 'badge/state')['status'], 'intentional-deviation')
        for path in ('Cargo.toml', 'crates/herogpui-components/src/util.rs'):
            self.snapshot['files'][path] += 'x'
            current = self.refresh(self.old)
            for sid in ('button/state', 'badge/state'):
                row = self.specimen(current, sid)
                self.assertEqual(row['status'], 'implemented-unverified', (path, sid))
                self.assertEqual(row['invalidation']['changed_inputs'], [f'global:file:{path}'])
                self.assertEqual(row['review_history'][-1]['evidence']['native'] if sid == 'button/state' else [],
                                 [self.RETAINED] if sid == 'button/state' else [])
            self.assertEqual(self.refresh(current), current)
            self.old = self.refresh(inv)
            self.snapshot['files'][path] = self.snapshot['files'][path][:-1]
            self.old = self.refresh(inv)

    def test_component_source_change_invalidates_only_that_component(self):
        self.add_badge()
        inv = self.reviewed('button')
        inv['specimens'].append({'id': 'badge/state', 'scope': 'component-state', 'status': 'platform-limited',
                                 'port': {'module': 'badge', 'gallerySection': 'Usage'}, 'evidence': {}})
        old = self.refresh(inv)
        self.snapshot['files']['crates/herogpui-components/src/badge.rs'] = 'badge-2'
        self.snapshot['sha256'] = 'whole-tree-changed'
        current = self.refresh(old)
        self.assertEqual(self.specimen(current, 'button/state')['status'], 'platform-limited')
        self.assertNotIn('review_history', self.specimen(current, 'button/state'))
        badge = self.specimen(current, 'badge/state')
        self.assertEqual(badge['status'], 'implemented-unverified')
        self.assertEqual(badge['invalidation']['changed_inputs'],
                         ['component:file:crates/herogpui-components/src/badge.rs'])
        self.assertEqual(badge['review_history'][-1]['status'], 'platform-limited')
        self.assertEqual(self.refresh(current), current)

    def test_own_example_section_and_reference_row_are_inputs_of_only_their_specimens(self):
        self.add_badge()
        inv = self.reviewed('button')
        old = self.refresh(inv)
        rows = deepcopy(self.examples)
        rows['badge'][0]['code'] = 'Badge::new("b")'
        self.write_json(inventory.EXAMPLES, rows)
        self.assertEqual(self.specimen(self.refresh(old), 'button/state')['status'], 'platform-limited')
        rows = deepcopy(self.examples)
        rows['button'][0]['code'] = 'Button::new("b")'
        self.write_json(inventory.EXAMPLES, rows)
        row = self.specimen(self.refresh(old), 'button/state')
        self.assertEqual(row['status'], 'implemented-unverified')
        self.assertEqual(row['invalidation']['changed_inputs'], ['section'])
        self.write_json(inventory.EXAMPLES, self.examples)
        self.write_json(inventory.REFERENCE, {'button': {'version': '3.2.7', 'api': 1}, 'badge': {'version': '3.2.7'}})
        row = self.specimen(self.refresh(old), 'button/state')
        self.assertEqual(row['invalidation']['changed_inputs'], ['component:data:reference'])

    def test_direct_crate_dependency_is_an_input_but_unrelated_modules_are_not(self):
        self.add_badge()
        source = self.root / 'crates/herogpui-components/src/button.rs'
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text('use crate::chip::Chip;\nuse crate::util::x;\n', encoding='utf-8')
        self.snapshot['files']['crates/herogpui-components/src/chip.rs'] = 'chip-1'
        self.snapshot['files']['crates/herogpui-components/tests/button_geometry.rs'] = 'test-1'
        old = self.reviewed('button')
        self.snapshot['files']['crates/herogpui-components/src/badge.rs'] = 'badge-2'
        self.assertEqual(self.specimen(self.refresh(old), 'button/state')['status'], 'platform-limited')
        for path in ('src/chip.rs', 'tests/button_geometry.rs'):
            files = self.snapshot['files']
            files['crates/herogpui-components/' + path] += 'x'
            row = self.specimen(self.refresh(old), 'button/state')
            self.assertEqual(row['invalidation']['changed_inputs'], ['component:file:crates/herogpui-components/' + path])
            files['crates/herogpui-components/' + path] = files['crates/herogpui-components/' + path][:-1]

    def test_unrelated_files_invalidate_nothing(self):
        old = self.reviewed('button')
        self.snapshot['files'].update({
            '.shots/driver.ps1': 'x', '.shots/regen.sh': 'x', '.shots/lint.sh': 'x',
            'docs/agents/parity.md': 'x', 'web/src/app/page.tsx': 'x', 'gallery/src/pages/overview.rs': 'x'})
        self.snapshot['sha256'] = 'whole-tree-changed'
        current = self.refresh(old)
        self.assertEqual(current['specimens'], old['specimens'])
        self.assertNotEqual(current['verification_sha256'], old['verification_sha256'])

    def test_whole_tree_change_no_longer_voids_reviews(self):
        """Known negative: the retired global rule moved every review to unverified."""
        inv = self.current()
        self.verified(inv, {'id': 'button/light', 'port': {'module': 'button'}})
        old = self.refresh(inv)
        self.snapshot['sha256'] = 'changed'
        self.snapshot['files']['unrelated/notes.txt'] = 'x'
        current = self.refresh(old)
        self.assertNotEqual(current['verification_sha256'], old['verification_sha256'])
        self.assertEqual(self.specimen(current, 'button/light')['status'], 'verified')

    def test_unmapped_module_is_unscoped_and_depends_on_every_component_source(self):
        old = self.reviewed('app_focus_root', sid='shared/focus')
        self.assertEqual(self.specimen(old, 'shared/focus')['inputs']['scope'], 'unscoped')
        self.snapshot['files']['docs/x.md'] = 'x'
        self.assertEqual(self.specimen(self.refresh(old), 'shared/focus')['status'], 'platform-limited')
        self.snapshot['files']['crates/herogpui-components/src/button.rs'] = 'button-2'
        row = self.specimen(self.refresh(old), 'shared/focus')
        self.assertEqual(row['status'], 'implemented-unverified')

    def test_reverting_the_change_restores_the_review_without_growing_history(self):
        old = self.reviewed('button')
        self.snapshot['files']['crates/herogpui-components/src/button.rs'] = 'button-2'
        broken = self.refresh(old)
        self.assertEqual(self.specimen(broken, 'button/state')['status'], 'implemented-unverified')
        again = self.refresh(broken)
        self.assertEqual(len(self.specimen(again, 'button/state')['review_history']), 1)
        self.snapshot['files']['crates/herogpui-components/src/button.rs'] = 'button-1'
        restored = self.specimen(self.refresh(broken), 'button/state')
        self.assertEqual(restored['status'], 'platform-limited')
        self.assertNotIn('invalidation', restored)
        self.assertNotIn('review_history', restored)

    def test_identical_history_entries_are_not_repeated(self):
        row = {'id': 'a', 'status': 'platform-limited', 'evidence': {}}
        inventory.invalidate(row, {'sha256': 'one'}, ['x'])
        row['status'] = 'platform-limited'
        inventory.invalidate(row, {'sha256': 'one'}, ['x'])
        self.assertEqual(len(row['review_history']), 1)
        row['status'] = 'platform-limited'
        inventory.invalidate(row, {'sha256': 'two'}, ['x'])
        self.assertEqual(len(row['review_history']), 2)

    def test_stale_verified_snapshot_on_unverified_entries_does_not_make_them_distinct(self):
        row = {'id': 'a', 'status': 'implemented-unverified', 'review_history': [
            {'id': 'a', 'status': 'platform-limited', 'verified_snapshot': 'old-1'},
            {'id': 'a', 'status': 'platform-limited', 'verified_snapshot': 'old-2'},
            {'id': 'a', 'status': 'verified', 'verified_snapshot': 'v1'},
            {'id': 'a', 'status': 'verified', 'verified_snapshot': 'v2'}]}
        inventory.compact_history(row)
        self.assertEqual([e['verified_snapshot'] for e in row['review_history']], ['old-2', 'v1', 'v2'])

    def test_unmapped_gallery_component_fails_loudly(self):
        self.examples['mystery'] = self.examples['button']
        self.write_json(inventory.EXAMPLES, self.examples)
        self.write_json(inventory.REFERENCE, {'button': {'version': '3.2.7'}, 'mystery': {'version': '3.2.7'}})
        self.write_json(inventory.CATALOG, {'components': {'button': {}, 'mystery': {}}})
        with self.assertRaisesRegex(ValueError, 'COMPONENT_MODULES'):
            self.current()

    def test_component_module_map_matches_the_repository(self):
        root = Path(__file__).resolve().parents[1]
        catalog = inventory.read_json(root / inventory.CATALOG)['components']
        self.assertEqual(set(catalog), set(inventory.COMPONENT_MODULES))
        for slug in catalog:
            module = inventory.COMPONENT_MODULES[slug]
            self.assertTrue((root / inventory.SRC_DIR / f'{module}.rs').is_file()
                            or (root / inventory.SRC_DIR / module / 'mod.rs').is_file(), slug)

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
        current['specimens'] = []
        specimen = self.verified(current, {
            'id': 'button/light', 'evidence': {name: [record] for name in ('upstream', 'native', 'wasm', 'tests')}})
        inventory.validate_specimens(current, self.root)
        for surface in specimen['evidence']:
            broken = deepcopy(current)
            broken['specimens'][0]['evidence'][surface] = []
            with self.assertRaisesRegex(ValueError, 'missing'):
                inventory.validate_specimens(broken, self.root)
        evidence_file.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'stale'):
            inventory.validate_specimens(current, self.root)

    def recordable(self, surfaces=('upstream', 'native', 'wasm', 'tests')):
        """A refreshed inventory whose one specimen lists evidence for `surfaces`."""
        evidence_file = self.root / 'capture.png'
        evidence_file.write_bytes(b'fixture evidence')
        record = {'path': 'capture.png', 'sha256': inventory.digest(b'fixture evidence')}
        current = self.current()
        current['specimens'] = [{
            'id': 'button/light', 'status': 'implemented-unverified', 'scope': 'component-state',
            'port': {'module': 'button', 'gallerySection': 'Usage'},
            'evidence': {name: [dict(record)] for name in surfaces}}]
        return self.refresh(current), evidence_file

    def test_record_review_verifies_with_current_evidence_and_passes_refresh(self):
        current, _ = self.recordable()
        done = inventory.record_review(current, self.root, 'button/light', 'verified', 'matched')
        row = done['specimens'][0]
        fingerprint = inventory.specimen_fingerprint(done, row)
        self.assertEqual((row['status'], row['verified_snapshot'], row['inputs']['sha256']),
                         ('verified', fingerprint, fingerprint))
        self.assertEqual(row['review']['note'], 'matched')
        self.assertEqual([h['status'] for h in row['review_history']], ['implemented-unverified'])
        self.assertEqual(current['specimens'][0]['status'], 'implemented-unverified')
        inventory.validate_specimens(done, self.root)
        self.assertEqual(self.refresh(done), done)

    def test_record_review_is_idempotent(self):
        current, _ = self.recordable()
        done = inventory.record_review(current, self.root, 'button/light', 'verified', 'ok')
        self.assertIs(inventory.record_review(done, self.root, 'button/light', 'verified', 'ok'), done)
        again = inventory.record_review(done, self.root, 'button/light', 'verified', 'reworded')
        self.assertEqual(again['specimens'][0]['review']['note'], 'reworded')
        self.assertEqual(self.refresh(again), again)

    def test_record_review_refuses_stale_or_missing_evidence_and_unknown_input(self):
        current, evidence_file = self.recordable()
        evidence_file.write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'stale'):
            inventory.record_review(current, self.root, 'button/light', 'verified')
        evidence_file.unlink()
        with self.assertRaisesRegex(ValueError, 'repository file'):
            inventory.record_review(current, self.root, 'button/light', 'verified')
        current['specimens'][0]['evidence']['tests'][0]['path'] = '../outside.png'
        with self.assertRaisesRegex(ValueError, 'repository file'):
            inventory.record_review(current, self.root, 'button/light', 'verified')
        with self.assertRaisesRegex(ValueError, 'unknown specimen'):
            inventory.record_review(current, self.root, 'nope', 'verified')
        with self.assertRaisesRegex(ValueError, 'cannot record'):
            inventory.record_review(current, self.root, 'button/light', 'unreviewed')

    def test_record_review_verified_needs_all_four_surfaces(self):
        current, _ = self.recordable(surfaces=('upstream', 'native', 'tests'))
        with self.assertRaisesRegex(ValueError, 'missing wasm evidence'):
            inventory.record_review(current, self.root, 'button/light', 'verified')
        self.assertEqual(current['specimens'][0]['status'], 'implemented-unverified')

    def test_record_review_is_invalidated_by_a_later_input_change(self):
        current, _ = self.recordable()
        done = inventory.record_review(current, self.root, 'button/light', 'verified')
        self.snapshot['files']['crates/herogpui-components/src/button.rs'] = 'button-2'
        refreshed = self.refresh(done)
        row = refreshed['specimens'][0]
        self.assertEqual(row['status'], 'implemented-unverified')
        self.assertEqual(row['review_history'][-1]['status'], 'verified')

    def test_record_review_demotion_clears_the_pinned_review(self):
        current, _ = self.recordable()
        done = inventory.record_review(current, self.root, 'button/light', 'verified')
        demoted = inventory.record_review(done, self.root, 'button/light', 'implemented-unverified')
        row = demoted['specimens'][0]
        self.assertEqual(row['status'], 'implemented-unverified')
        self.assertFalse({'inputs', 'verified_snapshot', 'review'} & row.keys())
        self.assertEqual(self.refresh(demoted), demoted)

    TOOL = '.shots/reference/replay.py'

    def stale_tool(self, tool=None, verified=False):
        """A refreshed inventory whose specimen lists `tool` (changed since hashed) as tests evidence."""
        tool = tool or self.TOOL
        capture = self.root / 'capture.json'
        capture.write_bytes(b'captured')
        path = self.root / tool
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b'tool v1')
        record = {'path': 'capture.json', 'sha256': inventory.digest(b'captured')}
        old_tool = {'path': tool, 'sha256': inventory.digest(b'tool v1')}
        current = self.current()
        current['specimens'] = [{
            'id': 'button/light', 'status': 'implemented-unverified', 'scope': 'component-state',
            'port': {'module': 'button', 'gallerySection': 'Usage'},
            'evidence': {'upstream': [dict(record)], 'native': [dict(record)], 'wasm': [dict(record)],
                         'tests': [old_tool]}}]
        current = self.refresh(current)
        if verified:
            current = inventory.record_review(current, self.root, 'button/light', 'verified', 'matched')
        path.write_bytes(b'tool v2 (encoding fix)')
        return current, capture

    def passing(self, calls):
        def run(command, root):
            calls.append(command)
            return 0, 'output-digest'
        return run

    def test_refresh_evidence_rehashes_a_tool_only_after_its_command_passes(self):
        current, _ = self.stale_tool()
        row = current['specimens'][0]
        self.assertEqual(row['evidence']['tests'][0]['command'], inventory.evidence_command(self.TOOL, self.root))
        calls = []
        done, report = inventory.refresh_evidence(current, self.root, 'button/light', self.passing(calls))
        item = done['specimens'][0]['evidence']['tests'][0]
        self.assertEqual(item['sha256'], inventory.digest(b'tool v2 (encoding fix)'))
        self.assertEqual(calls, [inventory.evidence_command(self.TOOL, self.root)])
        self.assertEqual([r['path'] for r in report['refreshed']], [self.TOOL])
        event = done['specimens'][0]['review_history'][-1]
        self.assertEqual((event['event'], event['items'][0]['exit_code'], event['items'][0]['output_sha256'],
                          event['items'][0]['previous_sha256']),
                         ('evidence-refresh', 0, 'output-digest', inventory.digest(b'tool v1')))
        self.assertEqual(current['specimens'][0]['evidence']['tests'][0]['sha256'], inventory.digest(b'tool v1'))
        self.assertEqual(self.refresh(done), done)
        # a second pass finds nothing stale and runs nothing
        again, report = inventory.refresh_evidence(done, self.root, None, self.passing(calls))
        self.assertIs(again, done)
        self.assertEqual((len(calls), report['refreshed']), (1, []))

    def test_refresh_evidence_leaves_the_item_stale_when_the_command_fails(self):
        current, _ = self.stale_tool()
        for result in ((1, 'x'), (None, 'x')):
            done, report = inventory.refresh_evidence(current, self.root, None, lambda command, root: result)
            self.assertIs(done, current)
            self.assertEqual((len(report['failed']), report['refreshed']), (1, []))
            self.assertEqual(report['failed'][0]['exit_code'], result[0])

    def test_refresh_evidence_never_rehashes_captured_data_or_unreproducible_tools(self):
        current, capture = self.stale_tool('.shots/reference/replay.mjs')
        capture.write_bytes(b're-captured')
        done, report = inventory.refresh_evidence(current, self.root, None, self.fail_if_run)
        self.assertIs(done, current)
        self.assertEqual(sorted(r['surface'] for r in report['captured']), ['native', 'upstream', 'wasm'])
        self.assertEqual([r['path'] for r in report['no_command']], ['.shots/reference/replay.mjs'])
        self.assertEqual(report['refreshed'], [])

    def fail_if_run(self, command, root):
        self.fail(f'must not run {command}')

    def test_refresh_evidence_ignores_a_command_that_is_not_the_recorded_one(self):
        current, _ = self.stale_tool()
        current['specimens'][0]['evidence']['tests'][0]['command'] = ['echo', 'hand edited']
        done, report = inventory.refresh_evidence(current, self.root, None, self.fail_if_run)
        self.assertIs(done, current)
        self.assertEqual(len(report['no_command']), 1)

    def test_refresh_evidence_runs_each_command_once_and_rejects_unknown_specimens(self):
        current, _ = self.stale_tool()
        second = deepcopy(current['specimens'][0])
        second['id'] = 'button/dark'
        current['specimens'].append(second)
        calls = []
        done, report = inventory.refresh_evidence(current, self.root, None, self.passing(calls))
        self.assertEqual((len(calls), len(report['refreshed'])), (1, 2))
        with self.assertRaisesRegex(ValueError, 'unknown specimen'):
            inventory.refresh_evidence(current, self.root, 'nope', self.passing(calls))

    def test_refresh_evidence_demotes_a_verified_specimen_until_it_is_re_reviewed(self):
        current, _ = self.stale_tool(verified=True)
        with self.assertRaisesRegex(ValueError, 'stale tests evidence'):
            inventory.validate_specimens(current, self.root)
        done, _ = inventory.refresh_evidence(current, self.root, 'button/light', self.passing([]))
        row = done['specimens'][0]
        self.assertEqual(row['status'], 'implemented-unverified')
        self.assertEqual(row['invalidation']['reason'], 'evidence refreshed')
        self.assertEqual([h.get('status') or h['event'] for h in row['review_history']],
                         ['implemented-unverified', 'verified', 'evidence-refresh'])
        self.assertEqual(row['review_history'][1]['evidence']['tests'][0]['sha256'], inventory.digest(b'tool v1'))
        # a later refresh does not resurrect the old review; only an explicit one verifies
        self.assertEqual(self.refresh(done)['specimens'][0]['status'], 'implemented-unverified')
        again = inventory.record_review(self.refresh(done), self.root, 'button/light', 'verified', 're-read')
        self.assertEqual(again['specimens'][0]['status'], 'verified')
        inventory.validate_specimens(again, self.root)

    def test_evidence_commands_are_seeded_by_refresh_and_checked(self):
        suite = self.root / inventory.TESTS_DIR / 'suite_controls.rs'
        suite.parent.mkdir(parents=True, exist_ok=True)
        suite.write_text('#[path = "buttons.rs"]\nmod buttons;\n', encoding='utf-8')
        current, _ = self.stale_tool(inventory.TESTS_DIR + '/buttons.rs')
        self.assertEqual(current['specimens'][0]['evidence']['tests'][0]['command'],
                         ['cargo', 'test', '-p', 'herogpui-components', '--test', 'suite_controls', '--', 'buttons::'])
        self.assertIsNone(inventory.evidence_command(inventory.TESTS_DIR + '/unlisted.rs', self.root))
        self.assertIsNone(inventory.evidence_command('.shots/reference/replay.mjs', self.root))
        current['specimens'][0]['evidence']['tests'][0]['command'] = 'cargo test'
        with self.assertRaisesRegex(ValueError, 'malformed'):
            inventory.check_evidence({**current['specimens'][0], 'id': 'x'}, self.root, {}, {}, require_all=False)

    def test_every_tool_with_a_test_has_a_command_and_the_rest_are_listed(self):
        for tool in ('.shots/native_capture.py', '.shots/visual_regression.py', '.shots/reference/check_tree_motion.py',
                     'web/scripts/gallery-smoke.mjs', 'gallery/src/pages/components/data_display.rs',
                     'gallery/src/pages/components/mod.rs'):
            with self.subTest(tool=tool):
                self.assertTrue(inventory.evidence_command(tool, self.root))
        self.assertIsNone(inventory.evidence_command('.shots/reference/replay.mjs', self.root))
        repo = Path(__file__).resolve().parents[1]
        for command in {tuple(c) for c in inventory.EVIDENCE_COMMANDS.values()}:
            for part in command:
                if part.endswith(('.py', '.mjs')) and '/' in part:
                    self.assertTrue((repo / part).is_file(), part)

    def test_a_passing_run_that_executed_no_tests_is_rejected(self):
        cargo = ['cargo', 'test', '--', 'module::']
        self.assertEqual(inventory.tests_executed(cargo, b'running 0 tests\n\ntest result: ok. 0 passed; 0 failed\n'), 0)
        self.assertEqual(inventory.tests_executed(cargo, b'running 3 tests\ntest result: ok. 3 passed; 0 failed\n'), 3)
        unit = ['python', '-m', 'unittest']
        self.assertEqual(inventory.tests_executed(unit, b'Ran 0 tests in 0.0s\n\nNO TESTS RAN\n'), 0)
        self.assertEqual(inventory.tests_executed(unit, b'Ran 4 tests in 0.1s\n\nOK (skipped=4)\n'), 0)
        self.assertEqual(inventory.tests_executed(unit, b'Ran 4 tests in 0.1s\n\nOK (skipped=1)\n'), 3)
        self.assertEqual(inventory.tests_executed(['node', '--test', 'x'], '\u2139 pass 0\n'.encode()), 0)
        self.assertEqual(inventory.tests_executed(['node', '--test', 'x'], '\u2139 pass 12\n'.encode()), 12)
        self.assertIsNone(inventory.tests_executed(['true'], b''))
        script = 'print("Ran 0 tests in 0.0s")'
        with patch.object(inventory, 'tests_executed', wraps=inventory.tests_executed):
            code, _ = inventory.run_evidence_command([sys.executable, '-c', script, 'unittest'], self.root)
        self.assertEqual(code, inventory.NO_TESTS_RAN)
        code, _ = inventory.run_evidence_command([sys.executable, '-c', 'print("Ran 2 tests in 0.0s")', 'unittest'], self.root)
        self.assertEqual(code, 0)

    def test_vacuous_run_leaves_the_item_stale(self):
        current, _ = self.stale_tool()
        done, report = inventory.refresh_evidence(current, self.root, None,
                                                  lambda command, root: (inventory.NO_TESTS_RAN, 'out'))
        self.assertIs(done, current)
        self.assertEqual(report['refreshed'], [])
        self.assertEqual(report['failed'][0]['exit_code'], inventory.NO_TESTS_RAN)

    def test_legacy_string_evidence_is_hashed_by_the_tool(self):
        tests = self.root / inventory.TESTS_DIR
        tests.mkdir(parents=True)
        (tests.parent / 'Cargo.toml').write_text('[package]\n', encoding='utf-8')
        (tests / 'buttons.rs').write_text('#[test]\nfn pressed() {}\n#[test]\nfn released() {}\n', encoding='utf-8')
        (tests / 'suite_controls.rs').write_text('#[path = "buttons.rs"]\nmod buttons;\n', encoding='utf-8')
        (self.root / 'note.md').write_text('note', encoding='utf-8')
        buttons = f'{inventory.TESTS_DIR}/buttons.rs'
        row = {'id': 'button/legacy', 'status': 'implemented-unverified', 'scope': 'component-state',
               'port': {'module': 'button', 'gallerySection': 'Usage'},
               'evidence': {'upstream': ['note.md'], 'tests': [f'{buttons}::pressed', f'{buttons}::released']}}
        inv = self.current()
        inv['specimens'].append(row)
        evidence = self.specimen(self.refresh(inv), 'button/legacy')['evidence']
        self.assertEqual(evidence['upstream'], [{'path': 'note.md', 'sha256': inventory.digest(b'note')}])
        self.assertEqual(len(evidence['tests']), 1)
        item = evidence['tests'][0]
        self.assertEqual((item['path'], item['tests']), (buttons, ['pressed', 'released']))
        self.assertEqual(item['sha256'], inventory.digest((tests / 'buttons.rs').read_bytes()))
        self.assertEqual(item['command'][-1], 'buttons::')
        inv = self.current()
        for bad in ('missing.md', f'{buttons}::gone'):
            inv['specimens'] = [{**row, 'evidence': {'tests': [bad]}}]
            with self.assertRaises(ValueError):
                self.refresh(inv)

    def test_run_evidence_command_reports_exit_code_and_output_digest(self):
        ok = inventory.run_evidence_command([sys.executable, '-c', 'print("hi")'], self.root)
        self.assertEqual(ok[0], 0)
        self.assertEqual(inventory.run_evidence_command([sys.executable, '-c', 'raise SystemExit(3)'], self.root)[0], 3)
        self.assertIsNone(inventory.run_evidence_command(['no-such-program-xyz'], self.root)[0])

    def test_verified_run_must_resolve_and_match_the_requested_state(self):
        current = self.current()
        path = self.root / 'recording.json'
        ref = {'path': path.name, 'run': 'button/usage/press'}
        state = dict(theme='dark', viewport={'width': 360}, motion='full', fps=60)
        current['specimens'] = []
        self.verified(current, dict(
            id='button/usage/press', port=dict(module='button', gallerySection='Usage'), configuration=state,
            evidence={k: [ref] for k in ('upstream', 'native', 'wasm', 'tests')}))

        def validate(run):
            path.write_text(json.dumps({'runs': {'button/usage/press': run}}), encoding='utf-8')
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
                 'gallery/Cargo.toml', '.shots/reference/supplemental/button/press-handler.tsx',
                 '.shots/reference/candidates.json')
        for name in paths:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('original', encoding='utf-8')
        previous = SOURCE_SNAPSHOT(self.root)
        for name in paths:
            (self.root / name).write_text('modified', encoding='utf-8')
            current = SOURCE_SNAPSHOT(self.root)
            self.assertNotEqual(current['sha256'], previous['sha256'], name)
            previous = current

    def test_snapshot_ignores_tooling_and_generated_files(self):
        self.write_input_files()
        source = self.root / 'crates/herogpui-components/src/button.rs'
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text('source', encoding='utf-8')
        ignored = ('.shots/stale_docs_audit.py', '.shots/control.ps1', '.shots/run-tests.sh',
                   '.shots/ax_dump.swift', '.shots/reference/capture.mjs', '.shots/reference/sources.py',
                   'web/scripts/gallery-smoke.mjs', *sorted(inventory.generated_outputs(self.root)))
        previous = SOURCE_SNAPSHOT(self.root)
        for name in ignored:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('edited', encoding='utf-8')
            self.assertEqual(SOURCE_SNAPSHOT(self.root), previous, name)
        self.assertNotIn('web/src/data/wasm-parity.json', previous['files'])

    def test_tooling_edit_keeps_reviews_but_a_component_edit_invalidates_them(self):
        self.write_input_files()
        source = self.root / 'crates/herogpui-components/src/button.rs'
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text('pub struct Button;', encoding='utf-8')
        tool = self.root / '.shots/stale_docs_audit.py'
        tool.write_text('# audit', encoding='utf-8')
        self.mock.stop()
        self.addCleanup(self.mock.start)
        inv = self.reviewed('button')
        self.assertEqual(self.specimen(inv, 'button/state')['status'], 'platform-limited')
        tool.write_text('# audit\n# comment', encoding='utf-8')
        self.assertEqual(self.refresh(inv), inv)
        source.write_text('pub struct Button; // changed', encoding='utf-8')
        current = self.refresh(inv)
        self.assertEqual(self.specimen(current, 'button/state')['status'], 'implemented-unverified')

    def test_generated_outputs_are_read_from_regen_script(self):
        self.write_input_files()
        outputs = inventory.generated_outputs(self.root)
        self.assertIn('web/src/data/rust-examples.json', outputs)
        self.assertIn('web/src/data/wasm-parity.json', outputs)
        (self.root / inventory.REGEN_SCRIPT).write_text('echo "outputs: nothing"', encoding='utf-8')
        with self.assertRaises(ValueError):
            inventory.generated_outputs(self.root)

    def test_snapshot_ignores_build_output_directories(self):
        self.write_input_files()
        source = self.root / 'crates/herogpui-components/src/button.rs'
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text('source', encoding='utf-8')
        previous = SOURCE_SNAPSHOT(self.root)
        artifact = self.root / 'crates/herogpui-components/target/debug/build/out/generated.rs'
        artifact.parent.mkdir(parents=True, exist_ok=True)
        artifact.write_text('generated', encoding='utf-8')
        self.assertEqual(SOURCE_SNAPSHOT(self.root), previous)

    def write_input_files(self):
        regen = self.root / inventory.REGEN_SCRIPT
        regen.parent.mkdir(parents=True, exist_ok=True)
        regen.write_bytes((Path(__file__).resolve().parents[1] / inventory.REGEN_SCRIPT).read_bytes())
        for name in inventory.INPUT_FILES:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('fixture', encoding='utf-8')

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
            package.write_text(json.dumps({'version': version}), encoding='utf-8')
            source = directory / 'packages/react/src/button.tsx'
            source.parent.mkdir(parents=True)
            source.write_text(version, encoding='utf-8')
        target, baseline = directories
        demo = target / 'apps/docs/src/demos/en/button/basic.tsx'
        demo.parent.mkdir(parents=True)
        demo.write_text('default example', encoding='utf-8')
        current = self.current()
        current['upstream']['baseline_tag'] = 'v3.2.5'
        current['source_change_roots'] = ['packages/react/src']
        current['source_changes'] = []
        current['upstream_demos'] = {}
        return inventory.refresh_upstream(current, target, baseline), target, baseline

    def test_upstream_change_invalidates_review_even_with_unchanged_local_sources(self):
        current, target, baseline = self.upstream_fixture()
        current['specimens'] = []
        self.verified(current, {'id': 'button/light', 'port': {'module': 'button'}})
        original = current['verification_sha256']
        (target / 'packages/react/src/button.tsx').write_text('changed upstream', encoding='utf-8')
        changed = inventory.refresh_upstream(current, target, baseline)
        self.assertNotEqual(changed['verification_sha256'], original)
        self.assertEqual(changed['specimens'][0]['status'], 'implemented-unverified')
        self.assertEqual(changed['specimens'][0]['review_history'][0]['status'], 'verified')
        inventory.validate_specimens(changed, self.root)

    def test_removed_upstream_records_keep_review_history_once(self):
        current, target, baseline = self.upstream_fixture()
        current['source_changes'][0]['evidence'] = 'source review'
        current['upstream_demos']['button'][0]['evidence'] = 'demo review'
        (target / 'packages/react/src/button.tsx').write_text('3.2.5', encoding='utf-8')
        (target / 'apps/docs/src/demos/en/button/basic.tsx').unlink()
        (target / 'apps/docs/src/demos/en/button/replacement.tsx').write_text('replacement', encoding='utf-8')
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
