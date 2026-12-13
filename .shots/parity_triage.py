"""Read-only development triage. Never refresh or promote an inventory record.

python3 .shots/parity_triage.py --baseline target/final46 --batch target/final87/comparison.json
Pass additional --batch files in capture order. The baseline is compare.py's
two tagged and two supplemental reports, not the image directories.
"""
from collections import defaultdict, Counter
from functools import lru_cache
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

from interaction_inventory import (ROOT, INVENTORY, EXAMPLES, PINNED_RELEASE,
                                   gallery_section_id, json_digest, write_json_atomic)

METRICS = ('nativeReference', 'webReference', 'nativeWeb')
SIZES = ('1024x681', '360x640')
SURFACES = ('upstream', 'native', 'wasm', 'tests')
EVIDENCE = ROOT / 'docs/parity/evidence/0.16.3-motion'
PURPOSE = 'Diagnostic only. Build matches do not verify release cases.'


def unique(entries):
    out = {}
    for key, value in entries:
        if key in out:
            raise ValueError(f'duplicate key: {key}')
        out[key] = value
    return out


@lru_cache(None)
def read(path):
    return json.loads(path.read_text(encoding='utf-8'), object_pairs_hook=unique)


@lru_cache(None)
def sha(path):
    if not path.is_file():
        return None
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def build_identity():
    script = ('import {inputsHash} from "./web/scripts/extract-wasm-sections.mjs";'
              'console.log(inputsHash(process.cwd()))')
    inputs = subprocess.check_output(['node', '--input-type=module', '-e', script],
                                     cwd=ROOT, text=True).strip()
    public = ROOT / 'web/public/gallery'
    info = public / 'build-info.json'
    web = read(info) if info.exists() else {}
    artifact = None
    if (web.get('inputsSha256') == inputs and web.get('artifactSha256')
            and sha(public / 'herogpui_web_bg.wasm') == web['artifactSha256']
            and sha(public / 'herogpui_web.js') == web['glueSha256']):
        artifact = web['artifactSha256']
    return dict(inputsSha256=inputs, artifactSha256=artifact,
                nativeBinarySha256=sha(ROOT / 'target/debug/herogpui-gallery'))


def build_status(record, builds):
    if any(record.get(k) and builds.get(k) and record[k] != builds[k] for k in builds):
        return 'obsolete'
    if not all(builds.values()) or not all(record.get(k) for k in builds):
        return 'unidentified'
    return 'local-build-match'


def examples():
    out = {}
    for slug, rows in read(ROOT / EXAMPLES).items():
        for row in rows:
            key = gallery_section_id(slug, row['heading']).removeprefix('gallery/')
            if key in out:
                raise ValueError(f'conflicting gallery id: {key}')
            out[key] = json_digest(row)
    if not out:
        raise ValueError('empty gallery')
    return out


def locate(data, path):
    """Evidence uses literal slash-containing IDs as well as nested paths."""
    if not path:
        return data
    if not isinstance(data, dict):
        return None
    if path in data:
        return data[path]
    for sep in ('/', '.'):
        pieces = path.split(sep)
        for i in range(len(pieces)-1, 0, -1):
            key = sep.join(pieces[:i])
            if key in data:
                return locate(data[key], sep.join(pieces[i:]))
    return None


def evidence_run(doc, key):
    for table in (doc, doc.get('runs'), doc.get('loopChecks', {}).get('sequences')):
        found = locate(table, key)
        if found is not None:
            return found
    return None


