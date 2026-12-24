"""Refresh/check the parity work queue without turning inventory into proof.

    python .shots/interaction_inventory.py --refresh
    python .shots/interaction_inventory.py --check
    python .shots/interaction_inventory.py --check --fingerprint SPECIMEN_ID
    python .shots/interaction_inventory.py --record-review SPECIMEN_ID --status verified [--note TEXT]
    python .shots/interaction_inventory.py --refresh-evidence SPECIMEN_ID
    python .shots/interaction_inventory.py --refresh-evidence --all-stale

Each specimen is invalidated only by its own scoped inputs (see "Scoped
(per-specimen) verification inputs" below); `--fingerprint` prints the value a
reviewer records as `verified_snapshot`.

`--refresh-evidence` re-runs the recorded command of each stale `tests` tool
reference, and only when it exits 0 re-hashes that file; captured upstream,
native and wasm data is never re-hashed (a changed file there means re-capture).

Pass --upstream and --baseline to refresh tagged demo/source inventories too.
Those directories must be verified extractions of the commits already recorded
in the inventory; this command never changes the upstream release or fetches main.
"""
from __future__ import annotations

import argparse
from copy import deepcopy
from datetime import date
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from bundle import PINNED_RELEASE
from test_evidence import TestEvidence, problems as test_problems

ROOT = Path(__file__).resolve().parent.parent
INVENTORY = Path('docs/parity/interaction-inventory.json')
EXAMPLES = Path('web/src/data/rust-examples.json')
REFERENCE = Path('web/src/data/reference.json')
CATALOG = Path('web/src/data/catalog.json')
RUNS = Path('docs/parity/runs')
WASM_PARITY = Path('web/src/data/wasm-parity.json')
STATUSES = {
    'unreviewed', 'specified', 'measured-gap', 'implemented-unverified',
    'verified', 'intentional-deviation', 'platform-limited', 'not-applicable',
}
SPECIMEN_SCHEMA_VERSION = 3
INPUT_FILES = (
    'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml', '.gitattributes',
    'gallery/Cargo.toml', 'web/pnpm-lock.yaml', 'web/package.json', 'web/next.config.ts',
    # The web-gallery artifact itself is not committed (CI publishes it keyed
    # by the wasm build inputs, which the Rust sources above already are);
    # its hosting page is.
    'web/public/gallery/index.html', 'crates/herogpui-web/index.html',
    '.shots/heroui-bundle.txt.gz', '.shots/heroui-css-v3.2.7.tar.gz',
    '.shots/heroui-demos-v3.2.7.tar.gz',
)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def json_digest(value):
    return digest(json.dumps(value, sort_keys=True, ensure_ascii=False).encode())


def read_json(path):
    return json.loads(path.read_text(encoding='utf-8'))


def write_json_atomic(path, value):
    """Do not truncate recorded evidence if serialization or writing fails."""
    data = json.dumps(value, indent=2, ensure_ascii=False) + '\n'
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(mode='w', encoding='utf-8', newline='\n', dir=path.parent,
                                         prefix='.' + path.name + '.', delete=False) as handle:
            temporary = Path(handle.name)
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        temporary.replace(path)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)


REGEN_SCRIPT = Path('.shots/regen.sh')
# Reference pairing data the tooling reads but that defines which upstream demo a
# specimen is compared with: an input, unlike the scripts around it.
REFERENCE_DATA = ('.shots/reference/candidates.json',)


def _expand_braces(text):
    match = re.search(r'\{([^{}]*)\}', text)
    if not match:
        return [text]
    return [item for option in match.group(1).split(',')
            for item in _expand_braces(text[:match.start()] + option + text[match.end():])]


def generated_outputs(root):
    """Repository paths `regen.sh` writes under `web/`, read from its `outputs:` lines.

    Rust crates, embedded fonts and Lucide assets are rendering inputs even
    though a generator writes them; the website data under `web/` and the
    `docs/` artifacts are derived from sources that are already hashed, so a
    branch that regenerates them must not also rewrite the fingerprint.
    """
    text = (root / REGEN_SCRIPT).read_text(encoding='utf-8')
    found = set()
    for line in re.findall(r'echo "outputs:\s*([^"]*)"', text):
        for part in _expand_braces(line):
            found.update(token.strip() for token in re.split(r',\s+', part) if token.strip().startswith('web/'))
    if not any(path.startswith('web/src/data/') for path in found):
        raise ValueError(f'{REGEN_SCRIPT}: no web/src/data outputs found; the generated-file rule cannot be derived')
    return found


def source_snapshot(root):
    """Hash what determines rendered/interactive behavior and its upstream reference.

    That is the crates, the gallery, the embedded fonts and assets, the web host,
    workspace pins, and the pinned upstream archives and reference sources. Audit
    and driver scripts (`.shots/*.py`, `.shots/reference/*.{py,mjs}`, `web/scripts`)
    are not inputs: a script that is evidence is hashed in the evidence item that
    names it, and `--refresh-evidence` re-attests it. Files `regen.sh` writes
    under `web/` are derived and excluded as well.
    """
    files = set()
    files.update(root / name for name in REFERENCE_DATA if (root / name).is_file())
    files.update(p for p in (root / '.shots/reference/supplemental').rglob('*.tsx') if p.is_file())
    for directory in ('crates', 'gallery/src'):
        files.update(p for p in (root / directory).rglob('*.rs') if p.is_file())
        files.update(p for p in (root / directory).rglob('Cargo.toml') if p.is_file())
    for directory in ('gallery/assets', 'crates/herogpui-web/fonts', 'web/public/gallery/fonts', 'web/src'):
        files.update(p for p in (root / directory).rglob('*') if p.is_file())
    for name in INPUT_FILES:
        path = root / name
        if not path.is_file():
            raise ValueError(f'missing inventory input: {name}')
        files.add(path)
    generated = generated_outputs(root)
    # Build output follows whatever was last compiled in this checkout, and a
    # fresh CI checkout has none of it; only repository sources invalidate.
    files = {p for p in files if not {'target', '.git'}.intersection(p.relative_to(root).parts)
             and p.relative_to(root).as_posix() not in generated}
    if not any(p.suffix == '.rs' for p in files):
        raise ValueError('no Rust sources found')
    # By name, not by Path: Windows compares paths without case, so the two hosts
    # would write the same inventory in different orders.
    hashes = {p.relative_to(root).as_posix(): digest(p.read_bytes())
              for p in sorted(files, key=lambda p: p.relative_to(root).as_posix())}
    return {'sha256': json_digest(hashes), 'files': hashes}


