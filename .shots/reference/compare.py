"""Measure unmodified PNGs. A candidate pairing is a review lead, never a verdict."""
import argparse
import hashlib
import io
import json
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image, ImageChops

from sources import ROOT, TAG, collect, supplemental

HERE = Path(__file__).resolve().parent
THEMES = ('light', 'dark')
PINS = {'@heroui/react': TAG[1:], '@heroui/styles': TAG[1:], 'react-aria': '3.53.1',
        'react-aria-components': '1.22.1', 'react-stately': '3.51.0'}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def unique(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError(f'duplicate key: {key}')
        result[key] = value
    return result


def read(path):
    return json.loads(path.read_text(encoding='utf8'), object_pairs_hook=unique)


def validate(manifest, demos, corpus='tagged'):
    # Older manifests only came from the archive. Their metadata still has to
    # match every source path and digest below.
    if manifest.get('corpus', 'tagged') != corpus:
        raise ValueError('wrong reference corpus')
    if (manifest['version'] != TAG[1:] or manifest.get('pins') != PINS or
            manifest['lock'] != digest((ROOT / 'web/pnpm-lock.yaml').read_bytes()) or
            manifest['tools'] != digest((HERE / 'package-lock.json').read_bytes())):
        raise ValueError('stale reference pin or lockfile')
    expected = {key: {k: v for k, v in item.items() if k != 'source'}
                for key, item in demos.items()}
    if manifest['demos'] != expected:
        raise ValueError('incomplete or stale references, run capture without a group filter')
    records = unique(((row['id'], row['theme']), row) for row in manifest['results'])
    if set(records) != {(key, theme) for key, item in expected.items()
                        if 'clientAlias' not in item for theme in THEMES}:
        raise ValueError('missing or unexpected frames')
    for key, row in records.items():
        if row.get('error') or row.get('stable') is not True or not row.get('sha256'):
            raise ValueError(f'invalid or unstable frame: {key}')
        if 'corpus' in manifest and image_review(row) == 'unobserved':
            raise ValueError(f'missing image observations: {key}')
    return records


def image_review(frame):
    """Record failed loads even when fallback content repeats exactly."""
    if not {'images', 'failedImages', 'blockedImages'}.intersection(frame):
        return 'unobserved'
    if (type(frame.get('blockedImages')) is not int or frame['blockedImages'] < 0
            or not isinstance(frame.get('failedImages'), list) or not isinstance(frame.get('images'), list)
            or not all(isinstance(x, str) for x in frame['failedImages'])
            or not all(isinstance(x, dict) and isinstance(x.get('alt'), str) and
                       x.get('state') in ('loaded', 'failed', 'pending') for x in frame['images'])):
        raise ValueError('invalid image observations')
    if frame['blockedImages'] or frame['failedImages'] or any(x['state'] == 'failed' for x in frame['images']):
        return 'failed'
    if any(x['state'] == 'pending' for x in frame['images']):
        return 'pending'
    return 'loaded' if frame['images'] else 'none'


def load_png(path, size, expected=None):
    data = path.read_bytes()
    sha = digest(data)
    if expected and sha != expected:
        raise ValueError(f'changed screenshot: {path}')
    with Image.open(io.BytesIO(data), formats=['PNG']) as image:
        if image.size != size:
            raise ValueError(f'wrong dimensions {image.size} for {path}, expected {size}')
        if image.mode != 'RGB' and image.convert('RGBA').getchannel('A').getextrema() != (255, 255):
            raise ValueError(f'expected opaque capture: {path}')
        rgb = image.convert('RGB')
        if all(low == high for low, high in rgb.getextrema()):
            raise ValueError(f'blank frame: {path}')
        return rgb, sha


def difference(a, b):
    if a.size != b.size:
        raise ValueError('unequal dimensions')
    delta = ImageChops.difference(a, b)
    r, g, blue = delta.split()
    histogram = ImageChops.lighter(r, ImageChops.lighter(g, blue)).histogram()
    return dict(changedPixels=sum(histogram[1:]), maxChannelError=next(
        i for i in reversed(range(256)) if histogram[i]),
        absoluteError=sum((i % 256) * n for i, n in enumerate(delta.histogram())),
        bounds=delta.getbbox())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('reference', 'native', 'web', 'output'):
        parser.add_argument(name, type=Path)
    parser.add_argument('--group', action='append', help='gallery component slug, repeatable')
    parser.add_argument('--supplemental', action='store_true',
                        help='measure only local compositions with no tagged pair')
    args = parser.parse_args()
    inventory = read(ROOT / 'docs/parity/interaction-inventory.json')
    gallery = {s['id'].removeprefix('gallery/') for s in inventory['specimens']
               if s['scope'] == 'gallery-section'}
    pairs = read(HERE / 'candidates.json')
    if args.supplemental:
        demos = supplemental(inventory, HERE / 'supplemental', pairs)
        gallery = set(demos)
        pairs = {key: key for key in demos}
        corpus = 'supplemental'
    else:
        demos = collect(inventory, ROOT / '.shots' / f'heroui-demos-{TAG}.tar.gz')
        corpus = 'tagged'
    manifest = read(args.reference / 'manifest.json')
    frames = validate(manifest, demos, corpus)
    if (not pairs or not pairs.keys() <= gallery or len(set(pairs.values())) != len(pairs)
            or any((key, 'light') not in frames for key in pairs.values())):
        raise ValueError('unknown or repeated candidate pairing')
    if args.group:
        if set(args.group) - {key.split('/')[0] for key in gallery}:
            parser.error('unknown gallery group')
        gallery = {key for key in gallery if key.split('/')[0] in args.group}
    viewport = manifest['viewport']
    size = tuple(viewport[k] * viewport['deviceScaleFactor'] for k in ('width', 'height'))
    rows = []
    report = dict(status='unreviewed', corpus=corpus, viewport=viewport, groups=args.group, results=rows,
                  unmatchedGallery=sorted(gallery - pairs.keys()),
                  unmappedSources=sorted(demos.keys() - set(pairs.values())))

    def measure(key):
        pair = []
        demo = pairs.get(key)
        for theme in THEMES:
            suffix = f'-{theme}.png'
            native, nsha = load_png(args.native / (key + suffix), size)
            web, wsha = load_png(args.web / (key + suffix), size)
            row = dict(id=key, theme=theme, candidate=demo, nativeSHA256=nsha, webSHA256=wsha,
                       nativeWeb=difference(native, web))
            if demo:
                ref, sha = load_png(args.reference / (demo + suffix), size,
                                    frames[demo, theme]['sha256'])
                row.update(referenceSHA256=sha, referenceImages=image_review(frames[demo, theme]),
                           nativeReference=difference(native, ref),
                           webReference=difference(web, ref))
            pair.append(row)
        return pair

    with ThreadPoolExecutor(max_workers=3) as pool:
        for pair in pool.map(measure, sorted(gallery)):
            rows.extend(pair)
    if not rows:
        raise ValueError('no frames measured')
    with args.output.open('x', encoding='utf8') as output:
        json.dump(report, output, indent=2)
        output.write('\n')
    images = sum(r.get('referenceImages') in ('failed', 'pending', 'unobserved') for r in rows)
    print(f'{corpus}: {len(rows)} frames, {images} frames need image-load review. '
          'Pixel review required.')
    if not args.supplemental:
        print(f'{len(gallery - pairs.keys())} sections without candidates, '
              f'{len(report["unmappedSources"])} upstream entries without direct pairs.')


if __name__ == '__main__':
    main()
