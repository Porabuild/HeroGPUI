"""Check an off-glyph press and removal on the custom Tag Group row."""
import argparse
from pathlib import Path

from PIL import ImageChops

from compare import PINS, load_png, read
from replay import plan


ACTIONS = ('move:-1,-1 exit wait:50 move:339,384 wait:50 down:339,384 '
           'wait:33 up:339,384 move:-1,-1 exit')


def check(native, trace):
    folder = native.with_suffix('.frames')
    capture = read(native.with_suffix('.json'))
    job = plan(capture, (folder / 'frames.csv').read_text(encoding='utf-8'))
    recorded = read(trace / 'plan.json')
    browser = read(trace / 'browser.json')
    if (any(recorded[k] != v for k, v in job.items())
            or recorded['binary'] != capture['binary']['sha256'] or browser['pins'] != PINS
            or job['demo'] != 'tag-group/with-remove-button' or job['stage'] != 'plain'
            or job['viewport'] != dict(width=1024, height=681, deviceScaleFactor=2, mobile=False)
            or job['theme'] != 'light' or job['motion'] != 'reduce'
            or ' '.join(job['actions']) != ACTIONS or len(job['frames']) != 24
            or len(recorded['nativeDigests']) != 24
            or any(len(browser[s]) != 24 for s in ('web', 'hero'))):
        raise ValueError('expected the off-glyph Tag Group replay at 1024×681, 2x')
    for surface in ('hero', 'native', 'web'):
        hover = None
        for i, (name, _, us) in enumerate(job['frames']):
            if int(us) != i * 1_000_000 // 60:
                raise ValueError(f'wrong clock at {name}')
            if surface == 'native':
                path, sha = folder / name, recorded['nativeDigests'][i]
            else:
                meta = browser[surface][i]
                if abs(meta['t'] * 1000 - int(us)) > 0.001:
                    raise ValueError(f'wrong timestamp for {surface} at {name}')
                path, sha = trace / surface / name, meta['sha256']
            if not sha:
                raise ValueError(f'missing hash for {path}')
            image, _ = load_png(path, (2048, 1362), sha)
            # Ink of the last tag distinguishes the intact row from the
            # shorter Vue/Angular/Svelte row. Check release, not just rest.
            row = image.crop((540, 772, 1230, 799))
            ink = row.getchannel('R').point(lambda v: 255 if v < 100 else 0).getbbox()
            right = 582 if i < 13 else 441
            if not ink or abs(ink[2] - right) > 3:
                raise ValueError(f'{surface} unexpected tag row at {name}: {ink}')
            if i == 9:
                hover = row
            if 10 <= i < 13:
                delta = ImageChops.difference(hover, row).getbbox()
                if not delta or delta[0] < 120 or delta[2] > 155:
                    raise ValueError(f'{surface} missing or misplaced pressed glyph at {name}: {delta}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native', type=Path)
    parser.add_argument('trace', type=Path)
    args = parser.parse_args()
    check(args.native, args.trace)
    print('Off-glyph tag press and release passed')