# --- Scoped (per-specimen) verification inputs ---------------------------------
#
# A specimen review is only voided by inputs that can change *that specimen's*
# verdict. The whole-tree digest (`verification_fingerprint`) is kept as an
# informational freshness stamp for the checked-in file, never as an
# invalidation trigger. A specimen's fingerprint (`specimen['inputs']`) hashes:
#
#   global     -> `is_global_input`: workspace/toolchain pins, the theme, core
#                 and facade crates, the shared `util`/`anim`/`a11y`/`traits`
#                 modules and `lib.rs`, source fonts, the pinned upstream
#                 archives, and the pinned upstream release record plus the
#                 tagged upstream changes that belong to no single component.
#   component  -> `COMPONENT_MODULES[slug]`'s Rust module, the modules it names
#                 with `crate::` (one level; a transitive closure covers the
#                 whole crate because the modules reference each other in a
#                 cycle), the integration tests named after those modules, its
#                 `reference.json` row, its upstream demo rows and the tagged
#                 upstream changes for it.
#   section    -> the specimen's own gallery example body (content hash of its
#                 `port.gallerySection`; the whole page's sections when the
#                 specimen names none).
#   platform-harness specimens also hash the web host (`crates/herogpui-web`,
#   the gallery host page, the preview frame).
#
# A specimen whose `port.module` names no mapped component is `unscoped`: it
# hashes every component module as well, so it is invalidated by any
# implementation change (conservative, never silent). Drivers, scripts, docs,
# the catalog and unrelated components' sources are not inputs.
SRC_DIR = 'crates/herogpui-components/src'
TESTS_DIR = 'crates/herogpui-components/tests'
REVIEWED_STATUSES = ('verified', 'intentional-deviation', 'platform-limited', 'not-applicable')
GLOBAL_MODULES = frozenset({'lib', 'util', 'anim', 'a11y', 'traits'})
GLOBAL_EXACT = frozenset({
    'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml',
    'crates/herogpui-components/Cargo.toml',
    '.shots/heroui-bundle.txt.gz', '.shots/heroui-css-v3.2.7.tar.gz',
    '.shots/heroui-demos-v3.2.7.tar.gz',
})
GLOBAL_PREFIXES = ('crates/herogpui-theme/', 'crates/herogpui-core/', 'crates/herogpui/',
                   SRC_DIR + '/a11y/')
HARNESS_EXACT = frozenset({'web/public/gallery/index.html', 'crates/herogpui-web/index.html',
                           'web/src/components/preview/gallery-frame.tsx'})
HARNESS_PREFIXES = ('crates/herogpui-web/src/',)
# Gallery slug -> the module under SRC_DIR that implements it (file or directory).
COMPONENT_MODULES = {
    'accordion': 'accordion', 'alert': 'alert', 'alert-dialog': 'alert_dialog',
    'autocomplete': 'autocomplete', 'avatar': 'avatar', 'avatar-group': 'avatar_group',
    'badge': 'badge', 'breadcrumbs': 'breadcrumbs', 'button': 'button',
    'button-group': 'button_group', 'calendar': 'calendar', 'card': 'card',
    'checkbox': 'checkbox', 'checkbox-group': 'checkbox', 'chip': 'chip',
    'close-button': 'close_button', 'color-area': 'color_picker',
    'color-field': 'color_picker', 'color-picker': 'color_picker',
    'color-slider': 'color_picker', 'color-swatch': 'color_picker',
    'color-swatch-picker': 'color_picker', 'combo-box': 'combo_box',
    'date-field': 'date_picker', 'date-picker': 'date_picker',
    'date-range-picker': 'date_picker', 'disclosure': 'disclosure', 'drawer': 'drawer',
    'dropdown': 'dropdown', 'fieldset': 'field', 'form': 'form', 'input': 'input',
    'input-group': 'input_group', 'input-otp': 'input_otp', 'kbd': 'kbd',
    'label-messages': 'field', 'link': 'link', 'list-box': 'list_box', 'meter': 'meter',
    'modal': 'modal', 'number-field': 'number_field', 'pagination': 'pagination',
    'popover': 'popover', 'progress-bar': 'progress', 'progress-circle': 'progress',
    'radio-group': 'radio_group', 'range-calendar': 'range_calendar',
    'scroll-shadow': 'scroll_shadow', 'search-field': 'input', 'select': 'select',
    'separator': 'separator', 'sheet': 'sheet', 'skeleton': 'skeleton', 'slider': 'slider',
    'spinner': 'spinner', 'surface': 'surface', 'switch': 'switch', 'table': 'table',
    'tabs': 'tabs', 'tag-group': 'tag_group', 'text-area': 'textarea',
    'text-field': 'input', 'time-field': 'time_field', 'toast': 'toast',
    'toggle-button': 'toggle_button', 'toolbar': 'toolbar', 'tooltip': 'tooltip',
    'typography': 'typography',
}
# Upstream component directory/stylesheet names that differ from the gallery slug.
UPSTREAM_ALIASES = {
    'textfield': 'text-field', 'textarea': 'text-area', 'radio': 'radio-group',
    'tag': 'tag-group', 'menu': 'dropdown', 'menu-item': 'dropdown',
    'menu-section': 'dropdown', 'list-box-item': 'list-box', 'list-box-section': 'list-box',
    'switch-group': 'switch', 'calendar-year-picker': 'calendar',
    'color-input-group': 'color-picker', 'date-input-group': 'date-picker',
    'disclosure-group': 'disclosure', 'toggle-button-group': 'toggle-button',
    'label': 'label-messages', 'description': 'label-messages',
    'field-error': 'label-messages', 'error-message': 'label-messages',
}
_UPSTREAM_PATHS = (re.compile(r'packages/react/src/components/([^/]+)/'),
                   re.compile(r'packages/styles/src/components/([^/]+)/'),
                   re.compile(r'packages/styles/components/([^/]+)\.css$'))


def is_global_input(path):
    if path in GLOBAL_EXACT or path.startswith(GLOBAL_PREFIXES):
        return True
    if path in (f'{SRC_DIR}/{name}.rs' for name in GLOBAL_MODULES):
        return True
    if any(path.startswith(f'{SRC_DIR}/{name}/') for name in GLOBAL_MODULES):
        return True
    return path.endswith('.source.ttf') and path.startswith('crates/herogpui-web/fonts/')


def is_harness_input(path):
    return path in HARNESS_EXACT or path.startswith(HARNESS_PREFIXES)


def upstream_owner(name, slugs):
    """Gallery slug that owns an upstream component name, or None."""
    name = UPSTREAM_ALIASES.get(name, name)
    return name if name in slugs else None


def upstream_change_owner(path, slugs):
    for pattern in _UPSTREAM_PATHS:
        match = pattern.match(path)
        if match:
            return upstream_owner(match.group(1), slugs)
    return None


def module_files(files, module):
    return sorted(p for p in files if p == f'{SRC_DIR}/{module}.rs' or p.startswith(f'{SRC_DIR}/{module}/'))


def module_dependencies(root, paths):
    """Top-level modules a module names through `crate::` (direct, one level)."""
    names = set()
    for path in paths:
        file = root / path
        if not file.is_file():
            continue
        text = file.read_text(encoding='utf-8')
        names.update(re.findall(r'\bcrate::(\w+)', text))
        for block in re.findall(r'use crate::\{([^}]*)\}', text):
            names.update(re.findall(r'\b(\w+)', block))
    return names


def component_file_parts(files, root, slug):
    module = COMPONENT_MODULES[slug]
    own = module_files(files, module)
    if not own:
        raise ValueError(f'{slug}: no sources found for module {module!r} under {SRC_DIR}')
    paths = set(own)
    for dep in sorted(module_dependencies(root, own) - GLOBAL_MODULES - {module}):
        paths.update(module_files(files, dep))
    stems = {module, *(p[len(SRC_DIR) + 1:].split('/')[0].removesuffix('.rs') for p in paths)}
    paths.update(p for p in files if p.startswith(TESTS_DIR + '/') and p.endswith('.rs') and any(
        p.rsplit('/', 1)[1][:-3] == stem or p.rsplit('/', 1)[1].startswith(stem + '_') for stem in stems))
    return {f'file:{p}': files[p] for p in sorted(paths)}


