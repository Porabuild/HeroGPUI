"""Check Project expansion and collapse in a 360x640, 2x Table replay.

This checks rotation only. Keep the full RGB results from replay.py for review.
"""
import argparse
import math
from pathlib import Path

from compare import PINS, load_png, read
from replay import plan

ACTIONS = ('move:54,335 wait:60 down:54,335 wait:50 up:54,335 wait:260 '
           'move:54,290 wait:60 down:54,290 wait:50 up:54,290 wait:260 '
           'move:-1,-1 exit wait:135')


def angle(image, center_y, dark):
    """Estimate the chevron orientation from its shorter principal axis."""
    tile = image.crop((94, center_y - 14, 122, center_y + 14)).getchannel('R')
    background = tile.getpixel((0, 0))
    mass = x = y = xx = xy = yy = 0
    for v in range(28):
        for u in range(28):
            weight = (tile.getpixel((u, v)) - background) * (1 if dark else -1)
            if weight < 18:
                continue
            mass += weight
            x += u * weight
            y += v * weight
            xx += u * u * weight
            xy += u * v * weight
            yy += v * v * weight
    if mass < 500:
        raise ValueError('missing Project chevron')
    theta = math.degrees(math.atan2(2 * (x * y - mass * xy),
                                    mass * (yy - xx) + x * x - y * y)) / 2
    return round(theta + 180 if theta < -30 else theta, 1)


def check_turn(rows, opening, reduced):
    start, end = (0, 90) if opening else (90, 0)
    if not rows or rows[-1][0] - rows[0][0] < 150000:
        raise ValueError('incomplete rotation')
    # Allow for antialiasing in the small glyph. Check both endpoints of
    # the reference independently so three frozen chevrons cannot pass.
    if abs(rows[0][3] - start) > 3 or abs(rows[-1][3] - end) > 3:
        raise ValueError('wrong reference rotation endpoints')
    if not any(15 < row[3] < 75 for row in rows):
        raise ValueError('missing reference transition')
    for us, native, web, hero in rows:
        expected = end if reduced else hero
        if max(abs(native - expected), abs(web - expected)) > 3:
            raise ValueError(f'{us}us expected {expected}°, got macOS {native}° and web {web}°')


def check(native, trace):
    folder = native.with_suffix('.frames')
    capture = read(native.with_suffix('.json'))
    job = plan(capture, (folder / 'frames.csv').read_text(encoding='utf-8'))
    recorded = read(trace / 'plan.json')
    browser = read(trace / 'browser.json')
    if (any(recorded[k] != value for k, value in job.items())
            or recorded['binary'] != capture['binary']['sha256'] or browser['pins'] != PINS
            or job['demo'] != 'table/expandable-rows' or job['stage'] != 'plain'
            or job['viewport'] != dict(width=360, height=640, deviceScaleFactor=2, mobile=False)
            or ' '.join(job['actions']) != ACTIONS):
        raise ValueError('expected a matching Project replay at 360x640, 2x on the plain stage')
    turns = {'open': [], 'close': []}
    for i, (name, step, us) in enumerate(job['frames']):
        if int(step) not in (5, 6, 11, 12):
            continue
        opening = int(step) < 11
        row = [int(us)]
        for surface in ('native', 'web', 'hero'):
            if surface == 'native':
                path, sha = folder / name, recorded['nativeDigests'][i]
            else:
                meta = browser[surface][i]
                if abs(meta['t'] * 1000 - int(us)) > 0.001:
                    raise ValueError(f'wrong timestamp for {surface}')
                path, sha = trace / surface / name, meta['sha256']
            if not sha:
                raise ValueError(f'missing digest for {path}')
            image, _ = load_png(path, (720, 1280), sha)
            row.append(angle(image, 581 if opening else 671, job['theme'] == 'dark'))
        turns['open' if opening else 'close'].append(row)
    for turn, rows in turns.items():
        check_turn(rows, turn == 'open', job['motion'] == 'reduce')
    return turns


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native', type=Path)
    parser.add_argument('trace', type=Path)
    args = parser.parse_args()
    for turn, samples in check(args.native, args.trace).items():
        print(turn, len(samples), 'samples, maximum angle differences from HeroUI',
              [round(max(abs(r[i] - r[3]) for r in samples), 1) for i in (1, 2)])
