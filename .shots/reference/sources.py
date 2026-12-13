"""Read only digest-matched, inventoried TSX sources from the checked-in demo archive."""
import hashlib
import json
import re
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TAG = 'v3.2.7'
# Both files are Next dynamic(..., {ssr:false}) wrappers for ./format-options.
# A client-only reference renderer can mount the same export directly.
WRAPPER = '5da8f7ca1a174a9295ae443af0e39e4cc6c7fc1a736a3d3341c659e5b03405f7'


def collect(inventory, archive):
    if inventory['upstream']['target_tag'] != TAG:
        raise ValueError('wrong upstream pin')
    blobs = {}
    with tarfile.open(archive) as bundle:
        for member in bundle:
            if member.isfile():
                data = bundle.extractfile(member).read()
                blobs[hashlib.sha256(data).hexdigest()] = data
    demos = {}
    for group, entries in inventory['upstream_demos'].items():
        for entry in entries:
            path = entry['path']
            match = re.fullmatch(r'apps/docs/src/demos/en/([a-z0-9-]+)/([a-z0-9-]+)\.tsx', path)
            if not match or match[1] != group:
                raise ValueError(f'unexpected demo path: {path}')
            key = '/'.join(match.groups())
            digest = entry['sha256']
            if key in demos or digest not in blobs:
                raise ValueError(f'duplicate or missing source: {path}')
            item = dict(path=path, sha256=digest)
            if key in ('date-picker/format-options-no-ssr', 'date-range-picker/format-options-no-ssr'):
                if digest != WRAPPER:
                    raise ValueError(f'changed dynamic wrapper: {path}')
                item['clientAlias'] = group + '/format-options'
            else:
                item['source'] = blobs[digest].decode('utf8')
            demos[key] = item
    if not demos or any('clientAlias' in x and x['clientAlias'] not in demos for x in demos.values()):
        raise ValueError('empty reference inventory or missing alias target')
    return demos


if __name__ == '__main__':
    inventory = json.loads((ROOT / 'docs/parity/interaction-inventory.json').read_text(encoding='utf8'))
    print(json.dumps(collect(inventory, ROOT / '.shots' / f'heroui-demos-{TAG}.tar.gz')))