def compute_scoped_inputs(inventory, root, reference):
    """Label -> hash maps for the global inputs and for each component slug."""
    files = inventory['source_snapshot']['files']
    slugs = set(inventory.get('gallery_sections', {}))
    missing = sorted(slugs - COMPONENT_MODULES.keys())
    if missing:
        raise ValueError(f'no source module mapped for {missing}; add them to COMPONENT_MODULES')
    changes = inventory.get('source_changes', [])
    unowned = [(r['path'], r['before_sha256'], r['after_sha256']) for r in changes
               if upstream_change_owner(r['path'], slugs) is None]
    shared = {f'file:{p}': h for p, h in sorted(files.items()) if is_global_input(p)}
    shared['upstream:pin'] = json_digest(inventory.get('upstream'))
    shared['upstream:shared-changes'] = json_digest(unowned)
    demos = {}
    for name, rows in inventory.get('upstream_demos', {}).items():
        owner = upstream_owner(name, slugs)
        if owner:
            demos.setdefault(owner, []).extend((row['path'], row['sha256']) for row in rows)
        else:
            shared.setdefault('upstream:unowned-demos', []).extend((row['path'], row['sha256']) for row in rows)
    if 'upstream:unowned-demos' in shared:
        shared['upstream:unowned-demos'] = json_digest(sorted(shared['upstream:unowned-demos']))
    components = {}
    for slug in sorted(slugs):
        parts = component_file_parts(files, root, slug)
        parts['data:reference'] = json_digest(reference.get(slug))
        parts['upstream:demos'] = json_digest(sorted(demos.get(slug, [])))
        parts['upstream:changes'] = json_digest(sorted(
            (r['path'], r['before_sha256'], r['after_sha256']) for r in changes
            if upstream_change_owner(r['path'], slugs) == slug))
        components[slug] = parts
    return {'global': shared, 'components': components}


def refresh_upstream_inputs(inventory):
    """Recompute only the `upstream:*` labels after the upstream data changed."""
    scoped = inventory['scoped_inputs']
    slugs = set(inventory.get('gallery_sections', {}))
    changes = inventory.get('source_changes', [])
    scoped['global']['upstream:pin'] = json_digest(inventory.get('upstream'))
    scoped['global']['upstream:shared-changes'] = json_digest([
        (r['path'], r['before_sha256'], r['after_sha256']) for r in changes
        if upstream_change_owner(r['path'], slugs) is None])
    scoped['global'].pop('upstream:unowned-demos', None)
    demos = {}
    unowned = []
    for name, rows in inventory.get('upstream_demos', {}).items():
        owner = upstream_owner(name, slugs)
        target = demos.setdefault(owner, []) if owner else unowned
        target.extend((row['path'], row['sha256']) for row in rows)
    if unowned:
        scoped['global']['upstream:unowned-demos'] = json_digest(sorted(unowned))
    for slug, parts in scoped['components'].items():
        parts['upstream:demos'] = json_digest(sorted(demos.get(slug, [])))
        parts['upstream:changes'] = json_digest(sorted(
            (r['path'], r['before_sha256'], r['after_sha256']) for r in changes
            if upstream_change_owner(r['path'], slugs) == slug))


def specimen_component(specimen):
    module = (specimen.get('port') or {}).get('module')
    slug = module.replace('_', '-') if isinstance(module, str) else None
    return slug if slug in COMPONENT_MODULES else None


def section_digest(inventory, specimen, slug):
    rows = inventory.get('gallery_sections', {}).get(slug, [])
    heading = (specimen.get('port') or {}).get('gallerySection')
    match = [row['content_sha256'] for row in rows if row['heading'] == heading]
    return match[0] if match else json_digest([row['content_sha256'] for row in rows])


def specimen_parts(inventory, specimen):
    """Every input hash that can change this specimen's verdict, by label."""
    scoped = inventory['scoped_inputs']
    slug = specimen_component(specimen)
    parts = {f'global:{label}': value for label, value in scoped['global'].items()}
    files = inventory['source_snapshot']['files']
    if slug is None:
        parts.update({f'unscoped:{p}': h for p, h in files.items()
                      if p.startswith((SRC_DIR + '/', TESTS_DIR + '/'))})
    else:
        parts.update({f'component:{label}': value for label, value in scoped['components'][slug].items()})
        parts['section'] = section_digest(inventory, specimen, slug)
    if specimen.get('scope') == 'platform-harness':
        parts.update({f'harness:{p}': h for p, h in files.items() if is_harness_input(p)})
    return parts


def specimen_fingerprint(inventory, specimen):
    return json_digest(specimen_parts(inventory, specimen))


def changed_labels(before, after):
    return sorted(label for label in before.keys() | after.keys() if before.get(label) != after.get(label))


def verification_fingerprint(inventory):
    inputs = {key: inventory.get(key) for key in (
        'source_snapshot', 'gallery_source', 'reference_source', 'catalog_source',
        'upstream', 'upstream_source_snapshot')}
    inputs['upstream_demos'] = {slug: [(row['path'], row['sha256']) for row in rows]
                               for slug, rows in inventory.get('upstream_demos', {}).items()}
    inputs['source_changes'] = [(row['path'], row['before_sha256'], row['after_sha256'])
                                for row in inventory.get('source_changes', [])]
    return json_digest(inputs)


def review_core(entry):
    """What makes two history entries the same review.

    `verified_snapshot` only means something on a `verified` entry; elsewhere it
    is the stale whole-tree fingerprint the retired global rule copied along.
    `invalidation` describes the transition that retired the review, and
    `inputs` is compared separately in `same_review`.
    """
    return {k: v for k, v in entry.items()
            if k not in ('invalidation', 'inputs') and (k != 'verified_snapshot' or entry.get('status') == 'verified')}


def same_review(first, second):
    if review_core(first) != review_core(second):
        return False
    a, b = first.get('inputs'), second.get('inputs')
    return a is None or b is None or a == b


def compact_history(specimen):
    """Drop consecutive duplicate reviews (keeping the latest of each run).

    History grows only when a reviewed specimen's own inputs change, so no cap
    is applied: a cap would silently discard evidence, whereas duplicates carry
    none. Git retains whatever this collapses. An entry with no recorded inputs
    is the same review as a neighbour that has them.
    """
    kept = []
    for entry in specimen.get('review_history', []):
        if kept and same_review(kept[-1], entry):
            kept[-1] = entry if 'inputs' in entry or 'inputs' not in kept[-1] else {**entry, 'inputs': kept[-1]['inputs']}
        else:
            kept.append(entry)
    if kept:
        specimen['review_history'] = kept


def invalidate(specimen, reviewed_inputs, changed, reason='scoped inputs changed'):
    """Retire a review: keep it once in history, then mark the specimen unverified."""
    entry = deepcopy({k: v for k, v in specimen.items() if k not in ('review_history', 'invalidation', 'inputs')})
    if reviewed_inputs is not None:
        entry['inputs'] = reviewed_inputs
    history = specimen.setdefault('review_history', [])
    history.append(entry)
    compact_history(specimen)
    specimen['status'] = 'implemented-unverified'
    specimen.pop('inputs', None)
    specimen['invalidation'] = {'reason': reason, 'changed_inputs': changed[:20],
                                'changed_inputs_total': len(changed)}


