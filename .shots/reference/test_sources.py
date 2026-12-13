"""Exercise the real pin and known-bad inputs without extracting files."""
import hashlib
import io
import json
import tarfile
import tempfile
import unittest
from pathlib import Path

from sources import ROOT, TAG, collect


class DemoSourceTests(unittest.TestCase):
    def test_repository(self):
        inventory = json.loads((ROOT / 'docs/parity/interaction-inventory.json').read_text())
        demos = collect(inventory, ROOT / '.shots' / f'heroui-demos-{TAG}.tar.gz')
        self.assertEqual(len(demos), sum(map(len, inventory['upstream_demos'].values())))
        self.assertIn('Typography', demos['typography/typography-scale']['source'])
        for group in ('date-picker', 'date-range-picker'):
            self.assertEqual(demos[group + '/format-options-no-ssr']['clientAlias'],
                             group + '/format-options')

    def test_reject_malformed_inputs(self):
        with tempfile.TemporaryDirectory() as directory:
            archive = Path(directory) / 'demos.tar'
            data = b'export function Example() {}'
            with tarfile.open(archive, 'w') as tar:
                header = tarfile.TarInfo('payload')
                header.size = len(data)
                tar.addfile(header, io.BytesIO(data))
            entry = dict(path='apps/docs/src/demos/en/date-picker/basic.tsx',
                         sha256=hashlib.sha256(data).hexdigest())

            def load(rows, tag=TAG):
                return collect(dict(upstream=dict(target_tag=tag),
                                    upstream_demos={'date-picker': rows}), archive)

            self.assertIn('date-picker/basic', load([entry]))
            with self.assertRaisesRegex(ValueError, 'wrong upstream'):
                load([entry], 'v3.2.5')
            for rows in ([], [entry, entry], [dict(entry, sha256='0' * 64)],
                         [dict(entry, path=entry['path'].replace('basic', '../basic'))],
                         [dict(entry, path=entry['path'].replace('basic', 'format-options-no-ssr'))]):
                with self.subTest(rows=rows), self.assertRaises(ValueError):
                    load(rows)


if __name__ == '__main__':
    unittest.main()
