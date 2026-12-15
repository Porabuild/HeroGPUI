"""Check Skeleton Usage timing or the exact initial Text Content layout."""
import argparse
import json
from pathlib import Path

from PIL import Image, ImageChops

from compare import PINS, digest, load_png, read
from replay import plan


# Eight device-pixel-wide strips across the 218 CSS px wide cover at 2x.
# Average the central 32 rows to avoid corner antialiasing and CSS dithering.
OFFSETS = (0, 105, 214, 323, 428)


def samples(image):
    x = image.width // 2 - 218
    y = image.height // 2 - 80
    red = image.crop((x, y - 16, x + 436, y + 16)).getchannel('R')
    return [sum(i * n for i, n in enumerate(red.crop((u, 0, u + 8, 32)).histogram())) / 256
            for u in OFFSETS]


def timings(rows, dark, fps):
    """Find each pulse's temporal centroid over the first complete cycle."""
    result = []
    for i, offset in enumerate(OFFSETS):
        baseline = rows[0][1][i]
        signal = [(us / 1000, max(0, (values[i] - baseline) * (1 if dark else -1)))
                  for us, values in rows if us < 2_000_000]
        amplitude = max(change for _, change in signal)
        if amplitude < (8 if dark else 2):
            raise ValueError(f'missing highlight at x={offset}')
        center = sum(t * v for t, v in signal) / sum(v for _, v in signal)
        # The center travels linearly from -50% to 150% in two seconds.
        expected = 500 + 1000 * (offset + 4) / 436
        if abs(center - expected) > 1000 / fps:
            raise ValueError(f'x={offset}: expected {expected:.1f} ms, got {center:.1f} ms')
        result.append(round(center, 2))
    return result


def text_content(images, dark):
    """Compare every RGB byte and independently locate the five 2x lines."""
    image = images['hero']
    rgb = image.tobytes()
    for surface in ('native', 'web'):
        if images[surface].size != image.size or images[surface].tobytes() != rgb:
            raise ValueError(f'{surface} differs from the tagged initial frame')
    base, fill = ((6, 6, 7), (28, 29, 30)) if dark else ((245, 245, 245), (237, 237, 238))
    mask = ImageChops.difference(image, Image.new('RGB', image.size, base))
    width = min(image.width, 896)
    left = (image.width - width) // 2
    top = (image.height - 256) // 2
    if mask.getbbox() != (left, top, left + width, top + 256):
        raise ValueError('wrong centered Text Content bounds')
    lines = []
    for i, sixths in enumerate((6, 5, 4, 6, 3)):
        y = top + i * 56
        w = round(width * sixths / 6)
        if (mask.crop((0, y, image.width, y + 32)).getbbox() != (left, 0, left + w, 32)
                or image.getpixel((left + 12, y + 16)) != fill
                or image.getpixel((left, y)) != base
                or (i < 4 and mask.crop((0, y + 32, image.width, y + 56)).getbbox())):
            raise ValueError(f'wrong Text Content line {i + 1} or following gap')
        lines.append([left, y, w, 32])
    return dict(rgbSha256=digest(rgb), background=base, fill=fill, physicalXYWH=lines)


def check(native, trace, *, initial=False):
    folder = native.with_suffix('.frames')
    capture = read(native.with_suffix('.json'))
    job = plan(capture, (folder / 'frames.csv').read_text(encoding='utf-8'))
    recorded = read(trace / 'plan.json')
    browser = read(trace / 'browser.json')
    fps = capture['capture']['frames']['fps']
    v = job['viewport']
    size = (int(v['width'] * 2), int(v['height'] * 2))
    demo = 'skeleton/text-content' if initial else 'skeleton/basic'
    if (any(recorded[k] != value for k, value in job.items())
            or recorded['binary'] != capture['binary']['sha256'] or browser['pins'] != PINS
            or job['demo'] != demo or job['stage'] != 'plain'
            or browser['source']['path'] != f'apps/docs/src/demos/en/{demo}.tsx'
            or v['deviceScaleFactor'] != 2 or v['width'] < 250 or v['height'] < 240
            or fps not in (60, 120) or job['motion'] != 'full' or not recorded.get('syncLoop')
            or job['actions'] != ['move:-1,-1', 'exit', 'wait:2100']):
        raise ValueError(f'expected a synchronized 2x {demo} replay on the plain stage')

    out = {}
    for surface in ('hero', 'native', 'web'):
        rows = []
        for i, (name, _, us) in enumerate(job['frames']):
            if surface == 'native':
                path, sha = folder / name, recorded['nativeDigests'][i]
            else:
                meta = browser[surface][i]
                if abs(meta['t'] * 1000 - int(us)) > 0.001:
                    raise ValueError(f'wrong timestamp for {surface}')
                path, sha = trace / surface / name, meta['sha256']
            if not sha:
                raise ValueError(f'missing digest for {path}')
            image, _ = load_png(path, size, sha)
            if initial:
                if int(us) != 0:
                    raise ValueError('expected time zero')
                out[surface] = image
                break
            rows.append((int(us), samples(image)))
        if not initial:
            out[surface] = timings(rows, job['theme'] == 'dark', fps)
    if initial:
        return text_content(out, job['theme'] == 'dark')
    return out


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native', type=Path)
    parser.add_argument('trace', type=Path)
    parser.add_argument('--text-content-initial', action='store_true',
                        help='check only frame zero of Text Content instead of Usage timing')
    args = parser.parse_args()
    print(json.dumps(check(args.native, args.trace, initial=args.text_content_initial)))