def evidence_identity(evidence):
    """The evidence a review rests on: paths, hashes and runs, not the command that reproduces it."""
    return {surface: [{k: v for k, v in item.items() if k != 'command'} if isinstance(item, dict) else item
                      for item in items] for surface, items in (evidence or {}).items()}


def restore_review(specimen, inputs):
    """Re-instate the last invalidated review when its inputs are exactly current."""
    history = specimen.get('review_history') or []
    if specimen.get('status') != 'implemented-unverified' or 'invalidation' not in specimen or not history:
        return
    last = history[-1]
    new_sha = inputs['sha256']
    recorded = (last.get('inputs') or {}).get('sha256')
    if last.get('status') not in REVIEWED_STATUSES or recorded != new_sha:
        return
    if last['status'] == 'verified' and last.get('verified_snapshot') != new_sha:
        return
    if evidence_identity(last.get('evidence')) != evidence_identity(specimen.get('evidence')):
        return  # a review of other evidence (for example, a refreshed tool hash) is not this review
    kept = history[:-1]
    specimen.clear()
    specimen.update({k: v for k, v in last.items() if k != 'inputs'})
    specimen['inputs'] = inputs
    if kept:
        specimen['review_history'] = kept


def apply_scoped_inputs(previous, current):
    """Invalidate exactly the reviewed specimens whose own inputs changed."""
    before = {row['id']: row for row in previous.get('specimens', [])}
    has_baseline = 'scoped_inputs' in previous
    for specimen in current.get('specimens', []):
        compact_history(specimen)
        if isinstance(specimen.get('invalidation'), str):  # pre-scoped records carried a bare sentence
            specimen['invalidation'] = {'reason': specimen['invalidation'], 'changed_inputs': ['unrecorded (pre-scoped rule)'],
                                        'changed_inputs_total': 1}
        if specimen.get('scope') == 'gallery-section' and specimen.get('status') == 'unreviewed':
            specimen.pop('inputs', None)
            continue
        parts = specimen_parts(current, specimen)
        sha = json_digest(parts)
        old = before.get(specimen['id']) or {}
        old_inputs = old.get('inputs') if isinstance(old.get('inputs'), dict) else None
        inputs = {'sha256': sha, 'scope': specimen_component(specimen) or 'unscoped'}
        status = specimen.get('status')
        if status in REVIEWED_STATUSES:
            specimen['inputs'] = inputs
        if status == 'verified':
            stale = specimen.get('verified_snapshot') != sha
        elif status in REVIEWED_STATUSES:
            stale = old_inputs is not None and old_inputs['sha256'] != sha
        else:
            specimen.pop('inputs', None)
            restore_review(specimen, inputs)
            continue
        if stale:
            if old_inputs is not None and has_baseline:
                changed = changed_labels(specimen_parts(previous, old), parts)
            else:
                changed = ['unrecorded baseline']
            invalidate(specimen, old_inputs, changed)


def finish_refresh(previous, current):
    current['verification_sha256'] = verification_fingerprint(current)
    apply_scoped_inputs(previous, current)
    if current != previous:
        current['recorded_on'] = date.today().isoformat()
    return current


# --- Reproducible commands for `tests` tool references -------------------------
#
# A `tests` item is `{path, sha256}`: a hashed file, either a checked-in result
# or a tool/test source. A tool edit alone (a one-line encoding fix) must not
# discard a review, but nothing may be re-hashed on faith. A tool whose checks
# can be re-run here carries `command`; `--refresh-evidence` re-runs it and
# re-hashes only on exit 0. This table is the single source of both the stored
# `command` and what may be executed: a stored command that differs from it is
# never run, so a hand-edited inventory cannot make this tool run anything.
# Tools with no entry (they need a GPU, a browser or captured frames, or have no
# test of their own) stay stale until their evidence is re-captured.
PYTHON_REFERENCE_TESTS = ['uv', 'run', '--no-project', '--with', 'pillow==13.0.0',
                          'python', '-B', '-m', 'unittest', 'discover', '-s', '.shots/reference']
NATIVE_CAPTURE_TESTS = ['uv', 'run', '--no-project', 'python', '-B', '-m', 'unittest', 'discover',
                        '-s', '.shots', '-p', 'test_native_capture.py']
VISUAL_REGRESSION_TESTS = ['uv', 'run', '--no-project', '--with', 'pillow==13.0.0', 'python', '-B', '-m',
                           'unittest', 'discover', '-s', '.shots', '-p', 'test_visual_regression.py']
REPLAY_TIMER_TESTS = ['node', '--test', '.shots/reference/replay-timers.test.mjs']
GALLERY_SMOKE_TESTS = ['node', '--test', 'web/scripts/gallery-smoke.test.mjs']
# Gallery sources whose own `#[cfg(test)]` module can be filtered by path.
GALLERY_TEST_FILTERS = {
    'gallery/src/pages/components/data_display.rs': 'pages::components::data_display::',
    'gallery/src/pages/components/mod.rs': 'pages::components::example_quality::',
}
# `replay.mjs` (a Chrome-driving script) has no test of its own and stays
# command-less: its evidence is re-captured, not re-attested.
EVIDENCE_COMMANDS = {
    '.shots/native_capture.py': NATIVE_CAPTURE_TESTS,
    '.shots/test_native_capture.py': NATIVE_CAPTURE_TESTS,
    '.shots/visual_regression.py': VISUAL_REGRESSION_TESTS,
    '.shots/test_visual_regression.py': VISUAL_REGRESSION_TESTS,
    '.shots/reference/replay.py': PYTHON_REFERENCE_TESTS,
    '.shots/reference/compare.py': PYTHON_REFERENCE_TESTS,
    '.shots/reference/check_skeleton_motion.py': PYTHON_REFERENCE_TESTS,
    '.shots/reference/test_skeleton_motion.py': PYTHON_REFERENCE_TESTS,
    '.shots/reference/check_tree_motion.py': PYTHON_REFERENCE_TESTS,
    '.shots/reference/test_tree_motion.py': PYTHON_REFERENCE_TESTS,
    '.shots/reference/replay-timers.mjs': REPLAY_TIMER_TESTS,
    '.shots/reference/replay-timers.test.mjs': REPLAY_TIMER_TESTS,
    'web/scripts/gallery-smoke.mjs': GALLERY_SMOKE_TESTS,
    'web/scripts/gallery-smoke.test.mjs': GALLERY_SMOKE_TESTS,
    **{path: ['cargo', 'test', '-p', 'herogpui-gallery', '--lib', '--', prefix]
       for path, prefix in GALLERY_TEST_FILTERS.items()},
}
RUST_TEST_FILE = re.compile(re.escape(TESTS_DIR) + r'/([A-Za-z0-9_]+)\.rs$')  # a module of a `suite_*` binary


def rust_suite(root, module):
    """The `suite_*` integration binary that compiles `tests/<module>.rs`, or None."""
    suites = sorted((root / TESTS_DIR).glob('suite_*.rs'))
    return next((suite.stem for suite in suites
                 if f'#[path = "{module}.rs"]' in suite.read_text(encoding='utf-8')), None)


def evidence_command(path, root):
    """The command that re-checks a `tests` file, or None when none can run here."""
    if path in EVIDENCE_COMMANDS:
        return list(EVIDENCE_COMMANDS[path])
    match = RUST_TEST_FILE.match(path)
    suite = rust_suite(root, match.group(1)) if match else None
    return (['cargo', 'test', '-p', 'herogpui-components', '--test', suite, '--', match.group(1) + '::']
            if suite else None)


