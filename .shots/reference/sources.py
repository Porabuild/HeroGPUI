"""Keep pinned demo sources separate from local supplemental compositions."""
import argparse
import hashlib
import json
import re
import sys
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


def live_sections(examples=None):
    """Read current gallery IDs without refreshing the release inventory."""
    sys.path.insert(0, str(ROOT / '.shots'))
    try:
        from interaction_inventory import EXAMPLES, gallery_section_id
    finally:
        sys.path.pop(0)
    if examples is None:
        examples = json.loads((ROOT / EXAMPLES).read_text(encoding='utf8'))
    result = {}
    for slug, rows in examples.items():
        for row in rows:
            heading = row['heading']
            key = gallery_section_id(slug, heading).removeprefix('gallery/')
            if not heading.strip() or key in result:
                raise ValueError(f'blank or duplicate gallery heading: {key}')
            result[key] = heading
    if not result:
        raise ValueError('empty gallery')
    return result


def supplemental(sections, directory, candidates):
    """Local, resting-state review leads only. Never shadow a tagged pairing."""
    fixtures = {}
    for path in sorted(directory.rglob('*.tsx')):
        key = path.relative_to(directory).with_suffix('').as_posix()
        if (not re.fullmatch('[a-z0-9-]+/[a-z0-9-]+', key) or key not in sections
                or key in candidates or path.is_symlink() or not path.resolve().is_relative_to(directory.resolve())):
            raise ValueError(f'invalid or already paired supplemental fixture: {key}')
        data = path.read_bytes()
        if not data.strip():
            raise ValueError(f'empty supplemental fixture: {key}')
        fixtures[key] = dict(source=data.decode('utf8'), sourceSHA256=hashlib.sha256(data).hexdigest(),
                             heading=sections[key],
                             fixture='supplemental', path=f'supplemental/{key}.tsx')
    if not fixtures:
        raise ValueError('no supplemental fixtures')
    return fixtures


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--supplemental', action='store_true')
    args = parser.parse_args()
    inventory = json.loads((ROOT / 'docs/parity/interaction-inventory.json').read_text(encoding='utf8'))
    if args.supplemental:
        here = Path(__file__).resolve().parent
        print(json.dumps(supplemental(live_sections(), here / 'supplemental',
                                      json.loads((here / 'candidates.json').read_text(encoding='utf8')))))
    else:
        print(json.dumps(collect(inventory, ROOT / '.shots' / f'heroui-demos-{TAG}.tar.gz')))