def interaction(row, catalog, builds):
    port = row['port']
    heading = port.get('gallerySection')
    section = gallery_section_id(port['module'], heading)[8:] if heading else None
    config = row['configuration']
    flags, refs = set(), {}
    if section not in catalog:
        flags.add('no-current-gallery-id')
    if row['upstream'].get('tag') != PINNED_RELEASE:
        flags.add('obsolete-upstream')
    for surface in SURFACES:
        refs[surface] = []
        for ref in row['evidence'].get(surface, []):
            if isinstance(ref, str):
                flags.add("unhashed-" + surface)
                continue
            path = ROOT / ref['path']
            if not sha(path) or sha(path) != ref.get('sha256'):
                flags.add('missing-or-stale-file')
                refs[surface].append(dict(ref, rejected='missing-or-stale-file'))
                continue
            item = dict(ref)
            if ref.get('run'):
                doc = read(path)
                run = evidence_run(doc, ref['run'])
                if run is None:
                    flags.add('unresolved-run')
                    continue
                if isinstance(run, dict):
                    for field in ('theme', 'viewport', 'motion', 'fps'):
                        if field in run and field in config and run[field] != config[field]:
                            flags.add('conflicting-' + field)
                    if run.get('section', heading) != heading:
                        flags.add('conflicting-section')
                    if run.get('comparisons'):
                        item['comparisons'] = run['comparisons']
                    identity = dict(artifactSha256=doc.get('artifact', {}).get('artifactSha256'),
                                    inputsSha256=run.get('webInputsSha256', doc.get('artifact', {}).get('inputsSha256')),
                                    nativeBinarySha256=doc.get('nativeBinarySha256'))
                    item['build'] = build_status(identity, builds)
            refs[surface].append(item)
        if not any('rejected' not in r for r in refs[surface]):
            flags.add('missing-' + surface)
    return dict(id=row['id'], section=section, configuration=config, state=row['state'],
                recordedStatus=row['status'], evidence=refs, flags=sorted(flags))


def batches(path):
    doc = read(path)
    if doc.get('tag') != PINNED_RELEASE or doc['motion'] != 'reduce' or doc['stage'] != 'plain' or doc['scale'] != 2:
        raise ValueError(f'incompatible capture contract: {path}')
    corpus = doc.get('corpus', 'tagged')
    if corpus not in ('tagged', 'supplemental'):
        raise ValueError(f'invalid corpus: {path}')
    for name, run in (doc['runs'] if 'runs' in doc else {'batch': doc}).items():
        for case, result in run['cases'].items():
            key, size, theme = case.rsplit('/', 2)
            if corpus == 'supplemental':
                fixture = ROOT / '.shots/reference/supplemental' / (key + '.tsx')
                if (result['demo'] != key or not result.get('sourceSHA256') or
                        not fixture.resolve().is_relative_to((ROOT / '.shots/reference/supplemental').resolve())
                        or result['sourceSHA256'] != sha(fixture)):
                    raise ValueError(f'mismatched supplemental source: {key}')
            yield key, size, theme, dict(result['after'], candidate=result['demo'],
                referenceSHA256=result.get('referenceSHA256'),
                nativeBinarySha256=result.get('nativeBinarySHA256', run.get('nativeBinarySha256')),
                inputsSha256=run.get('inputsSha256'), artifactSha256=run.get('artifactSha256'),
                source=f'{path.name}#{name}', corpus=corpus, referenceImages=result.get('referenceImages'))


def artifact_identity(build):
    return dict(nativeBinarySha256=build['nativeBinarySha256'],
                inputsSha256=build['artifact']['inputsSha256'],
                artifactSha256=build['artifact']['artifactSha256'])


def reference_layouts(baseline):
    """Use optional archived DOM measurements only for identical reference PNGs."""
    layouts = {}
    for size in SIZES:
        width, height = map(int, size.split('x'))
        for corpus in ('tagged', 'supplemental'):
            path = baseline / f'{corpus}-{size}' / 'manifest.json'
            if not path.exists():
                continue
            doc = read(path)
            viewport = doc['viewport']
            if (doc['corpus'] != corpus or doc['version'] != PINNED_RELEASE.removeprefix('v')
                    or (viewport['width'], viewport['height'], viewport['deviceScaleFactor'])
                    != (width, height, 2) or not doc['results']):
                raise ValueError(f'incompatible reference layout: {path}')
            for row in doc['results']:
                key = (corpus, size, row['theme'], row['id'], row['sha256'])
                if key in layouts:
                    raise ValueError(f'duplicate reference layout: {key}')
                if not row['stable']:
                    continue
                boxes = row['boxes']
                overflow = row['scrollWidth'] > width or any(
                    b['x'] < 0 or b['x'] + b['width'] > width for b in boxes)
                layouts[key] = dict(scrollWidth=row['scrollWidth'], boxes=boxes,
                                    horizontalOverflow=overflow)
    return layouts