def hash_legacy_evidence(specimen, root):
    """Turn bare-string evidence references into hashed items, in place.

    A string is `path` or `path::test_name`. The file is hashed as it is now and
    a named test must exist as a live test fn (`test_evidence.problems`); several
    names on one file become one item with `tests`. Nothing is hand-written:
    this is the only producer, and `validate_specimens` rejects a string.
    """
    base = root.resolve()
    for surface in SURFACES:
        items = specimen.get('evidence', {}).get(surface)
        if not items or all(isinstance(item, dict) for item in items):
            continue
        converted, by_path = [], {}
        for item in items:
            if isinstance(item, dict):
                converted.append(item)
                continue
            path, _, name = item.partition('::')
            file = (root / path).resolve()
            if not file.is_relative_to(base) or not file.is_file():
                raise ValueError(f'{specimen["id"]}: {surface} evidence names a missing file: {path}')
            row = by_path.get(path)
            if row is None:
                row = by_path[path] = {'path': path, 'sha256': digest(file.read_bytes())}
                converted.append(row)
            if name:
                crate = Path('crates/herogpui-components')
                if not Path(path).is_relative_to(crate):
                    raise ValueError(f'{specimen["id"]}: named test outside {crate}: {item}')
                issues = test_problems(TestEvidence(Path(path).relative_to(crate).as_posix(), [name]),
                                       root=str(root / crate))
                if issues:
                    raise ValueError(f'{specimen["id"]}: {"; ".join(issues)}')
                row.setdefault('tests', []).append(name)
        specimen['evidence'][surface] = converted
    return specimen


def attach_evidence_commands(specimen, root):
    """Seed `command` on `tests` items from the table; never touches hashes."""
    for item in specimen.get('evidence', {}).get('tests', []):
        command = evidence_command(item['path'], root) if isinstance(item, dict) and 'path' in item else None
        if command:
            item['command'] = command
    return specimen


def merge_record(current, previous, fingerprint):
    """Preserve an unchanged review; retain changed evidence as stale history."""
    if previous and previous.get(fingerprint) == current[fingerprint]:
        return {**previous, **current, 'status': previous.get('status', 'unreviewed')}
    result = {**current, 'status': 'unreviewed'}
    if previous:
        result['history'] = [*previous.get('history', []),
                             {k: v for k, v in previous.items() if k != 'history'}]
    return result


def specimen_key_from_code(code):
    """Return an explicitly claimed gallery key when the example exposes one."""
    match = re.search(r'specimen_body\(\s*["\']([^"\']+)', code)
    return match.group(1) if match else None


def gallery_section_id(slug, heading):
    section_slug = re.sub(r'[^a-z0-9]+', '-', heading.lower()).strip('-') or 'section'
    return f'gallery/{slug}/{section_slug}'


def run_section_results(run, root):
    """(section id, result) pairs a scripted run reports, at the granularity it has."""
    kind = run.get('kind')
    if kind == 'interaction-sweep':
        return [(row['id'], row['result']) for row in run.get('sections', [])]
    if kind == 'wasm-smoke':
        return [(row['id'], 'fail' if 'fail' in (row.get('light'), row.get('dark')) else 'pass')
                for row in run.get('examples', [])]
    if kind == 'native-a11y':
        examples = read_json(root / EXAMPLES)
        titles = {meta.get('title', slug): slug for slug, meta in read_json(root / CATALOG)['components'].items()}
        results = []
        for page in run.get('pages', []):
            slug = titles.get(page['page'])
            if slug is None:
                raise ValueError(f'native-a11y run names an unknown page: {page["page"]}')
            results.extend((gallery_section_id(slug, row['heading']), page['result'])
                           for row in examples.get(slug, []))
        return results
    return []


def scripted_runs(inventory, root):
    """Index `docs/parity/runs/*.json`: hash, kind, currency and per-section counts.

    A run is regression evidence for the inputs it recorded, never a parity
    verdict: nothing here changes a specimen status, and the index is not part
    of `verification_fingerprint`.
    """
    known = {row['id'] for row in inventory.get('specimens', [])}
    known |= {row['id'] for row in inventory.get('retired_specimens', [])}
    wasm_key = read_json(root / WASM_PARITY).get('inputsSha256') if (root / WASM_PARITY).is_file() else None
    rows = []
    for path in sorted((root / RUNS).glob('*.json')):
        data = read_json(path)
        kind = data.get('kind') or ('native-route-smoke' if 'routes' in data else None)
        if not kind:
            raise ValueError(f'{path.name}: scripted run has no kind')
        if data.get('source_sha256'):
            identity = {'source_sha256': data['source_sha256']}
            current = data['source_sha256'] == inventory['source_snapshot']['sha256']
        elif (data.get('artifact') or {}).get('inputsSha256'):
            identity = {'inputs_sha256': data['artifact']['inputsSha256']}
            current = data['artifact']['inputsSha256'] == wasm_key
        else:
            identity = {}
            current = None
        results = run_section_results({**data, 'kind': kind}, root)
        unknown = sorted({sid for sid, _ in results} - known)
        if unknown:
            raise ValueError(f'{path.name}: unknown section ids {unknown[:5]}')
        counts = {state: sum(result == state for _, result in results) for state in ('pass', 'fail', 'skip')}
        rows.append({
            'path': path.relative_to(root).as_posix(),
            'sha256': digest(path.read_bytes()),
            'kind': kind,
            'recorded_on': data.get('recorded_on'),
            'identity': identity,
            'current': current,
            'counts': counts,
            'passing_ids': sorted(sid for sid, result in results if result == 'pass'),
            'failing_ids': sorted(sid for sid, result in results if result == 'fail'),
        })
    return rows


def gallery_specimen(slug, title, row, reference):
    """Seed one honest, unreviewed queue item for each rendered gallery section.

    A section is only an inventory seed: loops and prose can still contain many
    concrete variants and states. Keeping that distinction in the record makes
    it possible to expand the queue without treating a page heading as proof.
    """
    heading = row['heading']
    section_id = gallery_section_id(slug, heading)
    code_sha256 = digest(row['code'].encode())
    content_sha256 = json_digest(row)
    return {
        'id': section_id,
        'component': title,
        'scope': 'gallery-section',
        'status': 'unreviewed',
        'upstream': {
            'tag': PINNED_RELEASE,
            'source': None,
            'selector': None,
            'demoSection': heading,
        },
        'port': {
            'module': slug,
            'galleryPage': title,
            'gallerySection': heading,
            'specimenKey': specimen_key_from_code(row['code']),
        },
        'configuration': {},
        'state': 'section-seed',
        'setup': [],
        'assertions': [
            'Expand this section into concrete variant/state specimens before verification.',
        ],
        'evidence': {'upstream': [], 'native': [], 'wasm': [], 'tests': []},
        'source': {
            'gallery': EXAMPLES.as_posix(),
            'reference': REFERENCE.as_posix(),
            'codeSha256': code_sha256,
            'contentSha256': content_sha256,
            'docsSource': reference.get('docsSource'),
        },
    }


