"""A shift, a missing theme or a changed file must not disappear from review."""
import tempfile
import unittest
from pathlib import Path

from PIL import Image

from compare import HERE, PINS, ROOT, digest, difference, load_png, unique, validate


class ComparisonTests(unittest.TestCase):
    def test_shift(self):
        first = Image.new('RGB', (3, 1))
        second = first.copy()
        first.putpixel((0, 0), (2, 0, 3))
        second.putpixel((1, 0), (2, 0, 3))
        self.assertEqual(difference(first, first)['changedPixels'], 0)
        self.assertEqual(difference(first, second), dict(changedPixels=2, absoluteError=10,
                                                        maxChannelError=3, bounds=(0, 0, 2, 1)))
        with self.assertRaises(ValueError):
            difference(first, Image.new('RGB', (4, 1)))

    def test_bad_frames(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'frame.png'
            with self.assertRaises(FileNotFoundError):
                load_png(path, (3, 1))
            Image.new('RGB', (3, 1)).save(path)
            with self.assertRaisesRegex(ValueError, 'blank'):
                load_png(path, (3, 1))
            with self.assertRaisesRegex(ValueError, 'changed screenshot'):
                load_png(path, (3, 1), '0' * 64)
            with self.assertRaisesRegex(ValueError, 'wrong dimensions'):
                load_png(path, (1, 3))

    def test_stale_and_incomplete_runs(self):
        demos = {'a/b': {'sha256': 'abc'}}
        rows = [dict(id='a/b', theme=theme, stable=True, sha256='def') for theme in ('light', 'dark')]
        run = dict(version='3.2.7', pins=PINS, lock=digest((ROOT / 'web/pnpm-lock.yaml').read_bytes()),
                   tools=digest((HERE / 'package-lock.json').read_bytes()), demos=demos, results=rows)
        self.assertEqual(len(validate(run, demos)), 2)
        for change in (dict(pins={}), dict(lock='old'), dict(demos={}), dict(results=rows[:1]),
                       dict(results=rows * 2), dict(results=[rows[0], dict(rows[1], stable=False)])):
            with self.subTest(change=change), self.assertRaises(ValueError):
                validate({**run, **change}, demos)
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            unique([('a', 'b'), ('a', 'c')])


if __name__ == '__main__':
    unittest.main()