def observations(baseline, extra):
    review = read(EVIDENCE / 'reference-review.json')
    known = {screen[k]['comparisonSha256'] for screen in review['screens']
             for k in ('tagged','supplemental')}
    for size in SIZES:
        for corpus in ('tagged', 'supplemental'):
            path = baseline / f'{corpus}-{size}.json'
            report = read(path)
            viewport = report['viewport']
            if (report['corpus'] != corpus or viewport['deviceScaleFactor'] != 2
                    or f"{viewport['width']}x{viewport['height']}" != size or not report['results']):
                raise ValueError(f'bad baseline: {path}')
            identity = {}
            if sha(path) in known:
                identity = artifact_identity(review)
            seen = set()
            for row in report['results']:
                row_id = (row['id'], row['theme'])
                if row_id in seen:
                    raise ValueError(f'duplicate observation: {row_id} in {path}')
                seen.add(row_id)
                yield row['id'], size, row['theme'], dict(identity, **row, source=path.name, corpus=corpus)
    for stem in ('faq-surface-layout', 'button-group-card', 'alert-responsive',
                 'tag-group-layout', 'table-tracks'):
        doc = read(EVIDENCE / (stem + '.json'))
        if doc['stage'] != 'plain' or doc['motion'] != 'reduce':
            raise ValueError(f'incompatible stage or motion: {stem}')
        identity = artifact_identity(doc['after'])
        for size, records in doc['resting'].items():
            for filename, value in records.items():
                key, theme = filename.removesuffix('.png').rsplit('-', 1)
                data = value['after']
                # Extra breakpoint captures have no matching baseline viewport.
                # Use the explicit pin in the Alert report, never a guess by slug.
                if (stem == 'alert-responsive' and key == 'alert/usage' and size not in SIZES
                        and doc.get('reference') == 'HeroUI 3.2.7 alert/basic' and data.get('referenceSHA256')):
                    yield key, size, theme, dict(identity, **data, source=stem, corpus='tagged', candidate='alert/basic')
                    continue
                # Attach only the baseline reference whose actual digest matches.
                yield key, size, theme, dict(identity, **data, source=stem, corpus="by-digest")
    for path in [EVIDENCE / (stem + '.json') for stem in
                 ('release-and-scroll', 'choices-overlays-and-lists', 'pickers-and-fields',
                  'navigation-and-layout', 'local-compositions')] + extra:
        for key, size, theme, data in batches(path):
            data['source'] = f'{path.parent.name}/{data["source"]}'
            yield key, size, theme, data


def summarize(history, expected):
    flags = set()
    tagged = [r for r in history if r['corpus'] == 'tagged' and r.get('candidate')]
    mappings = {r['candidate'] for r in tagged}
    hashes = {r.get('referenceSHA256') for r in tagged} - {None}
    if not expected:
        flags.add('no-tagged-mapping')
    elif not tagged:
        flags.add('missing-tagged-observation')
    if len(mappings) > 1 or mappings - {expected} or len(hashes) > 1:
        flags.add('conflicting-mapping')
    if not history:
        flags.add('missing-observation')
        return flags, None
    last = history[-1]
    if last['corpus'] == 'by-digest':
        flags.add('unresolved-reference-digest')
    if last['corpus'] == 'supplemental':
        flags.add('supplemental')
    for field, surface in [('nativeSHA256', 'native'), ('webSHA256', 'wasm')]:
        if not last.get(field):
            flags.add('missing-' + surface)
    if not last.get('referenceSHA256'):
        flags.add('missing-reference')
    if any(r.get('referenceImages') in ('failed', 'pending', 'unobserved')
           and r.get('referenceSHA256') == last.get('referenceSHA256') for r in history):
        flags.add('reference-image-load')
    for name in METRICS:
        if not last.get(name):
            flags.add('missing-' + name)
    return flags, last


def resting_link(spec):
    """Only exact state, motion, theme and viewport matches share a case."""
    cfg = spec['configuration']
    view = cfg.get('viewport') or {}
    if (spec['state'] != 'rest' or cfg.get('motion') != 'reduce' or cfg.get('stage') != 'plain'
            or cfg.get('theme') not in ('light', 'dark') or not spec['section']
            or view.get('deviceScaleFactor') != 2 or view.get('mobile') is not False
            or not view.get('width') or not view.get('height')):
        return None
    size = f"{view['width']:g}x{view['height']:g}"
    return f"{spec['section']}/{size}/{cfg['theme']}/rest"