def refresh_gallery(old, root):
    examples = read_json(root / EXAMPLES)
    reference = read_json(root / REFERENCE)
    catalog = read_json(root / CATALOG)['components']
    if not examples or set(examples) != set(reference) or set(examples) != set(catalog):
        raise ValueError('catalog, reference and examples must have the same nonempty component set')
    if any(row['version'] != PINNED_RELEASE.removeprefix('v') for row in reference.values()):
        raise ValueError('reference version differs from the pinned release')
    output = deepcopy(old)
    output['schema_version'] = SPECIMEN_SCHEMA_VERSION
    output['gallery_source'] = {'path': EXAMPLES.as_posix(), 'sha256': digest((root / EXAMPLES).read_bytes())}
    output['reference_source'] = {'path': REFERENCE.as_posix(), 'sha256': digest((root / REFERENCE).read_bytes())}
    output['catalog_source'] = {'path': CATALOG.as_posix(), 'sha256': digest((root / CATALOG).read_bytes())}
    output['source_snapshot'] = source_snapshot(root)
    output['gallery_sections'] = {}
    retired = deepcopy(old.get('retired_gallery_sections', {}))
    for slug, rows in sorted(examples.items()):
        headings = [row['heading'] for row in rows]
        if not headings or len(headings) != len(set(headings)):
            raise ValueError(f'{slug}: empty or duplicate gallery sections')
        prior = {row['heading']: row for row in old.get('gallery_sections', {}).get(slug, [])}
        output['gallery_sections'][slug] = [
            merge_record({'heading': row['heading'], 'code_sha256': digest(row['code'].encode()),
                          'content_sha256': json_digest(row)}, prior.get(row['heading']), 'content_sha256')
            for row in rows
        ]
        removed = [row for heading, row in prior.items() if heading not in headings]
        if removed:
            retired.setdefault(slug, []).extend(removed)
    for slug in set(old.get('gallery_sections', {})) - set(examples):
        retired.setdefault(slug, []).extend(old['gallery_sections'][slug])
    output['retired_gallery_sections'] = retired
    prior_specimens = {row['id']: row for row in old.get('specimens', [])
                       if row.get('scope') == 'gallery-section'}
    # Copies: the refresh rewrites reviewed rows and must never mutate `old`.
    manual_specimens = [attach_evidence_commands(hash_legacy_evidence(deepcopy(row), root), root) for row in old.get('specimens', [])
                        if row.get('scope') != 'gallery-section']
    generated_specimens = []
    active_specimen_ids = set()
    for slug, source_rows in sorted(examples.items()):
        title = catalog[slug].get('title', slug)
        ref = reference[slug]
        for section in source_rows:
            current = gallery_specimen(slug, title, section, ref)
            previous = prior_specimens.get(current['id'])
            if previous:
                current = merge_record(current, previous, 'source')
            generated_specimens.append(current)
            active_specimen_ids.add(current['id'])
    retired_specimens = deepcopy(old.get('retired_specimens', []))
    for specimen_id, previous in prior_specimens.items():
        if specimen_id not in active_specimen_ids and not any(
            row.get('id') == specimen_id for row in retired_specimens
        ):
            retired_specimens.append(previous)
    output['specimens'] = [*manual_specimens, *generated_specimens]
    output['retired_specimens'] = retired_specimens
    output['scripted_runs'] = scripted_runs(output, root)
    output['scoped_inputs'] = compute_scoped_inputs(output, root, reference)
    return finish_refresh(old, output)


def upstream_files(directory, roots):
    files = {}
    for name in roots:
        base = directory / name
        if not base.is_dir():
            raise ValueError(f'missing upstream source root: {base}')
        files.update({p.relative_to(directory).as_posix(): digest(p.read_bytes())
                      for p in sorted(base.rglob('*')) if p.is_file()})
    if not files:
        raise ValueError('empty upstream source inventory')
    return files


def refresh_upstream(old, target, baseline):
    for directory, key in ((target, 'target_tag'), (baseline, 'baseline_tag')):
        version = read_json(directory / 'packages/react/package.json')['version']
        if 'v' + version != old['upstream'][key]:
            raise ValueError(f'{directory}: version does not match {old["upstream"][key]}')
    output = deepcopy(old)
    roots = old['source_change_roots']
    before, after = upstream_files(baseline, roots), upstream_files(target, roots)
    prior = {row['path']: row for row in old['source_changes']}
    output['source_changes'] = []
    for name in sorted(before.keys() | after.keys()):
        if before.get(name) == after.get(name):
            continue
        current = {'path': name, 'before_sha256': before.get(name), 'after_sha256': after.get(name)}
        current['change_sha256'] = json_digest(current)
        previous = prior.get(name)
        if previous and 'change_sha256' not in previous:
            previous = {**previous, 'change_sha256': json_digest({k: previous[k] for k in current if k != 'change_sha256'})}
        output['source_changes'].append(merge_record(current, previous, 'change_sha256'))
    active_changes = {row['path'] for row in output['source_changes']}
    output.setdefault('retired_source_changes', []).extend(
        row for name, row in prior.items() if name not in active_changes)
    demos = target / 'apps/docs/src/demos/en'
    if not demos.is_dir():
        raise ValueError('missing upstream English demos')
    output['upstream_demos'] = {}
    retired_demos = deepcopy(old.get('retired_upstream_demos', {}))
    demo_hashes = {}
    for directory in sorted(p for p in demos.iterdir() if p.is_dir()):
        prior = {row['path']: row for row in old['upstream_demos'].get(directory.name, [])}
        rows = []
        for path in sorted(directory.rglob('*.tsx')):
            name = path.relative_to(target).as_posix()
            demo_hashes[name] = digest(path.read_bytes())
            rows.append(merge_record({'path': name, 'sha256': demo_hashes[name]}, prior.get(name), 'sha256'))
        if rows:
            output['upstream_demos'][directory.name] = rows
    if not output['upstream_demos']:
        raise ValueError('empty upstream demo inventory')
    for slug, rows in old['upstream_demos'].items():
        removed = [row for row in rows if row['path'] not in demo_hashes]
        if removed:
            retired_demos.setdefault(slug, []).extend(removed)
    output['retired_upstream_demos'] = retired_demos
    hashes = dict(sorted((after | demo_hashes).items()))
    output['upstream_source_snapshot'] = {'sha256': json_digest(hashes), 'files': hashes}
    refresh_upstream_inputs(output)
    return finish_refresh(old, output)


def validate_runs(inventory, root):
    listed = {row['path']: row for row in inventory.get('scripted_runs', [])}
    present = {path.relative_to(root).as_posix() for path in (root / RUNS).glob('*.json')}
    if set(listed) != present:
        raise ValueError(f'scripted runs out of date: {sorted(set(listed) ^ present)}')
    for path, row in listed.items():
        if digest((root / path).read_bytes()) != row['sha256']:
            raise ValueError(f'stale scripted run: {path}')


def unique(entries):
    out = {}
    for key, value in entries:
        if key in out:
            raise ValueError(f'duplicate key: {key}')
        out[key] = value
    return out


def evidence_run(doc, key):
    """Resolve literal run IDs and nested paths without guessing between matches."""
    if not isinstance(doc, dict) or not isinstance(key, str) or not key.strip():
        return None

    def matches(table, path):
        if not isinstance(table, dict):
            return
        if path in table:
            yield table[path]
        for index, char in enumerate(path):
            if char in '/.' and path[:index] in table:
                yield from matches(table[path[:index]], path[index + 1:])

    tables = (doc, doc.get('runs'), doc.get('loopChecks', {}).get('sequences'))
    found = [r for table in tables for r in matches(table, key)]
    if len(found) > 1:
        raise ValueError(f'ambiguous evidence run: {key}')
    return found[0] if found else None


