"""Check the interrupted Button Usage fill, leaving full-image errors for review."""
import argparse
from pathlib import Path

from compare import PINS, load_png, read
from replay import plan


ACTIONS = ('move:-1,-1 exit wait:50 move:160,80 down:160,80 wait:33 '
           'up:160,80 move:-1,-1 exit')


def check(native, trace):
    folder = native.with_suffix('.frames')
    capture = read(native.with_suffix('.json'))
    job = plan(capture, (folder / 'frames.csv').read_text(encoding='utf-8'))
    recorded = read(trace / 'plan.json')
    browser = read(trace / 'browser.json')
    if (any(recorded[k] != v for k, v in job.items())
            or recorded['binary'] != capture['binary']['sha256'] or browser['pins'] != PINS
            or job['demo'] != 'button/basic' or job['stage'] != 'plain'
            or job['viewport'] != dict(width=320, height=160, deviceScaleFactor=2, mobile=False)
            or job['theme'] != 'light' or ' '.join(job['actions']) != ACTIONS
            or len(job['frames']) != 34 or len(recorded['nativeDigests']) != 34
            or any(len(browser[s]) != 34 for s in ('web', 'hero'))):
        raise ValueError('expected the 320×160 2x interrupted Button Usage trace')
    if [i for i, f in enumerate(browser['hero']) if f['pressed']] != [7, 8, 9]:
        raise ValueError('reference did not receive the expected press')
    reference = []
    for i, (name, _, us) in enumerate(job['frames']):
        if int(us) != i * 1_000_000 // 60:
            raise ValueError(f'wrong frame clock at {name}')
        colors = {}
        for surface in ('native', 'hero', 'web'):
            if surface == 'native':
                path, sha = folder / name, recorded['nativeDigests'][i]
            else:
                meta = browser[surface][i]
                if abs(meta['t'] * 1000 - int(us)) > 0.001:
                    raise ValueError(f'wrong timestamp for {surface} at {name}')
                path, sha = trace / surface / name, meta['sha256']
            image, _ = load_png(path, (640, 320), sha)
            # Above the label and inside the solid fill at every scale.
            colors[surface] = image.getpixel((320, 139))
        if len(set(colors.values())) != 1:
            raise ValueError(f'fill mismatch at {name}: {colors}')
        reference.append(colors['hero'])
    expected = {'full': range(7, 17), 'reduce': range(6, 11)}[job['motion']]
    if [i for i, color in enumerate(reference) if color != reference[0]] != list(expected):
        raise ValueError('unexpected reference fill timing')
    return len(reference)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native', type=Path)
    parser.add_argument('trace', type=Path)
    args = parser.parse_args()
    print(check(args.native, args.trace), 'matching fill samples')