def deltas(cases):
    """Compare only the last two measurements on identical tagged pixels."""
    stats = defaultdict(lambda: defaultdict(Counter))
    for case in cases.values():
        history = case['observations']
        if len(history) < 2 or 'conflicting-mapping' in case['flags']:
            continue
        a, b = history[-2:]
        if (b['build'] != 'local-build-match' or a['corpus'] != 'tagged'
                or b['corpus'] != 'tagged' or not b.get('referenceSHA256')
                or a.get('referenceSHA256') != b['referenceSHA256']):
            continue
        for name in METRICS:
            if name not in a or name not in b:
                continue
            old, new = a[name]['absoluteError'], b[name]['absoluteError']
            for group in ('all', case['viewport'], case['section'].split('/')[0]):
                out = stats[group][name]
                out['before'] += old
                out['after'] += new
                out['cases'] += 1
                out['better' if new < old else 'worse' if new > old else 'same'] += 1
    return stats


def triage(baseline, extra):
    read.cache_clear()
    sha.cache_clear()
    catalog = examples()
    builds = build_identity()
    pairs = read(ROOT / '.shots/reference/candidates.json')
    inventory = read(ROOT / INVENTORY)
    specs, seeds = [], {}
    seen = set()
    for row in inventory['specimens']:
        if row['id'] in seen:
            raise ValueError('duplicate spec ' + row['id'])
        seen.add(row['id'])
        if row['scope'] == 'gallery-section':
            seeds[row['id'][8:]] = row['source']['contentSha256']
        else:
            specs.append(interaction(row, catalog, builds))
    histories = defaultdict(list)
    for key, size, theme, data in observations(baseline, extra):
        if not all(n.isdigit() for n in size.split("x")) or size.count("x") != 1 or theme not in ('light', 'dark'):
            raise ValueError(f'unrecognized dimensions: {key}/{size}/{theme}')
        history = histories[key, size, theme]
        if data['corpus'] == 'by-digest':
            for old in reversed(history):
                if data.get('referenceSHA256') and old.get('referenceSHA256') == data['referenceSHA256']:
                    data.update(corpus=old['corpus'], candidate=old.get('candidate'))
                    break
        data['build'] = build_status(data, builds)
        history.append(data)
    layouts = reference_layouts(baseline)
    cases, causes, groups = {}, defaultdict(set), defaultdict(Counter)
    additional = defaultdict(set)
    for key, size, _ in histories:
        additional[key].add(size)
    for key in sorted(catalog):
        sizes = set(SIZES) | additional[key]
        for size in sorted(sizes):
            for theme in ('light', 'dark'):
                history = histories.get((key, size, theme), [])
                flags, last = summarize(history, pairs.get(key))
                layout = layouts.get((last['corpus'], size, theme, last.get('candidate'),
                                      last.get('referenceSHA256'))) if last else None
                if layout and layout['horizontalOverflow']:
                    flags.add('reference-horizontal-overflow')
                if last and last['build'] == 'local-build-match' and len(history) > 1:
                    prior = history[-2]
                    if (last.get('referenceSHA256') and last.get('referenceSHA256') == prior.get('referenceSHA256')
                            and 'conflicting-mapping' not in flags):
                        for metric in METRICS:
                            if metric in last and metric in prior and last[metric]['absoluteError'] > prior[metric]['absoluteError']:
                                flags.add('increased-' + metric)
                if key not in seeds:
                    flags.add('missing-inventory-seed')
                elif seeds[key] != catalog[key]:
                    flags.add('changed-gallery-source')
                if last:
                    flags.add(last['build'])
                    for metric in METRICS:
                        if last.get(metric, {}).get('changedPixels'):
                            prefix = '' if metric == 'nativeWeb' or last['corpus'] == 'tagged' else last['corpus'] + '-'
                            flags.add(prefix + metric + '-difference')
                            if last['corpus'] == 'tagged' or metric == 'nativeWeb':
                                groups[key.split('/')[0]][metric] += last[metric]['absoluteError']
                for flag in flags:
                    causes[flag].add(key)
                cases[f'{key}/{size}/{theme}/rest'] = dict(
                    section=key, viewport=size, theme=theme, state='rest',
                    flags=sorted(flags), referenceLayout=layout, observations=history, specs=[])
    linked = 0
    by_section = defaultdict(list)
    for spec in specs:
        if spec['section']:
            by_section[spec['section']].append(spec['id'])
        link = resting_link(spec)
        if link in cases:
            cases[link]['specs'].append(spec['id'])
            linked += 1
        for ref in spec['evidence']['native']:
            if ref.get('build') and spec['section'] in catalog:
                causes['interaction-' + ref['build']].add(spec['section'])
        for flag in spec['flags']:
            if spec['section'] in catalog:
                causes['interaction-' + flag].add(spec['section'])
    for key in catalog:
        def errors(size):
            rows = [cases[f'{key}/{size}/{t}/rest']['observations'] for t in ('light','dark')]
            if all(h and h[-1]['corpus'] == 'tagged' and h[-1].get('nativeReference') and
                   h[-1].get('webReference') for h in rows):
                return [sum(h[-1][m]['absoluteError'] for h in rows) for m in METRICS[:2]]
        wide, narrow = map(errors, SIZES)
        if wide and narrow and all(n > 2*w and n > 1000000 for n,w in zip(narrow, wide)):
            causes['narrow-error-over-double-on-both-ports'].add(key)
            if key.split('/')[0] in ('select', 'autocomplete'):
                causes['responsive-picker-review'].add(key)
    def breakdown(status):
        rows = [c for c in cases.values() if status in c['flags']]
        return {flag: len({c['section'] for c in rows if flag in c['flags']})
                for flag in sorted({flag for c in rows for flag in c['flags']})}
    return dict(target=PINNED_RELEASE, builds=builds,
                byBuild={status:breakdown(status) for status in ('local-build-match','obsolete','unidentified')},
                purpose=PURPOSE,
                distinct=dict(examples=len(catalog), resting=len(cases), interactionSpecs=len(specs),
                              linkedRestSpecs=linked, combinedCases=len(cases) + len(specs) - linked,
                              observedResting=sum(bool(c['observations']) for c in cases.values())),
                removedExamples=sorted((set(seeds) | {k for k,_,_ in histories}) - catalog.keys()),
                ranked=[dict(issue=f, affected=len(ids), examples=sorted(ids))
                        for f, ids in sorted(causes.items(), key=lambda p:(-len(p[1]),p[0]))],
                buildCounts=Counter(case['observations'][-1]['build'] if case['observations']
                                    else 'missing' for case in cases.values()),
                localVsPrevious=deltas(cases), absoluteErrors=groups, resting=cases,
                specsBySection=by_section, interactionSpecs=specs)


