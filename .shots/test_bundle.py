"""Pin and cache isolation regressions; no network or shared-cache mutations."""
import gzip
import importlib.util
import io
import os
from pathlib import Path
import shutil
import tarfile
import tempfile
import unittest
from unittest.mock import patch


class BundleTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        shutil.copyfile(Path(__file__).with_name('bundle.py'), self.root / 'bundle.py')
        self.env = patch.dict(os.environ, {'TEMP': str(self.root / 'cache')})
        self.env.start()
        self.addCleanup(self.env.stop)

    def archive(self, body):
        with tarfile.open(self.root / 'heroui-css-v3.2.7.tar.gz', 'w:gz') as archive:
            entry = tarfile.TarInfo('tag.css')
            entry.size = len(body)
            archive.addfile(entry, io.BytesIO(body))

    def load(self):
        spec = importlib.util.spec_from_file_location('fixture_bundle', self.root / 'bundle.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def test_old_cache_and_changed_archive_cannot_supply_styles(self):
        stale = self.root / 'cache' / 'heroui-css'
        stale.mkdir(parents=True)
        (stale / 'tag.css').write_bytes(b'old release')
        self.archive(b'new release')
        first = self.load()
        self.assertTrue(first.css_cache())
        self.assertEqual((Path(first.CSS_CACHE) / 'tag.css').read_bytes(), b'new release')
        self.archive(b'corrected archive')
        second = self.load()
        self.assertNotEqual(first.CSS_CACHE, second.CSS_CACHE)
        self.assertTrue(second.css_cache())
        self.assertEqual((Path(second.CSS_CACHE) / 'tag.css').read_bytes(), b'corrected archive')
        self.assertEqual((stale / 'tag.css').read_bytes(), b'old release')

    def test_missing_archive_is_not_a_cache_hit(self):
        module = self.load()
        self.assertFalse(module.css_cache())

    def test_empty_or_incomplete_cache_dir_is_reextracted(self):
        self.archive(b'restored css')
        module = self.load()
        # An OS /tmp cleaner can remove the files inside CSS_CACHE while leaving
        # the empty directory behind. That must not count as a warm cache.
        Path(module.CSS_CACHE).mkdir(parents=True, exist_ok=True)
        self.assertTrue(module.css_cache())
        self.assertEqual((Path(module.CSS_CACHE) / 'tag.css').read_bytes(), b'restored css')

    def test_bundle_rejects_previous_release(self):
        module = self.load()
        path = self.root / 'docs.txt'
        with patch.dict(os.environ):
            os.environ.pop('HEROUI_BUNDLE_UNPINNED', None)
            for release in ('v3.2.5', 'v3.2.7'):
                path.write_text('## Latest Release\n\n### ' + release, encoding='utf-8')
                if release == module.PINNED_RELEASE:
                    self.assertEqual(module._verify(str(path)), str(path))
                else:
                    with self.assertRaises(SystemExit) as error:
                        module._verify(str(path))
                    self.assertEqual(error.exception.code, 2)

    def test_corrupted_bundle_cache_heals_from_archive(self):
        module = self.load()
        pinned = ('## Latest Release\n\n### %s\n' % module.PINNED_RELEASE).encode('utf-8')
        archive_path = self.root / 'heroui-bundle.txt.gz'
        archive_path.write_bytes(gzip.compress(pinned))
        cache_path = Path(module.cache_dir_for('heroui-bundle', str(archive_path)) + '.txt')
        cache_path.parent.mkdir(parents=True, exist_ok=True)
        cache_path.write_text('corrupted truncated cache', encoding='utf-8')

        resolved = Path(module.resolve())
        self.assertEqual(resolved, cache_path)
        self.assertEqual(resolved.read_bytes(), pinned)

    def test_checkouts_with_different_archives_do_not_share_a_bundle(self):
        module = self.load()
        head = '## Latest Release\n\n### %s\n' % module.PINNED_RELEASE
        archive_path = self.root / 'heroui-bundle.txt.gz'
        resolved = []
        for body in ('first', 'second'):
            archive_path.write_bytes(gzip.compress((head + body).encode('utf-8')))
            # Same release, and no newer than the cache the first one left.
            os.utime(archive_path, (1_600_000_000, 1_600_000_000))
            resolved.append(Path(module.resolve()))
            self.assertTrue(resolved[-1].read_text(encoding='utf-8').endswith(body))
        self.assertNotEqual(*resolved)

    def test_cache_another_reader_holds_open_is_kept(self):
        module = self.load()
        archive_path = self.root / 'heroui-bundle.txt.gz'
        archive_path.write_bytes(gzip.compress(b'archive'))
        cache = self.root / 'cache' / 'held.txt'
        cache.parent.mkdir(parents=True, exist_ok=True)
        with patch.object(module.os, 'replace', side_effect=PermissionError('in use')):
            with self.assertRaises(PermissionError):
                module._decompress_bundle(str(archive_path), str(cache))
            cache.write_bytes(b'complete')
            module._decompress_bundle(str(archive_path), str(cache))
        self.assertEqual(cache.read_bytes(), b'complete')
        self.assertEqual([p.name for p in cache.parent.iterdir()], ['held.txt'])

    def test_removeprefix_preserves_dot_prefixed_filenames(self):
        with tarfile.open(self.root / 'heroui-css-v3.2.7.tar.gz', 'w:gz') as archive:
            body = b':root {}'
            entry = tarfile.TarInfo('./.hidden.css')
            entry.size = len(body)
            archive.addfile(entry, io.BytesIO(body))
        module = self.load()
        self.assertTrue(module.css_cache())
        self.assertEqual((Path(module.CSS_CACHE) / '.hidden.css').read_bytes(), b':root {}')

    def test_traversal_and_oversized_archive_members_are_rejected(self):
        with tarfile.open(self.root / 'heroui-css-v3.2.7.tar.gz', 'w:gz') as archive:
            body = b'bad'
            entry = tarfile.TarInfo('../escape.css')
            entry.size = len(body)
            archive.addfile(entry, io.BytesIO(body))
        module = self.load()
        with self.assertRaisesRegex(RuntimeError, 'unsafe archive member path'):
            module.css_cache()

        archive_path = self.root / 'heroui-css-v3.2.7.tar.gz'
        with tarfile.open(archive_path, 'w:gz') as archive:
            body = b'0123456789'
            entry = tarfile.TarInfo('large.css')
            entry.size = len(body)
            archive.addfile(entry, io.BytesIO(body))
        module = self.load()
        with self.assertRaisesRegex(RuntimeError, 'oversized archive member'):
            module.restore_cached_archive(
                str(archive_path),
                str(self.root / 'small-cache'),
                max_member_bytes=4,
            )

    def test_extract_dir_atomically_restores_existing_target_when_swap_fails(self):
        archive_path = self.root / 'heroui-css-v3.2.7.tar.gz'
        self.archive(b'fresh release')
        module = self.load()
        target = Path(module.CSS_CACHE)
        target.mkdir(parents=True, exist_ok=True)
        (target / 'keep.css').write_bytes(b'existing')

        real_replace = module.os.replace

        def flaky_replace(src, dst):
            if '.part-' in Path(src).name and Path(dst) == target:
                raise OSError('simulated swap failure')
            return real_replace(src, dst)

        with patch.object(module.os, 'replace', side_effect=flaky_replace):
            with self.assertRaisesRegex(OSError, 'simulated swap failure'):
                module.css_cache()
        self.assertEqual((target / 'keep.css').read_bytes(), b'existing')


if __name__ == '__main__':
    unittest.main()
