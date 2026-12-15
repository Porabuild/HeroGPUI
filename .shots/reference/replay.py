"""Replay a native fixed-clock component interaction on the pinned demo and WASM."""
import argparse
import csv
import io
import json
from pathlib import Path
import re
import subprocess
import sys

from compare import HERE, PINS, ROOT, digest, difference, load_png, read, unique

sys.path.insert(0, str(HERE.parent))
from native_capture import check_fixed_clock, slug  # noqa: E402


# Each key token is a complete down/up pair in one native Step::Key.
# Keep text entry on the separate Step::Type path.
KEYS = {
    'tab': ('Tab', 9), 'shift-tab': ('Tab', 9), 'enter': ('Enter', 13),
    'space': (' ', 32), 'escape': ('Escape', 27),
    'left': ('ArrowLeft', 37), 'up': ('ArrowUp', 38),
    'right': ('ArrowRight', 39), 'down': ('ArrowDown', 40),
    'home': ('Home', 36), 'end': ('End', 35),
    'pageup': ('PageUp', 33), 'pagedown': ('PageDown', 34),
}


def plan(native, index):
    capture = native['capture']
    stage = capture.get('stage', 'dotted')
    if stage not in ('dotted', 'plain'):
        raise ValueError('unsupported preview stage')
    clock = capture['frames']
    if (clock['clock'] != 'gpui-test-dispatcher' or not 1 <= clock['fps'] <= 240
            or capture['dpr'] not in (1, 2)):
        raise ValueError('need a native Metal --frames --fps capture at 1x or 2x')
    fields = unique(line.split('=', 1) for line in native['request']['lines'])
    if (fields['preview'] != 'component' or fields['theme'] not in ('light', 'dark')
            or fields['motion'] not in ('full', 'reduce')
            or set(fields) - {'page', 'section', 'theme', 'seq', 'preview', 'motion', 'input'}):
        raise ValueError('use a single component preview with explicit theme and motion')
    rows = list(csv.reader(io.StringIO(index)))
    if rows.pop(0) != ['frame', 'step', 'elapsed_us'] or len(rows) != clock['count']:
        raise ValueError('wrong frame index or count')
    check_fixed_clock(rows, clock['fps'], fields['input'], capture['settle_ms'])
    for i, row in enumerate(rows):
        if row[0] != f'{i:04}.png':
            raise ValueError('unexpected frame name')
    actions = fields['input'].split()
    keyboard = {}
    for i, action in enumerate(actions):
        token = action.removeprefix('key:')
        if action.startswith('key:') and token in KEYS:
            key, number = KEYS[token]
            keyboard[str(i + 1)] = dict(key=key, code='Space' if key == ' ' else key,
                                         windowsVirtualKeyCode=number,
                                         modifiers=8 if token == 'shift-tab' else 0)
            continue
        if re.fullmatch(r'wait:\d+|(?:move|down|up|click|drag):-?\d+,-?\d+', action):
            continue
        # Match Step::Type's single-frame character loop and underscore
        # convention. This is text insertion, not keyboard shortcut replay.
        if re.fullmatch(r'type:[a-z0-9_]+', action):
            continue
        if action == 'exit' and i and actions[i - 1] == 'move:-1,-1':
            # CDP emits the leave together with the out-of-bounds move.
            continue
        raise ValueError(f'unsupported input {action!r}')
    catalog = read(ROOT / 'web/src/data/catalog.json')['components']
    story, = [key for key, c in catalog.items() if c['title'] == fields['page']]
    examples = read(ROOT / 'web/src/data/rust-examples.json')[story]
    if sum(row['heading'] == fields['section'] for row in examples) != 1:
        raise ValueError('use an exact and unique gallery heading')
    key = story + '/' + slug(fields['section'])
    demo = read(HERE / 'candidates.json')[key]
    viewport = dict(capture['logical_size_px'], deviceScaleFactor=capture['dpr'], mobile=False)
    return dict(story=story, demo=demo, section=fields['section'], theme=fields['theme'], stage=stage,
                motion=fields['motion'], viewport=viewport, actions=actions, keyboard=keyboard, frames=rows)