def run_conflicts(specimen, run):
    """A matching file digest alone does not establish which recording was used."""
    steps = run if isinstance(run, list) else [run]
    if not steps or any(not isinstance(step, dict) or not step for step in steps):
        return {'unresolved-run'}
    config = specimen.get('configuration', {})
    heading = specimen.get('port', {}).get('gallerySection')
    issues = set()
    for step in steps:
        for field in ('theme', 'viewport', 'motion', 'fps'):
            if field in step and field in config and step[field] != config[field]:
                issues.add('conflicting-' + field)
        if heading and 'section' in step and step['section'] != heading:
            issues.add('conflicting-section')
    return issues


SURFACES = ('upstream', 'native', 'wasm', 'tests')


def check_evidence(specimen, root, hashes, recordings, require_all):
    """Every listed evidence file must be a current, hashed repository file.

    `require_all` additionally demands at least one item on every surface, which
    is what `verified` means. `hashes`/`recordings` memoize reads across calls.
    """
    sid = specimen['id']
    for surface in SURFACES:
        evidence = specimen.get('evidence', {}).get(surface, [])
        if require_all and not evidence:
            raise ValueError(f'{sid}: missing {surface} evidence')
        for item in evidence:
            if not isinstance(item, dict) or not item.get('path') or not item.get('sha256'):
                raise ValueError(f'{sid}: unhashed {surface} evidence')
            command = item.get('command')
            if command is not None and (surface != 'tests' or not isinstance(command, list) or not command
                                        or not all(isinstance(part, str) and part for part in command)):
                raise ValueError(f'{sid}: malformed {surface} evidence command: {item["path"]}')
            path = (root / item['path']).resolve()
            if not path.is_relative_to(root.resolve()) or not path.is_file():
                raise ValueError(f'{sid}: evidence must be a repository file')
            if path not in hashes or ('run' in item and path not in recordings):
                data = path.read_bytes()
                hashes[path] = digest(data)
                if 'run' in item:
                    recordings[path] = json.loads(data, object_pairs_hook=unique)
            if hashes[path] != item['sha256']:
                raise ValueError(f'{sid}: stale {surface} evidence: {item["path"]}')
            if item.get('tests'):
                crate = Path(TESTS_DIR).parent
                issues = test_problems(TestEvidence(Path(item['path']).relative_to(crate).as_posix(), item['tests']),
                                       root=str(root / crate))
                if issues:
                    raise ValueError(f'{sid}: {"; ".join(issues)}')
            if 'run' in item:
                run = evidence_run(recordings[path], item['run'])
                issues = run_conflicts(specimen, run)
                if issues:
                    raise ValueError(f'{sid}: {surface} run {item["run"]!r}: {sorted(issues)}')


def validate_specimens(inventory, root):
    if inventory.get('verification_sha256') != verification_fingerprint(inventory):
        raise ValueError('inventory verification fingerprint does not match its inputs')
    validate_runs(inventory, root)
    hashes, recordings = {}, {}
    seen = set()
    for specimen in inventory.get('specimens', []):
        sid = specimen['id']
        if not sid or sid in seen:
            raise ValueError(f'duplicate/empty specimen id: {sid}')
        seen.add(sid)
        if specimen['status'] not in STATUSES:
            raise ValueError(f'{sid}: unknown verification status')
        if any(not isinstance(item, dict) for items in specimen.get('evidence', {}).values() for item in items):
            raise ValueError(f'{sid}: unhashed evidence reference; run --refresh to hash it')
        if specimen['status'] != 'verified':
            continue
        recorded = (specimen.get('inputs') or {}).get('sha256')
        if recorded is None or specimen.get('verified_snapshot') != recorded:
            raise ValueError(f'{sid}: verified evidence has no matching source snapshot')
        if 'scoped_inputs' in inventory and recorded != specimen_fingerprint(inventory, specimen):
            raise ValueError(f'{sid}: verified evidence predates its current scoped inputs')
        check_evidence(specimen, root, hashes, recordings, require_all=True)


RECORDABLE = (*REVIEWED_STATUSES, 'implemented-unverified')


def record_review(inventory, root, sid, status, note=None):
    """Record a review of one specimen against its current scoped inputs.

    `inventory` must already be refreshed (no pending invalidations). Returns the
    new inventory, or the same object when the identical review is on record.
    A reviewed status pins `inputs` to the current fingerprint; `verified` also
    sets `verified_snapshot` and needs hashed evidence on all four surfaces.
    The superseded state is kept in `review_history`.
    """
    if status not in RECORDABLE:
        raise ValueError(f'cannot record status {status!r}; use one of {", ".join(RECORDABLE)}')
    rows = [row for row in inventory['specimens'] if row['id'] == sid]
    if len(rows) != 1:
        raise ValueError(f'unknown specimen id: {sid}')
    current = rows[0]
    reviewed = status in REVIEWED_STATUSES
    fingerprint = specimen_fingerprint(inventory, current)
    note = note or None
    if reviewed:
        same = (current.get('status') == status and (current.get('inputs') or {}).get('sha256') == fingerprint
                and (current.get('review') or {}).get('note') == note)
        if same and (status != 'verified' or current.get('verified_snapshot') == fingerprint):
            return inventory
        check_evidence({**current, 'id': sid}, root, {}, {}, require_all=status == 'verified')
    elif current.get('status') == status:
        return inventory
    output = deepcopy(inventory)
    specimen = next(row for row in output['specimens'] if row['id'] == sid)
    previous = {k: v for k, v in current.items() if k not in ('review_history', 'invalidation')}
    specimen.setdefault('review_history', []).append(deepcopy(previous))
    for key in ('invalidation', 'inputs', 'verified_snapshot', 'review'):
        specimen.pop(key, None)
    specimen['status'] = status
    if reviewed:
        specimen['inputs'] = {'sha256': fingerprint, 'scope': specimen_component(specimen) or 'unscoped'}
        specimen['review'] = {'recorded_on': date.today().isoformat(), **({'note': note} if note else {})}
        if status == 'verified':
            specimen['verified_snapshot'] = fingerprint
    compact_history(specimen)
    output['recorded_on'] = date.today().isoformat()
    validate_specimens(output, root)
    return output


NO_TESTS_RAN = 'no tests ran'


def tests_executed(command, output):
    """How many tests a passing run really executed, or None for an unrecognised runner.

    A filter that matches nothing (`cargo test -- module::`, an empty unittest
    discovery, `node --test` on no file) exits 0, so the exit code alone cannot
    attest anything. Skipped tests do not count as executed.
    """
    text = output.decode('utf-8', errors='replace')
    if command[:2] == ['cargo', 'test']:
        return sum(int(n) for n in re.findall(r'test result: \w+\. (\d+) passed', text))
    if 'unittest' in command:
        ran = re.search(r'(?m)^Ran (\d+) tests? in', text)
        skipped = re.search(r'(?m)^(?:OK|FAILED) \(.*?skipped=(\d+)', text)
        return int(ran.group(1)) - int(skipped.group(1) if skipped else 0) if ran else 0
    if command[:2] == ['node', '--test']:
        passed = re.search(r'(?m)^(?:ℹ|#) pass (\d+)', text)
        return int(passed.group(1)) if passed else 0
    return None