def check_output(output, baseline, extra):
    """Allow repeat diagnostics without replacing an input or unrelated file."""
    inputs = [baseline / f'{corpus}-{size}.json'
              for size in SIZES for corpus in ('tagged', 'supplemental')]
    if output.resolve() in {p.resolve() for p in [*inputs, *extra]}:
        raise ValueError('output must not replace a capture report')
    if output.is_symlink():
        raise ValueError('output must not replace a symlink')
    if output.exists():
        try:
            previous = read(output)
        except (OSError, ValueError) as exc:
            raise ValueError('output is not a triage report') from exc
        if not isinstance(previous, dict) or previous.get('purpose') != PURPOSE:
            raise ValueError('output is not a triage report')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline', type=Path, required=True)
    parser.add_argument('--batch', type=Path, action='append', default=[])
    parser.add_argument('--output', type=Path, default=ROOT / 'target/parity-triage.json')
    args = parser.parse_args()
    try:
        check_output(args.output, args.baseline, args.batch)
    except ValueError as exc:
        parser.error(str(exc))
    result = triage(args.baseline, args.batch)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    write_json_atomic(args.output, result)
    print(result['distinct'], result['buildCounts'])
    print(json.dumps(result['localVsPrevious'].get('all', {})))
    for group in result['ranked']:
        print(group['affected'], group['issue'])