def enable_loop_sync(job):
    """Only mount a fresh preview for known, passive loop captures."""
    passive = {
        'spinner/basic', 'progress-bar/indeterminate', 'progress-circle/indeterminate',
        'skeleton/basic', 'skeleton/animation-types', 'skeleton/grid', 'skeleton/list',
        'skeleton/single-shimmer', 'skeleton/text-content', 'skeleton/user-profile',
    }
    if (job['demo'] not in passive or job['motion'] != 'full'
            or not re.fullmatch(r'move:-1,-1 exit wait:[1-9]\d*', ' '.join(job['actions']))):
        raise ValueError('expected a full-motion loop with move:-1,-1 exit wait:<ms>')
    job['syncLoop'] = True


def measure(path, native_dir, job):
    v = job['viewport']
    size = tuple(v[k] * v['deviceScaleFactor'] for k in ('width', 'height'))
    log = read(path / 'browser.json')
    if log['pins'] != PINS:
        raise ValueError('wrong reference pins')
    for surface in ('hero', 'web'):
        if len(log[surface]) != len(job['frames']):
            raise ValueError(f'wrong frame count for {surface}')
        if any(abs(meta['t'] * 1000 - int(row[2])) > 0.001
               for meta, row in zip(log[surface], job['frames'])):
            raise ValueError(f'wrong timestamp for {surface}')
    rows = []
    for i, (name, step, us) in enumerate(job['frames']):
        images = {}
        hashes = {}
        for surface, directory in [('native', native_dir), ('web', path/'web'), ('hero', path/'hero')]:
            expected = job['nativeDigests'][i] if surface == 'native' else log[surface][i]['sha256']
            images[surface], hashes[surface] = load_png(directory / name, size, expected)
        rows.append(dict(frame=name, step=int(step), elapsed_us=int(us), hashes=hashes,
                         nativeWeb=difference(images['native'], images['web']),
                         nativeReference=difference(images['native'], images['hero']),
                         webReference=difference(images['web'], images['hero'])))
    return {'status': 'unreviewed', 'frames': rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native', type=Path, help='native capture PNG')
    parser.add_argument('output', type=Path, help='fresh output directory under target/')
    parser.add_argument('--sync-loop', action='store_true',
                        help='start supported passive loops at zero after browser warm-up')
    args = parser.parse_args()
    path = args.output.resolve()
    if not path.is_relative_to(ROOT/'target'):
        parser.error('keep the compiled demo under target/ in the checkout')
    native = read(args.native.with_suffix('.json'))
    folder = args.native.with_suffix('.frames')
    job = plan(native, (folder/'frames.csv').read_text(encoding='utf-8'))
    if args.sync_loop:
        enable_loop_sync(job)
    job['nativeDigests'] = [digest((folder/row[0]).read_bytes()) for row in job['frames']]
    if job['nativeDigests'][-1] != digest(args.native.read_bytes()):
        raise ValueError('final native screenshot differs from the trace')
    job['binary'] = native['binary']['sha256']
    site = ROOT / 'web/public/gallery'
    build = read(site/'build-info.json')
    if (build['inputsSha256'] != read(ROOT/'web/src/data/wasm-parity.json')['inputsSha256']
            or build['artifactSha256'] != digest((site/'herogpui_web_bg.wasm').read_bytes())
            or build['glueSha256'] != digest((site/'herogpui_web.js').read_bytes())):
        raise ValueError('stale local gallery artifact')
    job['web'] = build
    path.mkdir()
    (path/'plan.json').write_text(json.dumps(job, indent=2) + '\n', encoding='utf-8')
    subprocess.run(['node', HERE/'replay.mjs', path], cwd=ROOT, check=True)
    result = measure(path, folder, job)
    (path/'comparison.json').write_text(json.dumps(result, indent=2) + '\n', encoding='utf-8')
    print(f"{len(result['frames'])} frames on each surface. Inspect {path}/comparison.json")


if __name__ == '__main__':
    main()