def run_evidence_command(command, root):
    """Run one evidence command from the repository root: (exit_code, output_sha256).

    A zero exit that executed no tests is reported as `NO_TESTS_RAN`, never 0.
    """
    try:
        done = subprocess.run(command, cwd=root, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, timeout=3600, check=False)
    except (OSError, subprocess.SubprocessError) as error:
        return None, digest(str(error).encode())
    code = done.returncode
    if code == 0 and tests_executed(command, done.stdout) == 0:
        code = NO_TESTS_RAN
    return code, digest(done.stdout)


def refresh_evidence(inventory, root, sid=None, run=run_evidence_command):
    """Re-hash stale `tests` tool references whose recorded command passes again.

    `sid` limits the pass to one specimen; None covers every specimen. Only a
    `tests` item whose command matches `evidence_command` is run, once per
    distinct command, and only exit code 0 re-hashes the file. Upstream, native
    and wasm items are captured data and are never re-hashed. A verified
    specimen whose evidence is refreshed is demoted to `implemented-unverified`
    (its verified state kept in `review_history`): a refreshed hash is not a
    review, so `--record-review` must restate it. Returns (inventory, report),
    where `report` lists `refreshed`, `failed`, `no_command` and `captured`
    items as dicts; the input is returned unchanged when nothing was refreshed.
    """
    rows = [row for row in inventory['specimens'] if sid is None or row['id'] == sid]
    if sid is not None and len(rows) != 1:
        raise ValueError(f'unknown specimen id: {sid}')
    output = deepcopy(inventory)
    report = {'refreshed': [], 'failed': [], 'no_command': [], 'captured': []}
    results, hashes = {}, {}
    for specimen in (row for row in output['specimens'] if sid is None or row['id'] == sid):
        refreshed, items = [], []
        for surface in SURFACES:
            for item in specimen.get('evidence', {}).get(surface, []):
                if not isinstance(item, dict) or not item.get('path') or not item.get('sha256'):
                    continue
                path = (root / item['path']).resolve()
                if not path.is_relative_to(root.resolve()) or not path.is_file():
                    continue
                if path not in hashes:
                    hashes[path] = digest(path.read_bytes())
                if hashes[path] == item['sha256']:
                    continue
                entry = {'id': specimen['id'], 'surface': surface, 'path': item['path']}
                command = evidence_command(item['path'], root) if surface == 'tests' else None
                if surface != 'tests':
                    report['captured'].append(entry)
                elif command is None or item.get('command') not in (None, command):
                    report['no_command'].append(entry)
                else:
                    key = tuple(command)
                    if key not in results:
                        results[key] = run(command, root)
                    code, output_sha = results[key]
                    if code != 0:
                        report['failed'].append({**entry, 'command': command, 'exit_code': code})
                        continue
                    refreshed.append({'path': item['path'], 'command': command, 'exit_code': code,
                                      'output_sha256': output_sha, 'previous_sha256': item['sha256'],
                                      'sha256': hashes[path]})
                    items.append((item, hashes[path], command))
                    report['refreshed'].append(entry)
        if refreshed:
            if specimen['status'] == 'verified':  # snapshot the verified state before its hashes change
                invalidate(specimen, specimen.get('inputs'), [row['path'] for row in refreshed], 'evidence refreshed')
            for item, sha256, command in items:
                item['sha256'], item['command'] = sha256, command
            specimen.setdefault('review_history', []).append(
                {'event': 'evidence-refresh', 'refreshed_on': date.today().isoformat(), 'items': refreshed})
    if not report['refreshed']:
        return inventory, report
    output['recorded_on'] = date.today().isoformat()
    return output, report


def print_evidence_report(report):
    labels = {'refreshed': 'refreshed (command passed, file re-hashed)',
              'failed': 'still stale (command failed)',
              'no_command': 'still stale (no reproducible command; re-capture or re-review)',
              'captured': 'still stale (captured data; re-capture it)'}
    for key, label in labels.items():
        rows = report[key]
        print(f'{label}: {len(rows)} items in {len({row["id"] for row in rows})} specimens')
        for path in sorted({row['path'] for row in rows}):
            print(f'  {path}: {sum(row["path"] == path for row in rows)}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--check', action='store_true')
    mode.add_argument('--refresh', action='store_true')
    parser.add_argument('--fingerprint', metavar='SPECIMEN_ID',
                        help='print the scoped inputs fingerprint a reviewer records as verified_snapshot')
    mode.add_argument('--record-review', metavar='SPECIMEN_ID',
                      help='record a review of one specimen against its current inputs and evidence')
    mode.add_argument('--refresh-evidence', metavar='SPECIMEN_ID', nargs='?', const='',
                      help='re-run the recorded command of stale tests tool references and re-hash on success '
                           '(give a specimen id, or --all-stale)')
    parser.add_argument('--all-stale', action='store_true', help='with --refresh-evidence, cover every specimen')
    parser.add_argument('--status', choices=RECORDABLE, help='status to record with --record-review')
    parser.add_argument('--note', help='reviewer note stored with --record-review')
    parser.add_argument('--upstream', type=Path)
    parser.add_argument('--baseline', type=Path)
    args = parser.parse_args()
    try:
        old = read_json(ROOT / INVENTORY)
        if old['upstream']['target_tag'] != PINNED_RELEASE:
            raise ValueError('inventory target differs from the pinned release')
        if bool(args.upstream) != bool(args.baseline):
            raise ValueError('--upstream and --baseline must be supplied together')
        current = refresh_gallery(old, ROOT)
        if args.upstream:
            current = refresh_upstream(current, args.upstream, args.baseline)
        if args.fingerprint:
            rows = [row for row in current['specimens'] if row['id'] == args.fingerprint]
            if len(rows) != 1:
                raise ValueError(f'unknown specimen id: {args.fingerprint}')
            print(specimen_fingerprint(current, rows[0]))
            return 0
        if args.record_review:
            if not args.status:
                raise ValueError('--record-review requires --status')
            if current != old:
                print('STALE: run --refresh before recording a review', file=sys.stderr)
                return 1
            updated = record_review(current, ROOT, args.record_review, args.status, args.note)
            if updated is not current:
                write_json_atomic(ROOT / INVENTORY, updated)
            print(f'{args.record_review}: {args.status}' + ('' if updated is not current else ' (already recorded)'))
            return 0
        if args.refresh_evidence is not None:
            if bool(args.refresh_evidence) == args.all_stale:
                raise ValueError('--refresh-evidence needs exactly one of SPECIMEN_ID or --all-stale')
            if current != old:
                print('STALE: run --refresh before refreshing evidence', file=sys.stderr)
                return 1
            updated, report = refresh_evidence(current, ROOT, args.refresh_evidence or None)
            if updated is not current:
                write_json_atomic(ROOT / INVENTORY, updated)
            print_evidence_report(report)
            return 1 if report['failed'] else 0
        validate_specimens(current, ROOT)
        if args.check and current != old:
            print('STALE: refresh the interaction inventory; existing verification is not current')
            return 1
        if args.refresh:
            write_json_atomic(ROOT / INVENTORY, current)
        print('Inventory inputs are current; specimen evidence remains a separate review.')
        print(f'Gallery sections: {sum(map(len, current["gallery_sections"].values()))}')
        print(f'Specimens: {len(current["specimens"])}; verified: {sum(s["status"] == "verified" for s in current["specimens"])}')
        return 0
    except (ValueError, KeyError, OSError) as error:
        print(f'INVENTORY ERROR: {error}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
