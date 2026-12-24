"""Seeding a worktree must copy registry crates only, whole and with file times."""
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import seed_target

LOCK = ('version = 4\n'
        '[[package]]\nname = "app"\nversion = "0.1.0"\n'
        '[[package]]\nname = "serde"\nversion = "1.0.0"\nsource = "registry+x"\n'
        # The same name from the registry and from this workspace: not copied.
        '[[package]]\nname = "twin"\nversion = "1.0.0"\nsource = "registry+x"\n'
        '[[package]]\nname = "twin"\nversion = "2.0.0"\n')
NOW = 1_800_000_000
OLD = NOW - 3600


class SeedTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def checkout(self, name, units=(), channel='1', lock=LOCK, mtime=OLD):
        path = self.root / name
        path.mkdir()
        (path / 'rust-toolchain.toml').write_text(channel, encoding='utf-8')
        (path / 'Cargo.lock').write_text(lock, encoding='utf-8')
        for unit in units:
            out = path / 'target/debug/build' / unit / 'out'
            out.mkdir(parents=True)
            (out / 'lib.rlib').write_text(name, encoding='utf-8')
            for item in (out / 'lib.rlib', out, out.parent):
                os.utime(item, (mtime, mtime))
        return path

    def copied(self, path):
        build = path / 'target/debug/build'
        return sorted(p.parent.relative_to(build).as_posix() for p in build.glob('*/*/out'))

    def test_copies_registry_crates_with_file_times_and_never_workspace_crates(self):
        donor = self.checkout('donor', ['serde/a', 'app/b', 'twin/c', 'unlisted/d'])
        new = self.checkout('new')
        self.assertEqual(seed_target.seed(new, [donor], NOW), (donor, 1))
        self.assertEqual(self.copied(new), ['serde/a'])
        self.assertEqual((new / 'target/debug/build/serde/a/out/lib.rlib').stat().st_mtime, OLD)
        self.assertEqual([p.name for p in (new / 'target').iterdir()], ['debug'])

    def test_skips_a_unit_that_is_still_being_written(self):
        donor = self.checkout('donor', ['serde/done', 'serde/busy'])
        os.utime(donor / 'target/debug/build/serde/busy/out/lib.rlib', (NOW - 5, NOW - 5))
        new = self.checkout('new')
        seed_target.seed(new, [donor], NOW)
        self.assertEqual(self.copied(new), ['serde/done'])

    def test_drops_a_unit_rewritten_while_it_was_copied(self):
        donor = self.checkout('donor', ['serde/a', 'serde/b'])
        new = self.checkout('new')
        copy = seed_target.shutil.copytree

        def racing(source, target, *rest, **options):
            copy(source, target, *rest, **options)
            if Path(source).name == 'a':
                os.utime(Path(source) / 'out/lib.rlib', (NOW, NOW))

        with patch.object(seed_target.shutil, 'copytree', racing):
            self.assertEqual(seed_target.seed(new, [donor], NOW), (donor, 1))
        self.assertEqual(self.copied(new), ['serde/b'])

    def test_an_unreadable_unit_costs_only_itself(self):
        donor = self.checkout('donor', ['serde/a', 'serde/b'])
        new = self.checkout('new')
        copy = seed_target.shutil.copytree

        def locked(source, target, *rest, **options):
            if Path(source).name == 'a':
                raise PermissionError('held by a scanner')
            copy(source, target, *rest, **options)

        with patch.object(seed_target.shutil, 'copytree', locked):
            self.assertEqual(seed_target.seed(new, [donor], NOW), (donor, 1))
        self.assertEqual(self.copied(new), ['serde/b'])

    def test_removes_only_abandoned_staging_folders(self):
        donor = self.checkout('donor', ['serde/a'])
        new = self.checkout('new')
        for name, age in (('seed-old', 7200), ('seed-live', 5), ('keep', 7200)):
            (new / 'target' / name).mkdir(parents=True)
            os.utime(new / 'target' / name, (NOW - age, NOW - age))
        seed_target.seed(new, [donor], NOW)
        self.assertEqual(sorted(p.name for p in (new / 'target').iterdir()), ['debug', 'keep', 'seed-live'])

    def test_needs_the_same_toolchain_and_prefers_the_same_lockfile(self):
        other = self.checkout('other', ['serde/x', 'serde/y'], channel='2')
        near = self.checkout('near', ['serde/x', 'serde/y'], lock=LOCK + '\n')
        same = self.checkout('same', ['serde/z'])
        self.assertEqual(seed_target.seed(self.checkout('n1'), [other], NOW), (None, 0))
        self.assertEqual(seed_target.seed(self.checkout('n2'), [other, near, same], NOW)[0], same)

    def test_leaves_an_existing_build_alone(self):
        donor = self.checkout('donor', ['serde/a'])
        new = self.checkout('new', ['serde/mine'])
        self.assertEqual(seed_target.seed(new, [donor], NOW), (None, 0))
        self.assertEqual(self.copied(new), ['serde/mine'])


if __name__ == '__main__':
    unittest.main()
