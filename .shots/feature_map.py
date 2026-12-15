#!/usr/bin/env python3
"""Generate docs/agents/feature-map.json: component -> everything needed to verify it.

For each component in web/src/data/catalog.json the map records the gallery
page, its section titles, the gallery and reference-metadata source files, the
crate source, the integration-test modules and the suite binary that runs
them, the audits that name the component, and a ready `drive.ps1` command.

Every field is derived from a source of truth; nothing is listed by hand:

  catalog.json                       components, titles, import lines
  wasm-sections.json                 section titles per component
  reference.json                     the reference-metadata `page:` key
  gallery/src/pages/components/*.rs  the `component_doc_page!` registration
  gallery/src/pages/reference_metadata/*.rs
  crates/herogpui-components/src     component source
  crates/herogpui-components/tests/suite_*.rs   module lists -> suite binary
  .shots/*audit*.py                  audits naming the module or type

Unreadable or inconsistent input is an error, never an empty result.

  python .shots/feature_map.py            rewrite docs/agents/feature-map.json
  python .shots/feature_map.py --check    exit 1 when the checked-in file is stale
  python .shots/feature_map.py --self-test
"""

import json
import os
import re
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUTPUT = os.path.join('docs', 'agents', 'feature-map.json')
SCHEMA = 1

CATALOG = os.path.join('web', 'src', 'data', 'catalog.json')
SECTIONS = os.path.join('web', 'src', 'data', 'wasm-sections.json')
REFERENCE = os.path.join('web', 'src', 'data', 'reference.json')
GALLERY_PAGES = os.path.join('gallery', 'src', 'pages', 'components')
REFERENCE_META = os.path.join('gallery', 'src', 'pages', 'reference_metadata')
COMPONENT_SRC = os.path.join('crates', 'herogpui-components', 'src')
TESTS = os.path.join('crates', 'herogpui-components', 'tests')
SHOTS = '.shots'
# Audits and gates that name components; the generator itself and its tests
# are excluded so the map does not cite itself.
AUDIT_NAME = re.compile(r'^(?!feature_map|test_).*(audit|parity_report)\.py$')

SUITE_MOD = re.compile(
    r'#\[path\s*=\s*"([^"]+)"\]\s*mod\s+([A-Za-z0-9_]+)\s*;')
IMPORT_MODULE = re.compile(r'components::([a-z0-9_]+)')


class MapError(Exception):
    pass


def read(root, rel):
    path = os.path.join(root, rel)
    try:
        with open(path, encoding='utf-8') as handle:
            return handle.read()
    except OSError as error:
        raise MapError(f'cannot read {rel}: {error}') from error


def read_json(root, rel):
    try:
        return json.loads(read(root, rel))
    except ValueError as error:
        raise MapError(f'{rel} is not valid JSON: {error}') from error


def listing(root, rel, suffix):
    path = os.path.join(root, rel)
    try:
        names = sorted(os.listdir(path))
    except OSError as error:
        raise MapError(f'cannot list {rel}: {error}') from error
    return [n for n in names if n.endswith(suffix)]


def posix(*parts):
    return '/'.join(parts)


def suites(root):
    """suite binary -> ordered module names, parsed from tests/suite_*.rs."""
    result = {}
    for name in listing(root, TESTS, '.rs'):
        if not name.startswith('suite_'):
            continue
        text = read(root, os.path.join(TESTS, name))
        modules = []
        for rel, module in SUITE_MOD.findall(text):
            if module in ('harness', 'source_scan'):
                continue
            if not os.path.isfile(os.path.join(root, TESTS, rel)):
                raise MapError(f'{name} lists {rel}, which does not exist')
            modules.append(module)
        if not modules:
            raise MapError(f'{name} lists no test modules; the parser is stale')
        result[name[:-3]] = modules
    if not result:
        raise MapError(f'no suite_*.rs files under {TESTS}')
    return result


def gallery_pages(root):
    """page title -> gallery source file, from `component_doc_page!("Title"`."""
    pages = {}
    for name in listing(root, GALLERY_PAGES, '.rs'):
        rel = posix(*GALLERY_PAGES.split(os.sep), name)
        text = read(root, rel)
        for title in re.findall(r'component_doc_page!\(\s*"([^"]+)"', text):
            if title in pages:
                raise MapError(f'gallery page {title!r} is registered twice')
            pages[title] = rel
    return pages


def reference_pages(root):
    """reference `page:` key -> reference-metadata source file."""
    pages = {}
    for name in listing(root, REFERENCE_META, '.rs'):
        rel = posix(*REFERENCE_META.split(os.sep), name)
        for key in re.findall(r'^\s*page:\s*"([^"]+)"', read(root, rel), re.M):
            pages[key] = rel
    return pages


def crate_sources(root, slug, import_line):
    stems = [slug.replace('-', '_')]
    stems += IMPORT_MODULE.findall(import_line or '')
    found = []
    for stem in stems:
        for candidate in (stem + '.rs', stem):
            if os.path.exists(os.path.join(root, COMPONENT_SRC, candidate)):
                rel = posix(*COMPONENT_SRC.split(os.sep), candidate)
                if rel not in found:
                    found.append(rel)
                break
    if not found:
        raise MapError(
            f'{slug}: no crate source for {stems} under {COMPONENT_SRC}')
    return found


def type_name(title):
    return title.replace(' ', '')


def audits_naming(audit_texts, sources, type_):
    needles = [os.path.basename(s) for s in sources if s.endswith('.rs')]
    hits = []
    for name, text in audit_texts.items():
        if any(re.search(r'(?<![\w.])' + re.escape(n) + r'\b', text)
               for n in needles) or re.search(
                   r'[\'"]' + re.escape(type_) + r'[\'"]', text):
            hits.append(posix(SHOTS, name))
    return hits


def build(root):
    catalog = read_json(root, CATALOG)
    sections = read_json(root, SECTIONS)
    reference = read_json(root, REFERENCE)
    components = catalog.get('components')
    if not isinstance(components, dict) or not components:
        raise MapError(f'{CATALOG} has no components')

    suite_modules = suites(root)
    module_suite = {}
    for suite, modules in suite_modules.items():
        for module in modules:
            module_suite[module] = suite
    test_text = {
        module: read(root, os.path.join(TESTS, module + '.rs'))
        for module in module_suite
    }
    pages = gallery_pages(root)
    meta_pages = reference_pages(root)
    audit_texts = {
        name: read(root, os.path.join(SHOTS, name))
        for name in listing(root, SHOTS, '.py') if AUDIT_NAME.match(name)
    }

    mapped = {}
    for slug in sorted(components):
        entry = components[slug]
        title = entry['title']
        if slug not in sections or not sections[slug]:
            raise MapError(f'{slug}: no sections in {SECTIONS}')
        if title not in pages:
            raise MapError(
                f'{slug}: no component_doc_page!("{title}") in {GALLERY_PAGES}')
        if slug not in reference:
            raise MapError(f'{slug}: not in {REFERENCE}')
        key = reference[slug].get('page')
        if key not in meta_pages:
            raise MapError(
                f'{slug}: reference key {key!r} has no `page:` in {REFERENCE_META}')
        sources = crate_sources(root, slug, entry.get('importLine'))
        stem = slug.replace('-', '_')
        type_ = type_name(title)
        named = sorted(m for m in module_suite
                       if m == stem or m.startswith(stem + '_')
                       or m.endswith('_' + stem) or ('_' + stem + '_') in m)
        mentioning = sorted(
            m for m in module_suite
            if m not in named
            and re.search(r'\b' + re.escape(type_) + r'\b', test_text[m]))
        tests = [{'module': m, 'suite': module_suite[m],
                  'file': posix(*TESTS.split(os.sep), m + '.rs'),
                  'match': 'name'} for m in named]
        tests += [{'module': m, 'suite': module_suite[m],
                   'file': posix(*TESTS.split(os.sep), m + '.rs'),
                   'match': 'mentions-type'} for m in mentioning]
        first = sections[slug][0]
        mapped[slug] = {
            'title': title,
            'category': entry['category'],
            'gallery': {
                'page': title,
                'sections': sections[slug],
                'source': pages[title],
                'drive': f'.shots/drive.ps1 -Page "{title}" -Section "{first}"',
            },
            'reference_metadata': meta_pages[key],
            'crate_source': sources,
            'tests': tests,
            'audits': audits_naming(audit_texts, sources, type_),
        }
    return {
        'schema': SCHEMA,
        'generator': '.shots/feature_map.py',
        'note': ('Generated; do not edit. Test matches are `name` (module '
                 'named for the component) or `mentions-type` (module '
                 'references the type). Run a module with '
                 '`cargo test -p herogpui-components --test <suite> <module>`.'),
        'suites': suite_modules,
        'components': mapped,
    }


def render(data):
    return json.dumps(data, indent=2, ensure_ascii=False) + '\n'


def check(root, expected):
    path = os.path.join(root, OUTPUT)
    try:
        with open(path, encoding='utf-8', newline='') as handle:
            current = handle.read()
    except OSError as error:
        raise MapError(f'cannot read {OUTPUT}: {error}') from error
    return current.replace('\r\n', '\n') == expected


def write(root, text):
    path = os.path.join(root, OUTPUT)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', encoding='utf-8', newline='\n') as handle:
        handle.write(text)


def self_test():
    """Builds a minimal fake repository, then proves the known negatives."""
    with tempfile.TemporaryDirectory() as root:
        def put(rel, text):
            path = os.path.join(root, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, 'w', encoding='utf-8') as handle:
                handle.write(text)

        put(CATALOG, json.dumps({'components': {'combo-box': {
            'title': 'Combo Box', 'category': 'Pickers',
            'importLine': 'use herogpui::components::combo_box::ComboBox;'}}}))
        put(SECTIONS, json.dumps({'combo-box': ['Usage', 'Placement']}))
        put(REFERENCE, json.dumps({'combo-box': {'page': 'ComboBox'}}))
        put(posix(*GALLERY_PAGES.split(os.sep), 'pickers.rs'),
            'component_doc_page!(\n "Combo Box",\n x)')
        put(posix(*REFERENCE_META.split(os.sep), 'pickers.rs'),
            'static A: Doc = Doc {\n    page: "ComboBox",\n};')
        put(posix(*COMPONENT_SRC.split(os.sep), 'combo_box.rs'), '')
        put(posix(*TESTS.split(os.sep), 'combo_box_open.rs'), '')
        put(posix(*TESTS.split(os.sep), 'other.rs'), 'ComboBox::new()')
        suite = posix(*TESTS.split(os.sep), 'suite_pickers.rs')
        put(suite, '#[path = "combo_box_open.rs"]\nmod combo_box_open;\n'
                   '#[path = "other.rs"]\nmod other;\n')
        put(posix(SHOTS, 'a11y_audit.py'), "('combo_box.rs', 'ComboBox')")

        data = build(root)
        entry = data['components']['combo-box']
        assert entry['gallery']['drive'] == \
            '.shots/drive.ps1 -Page "Combo Box" -Section "Usage"', entry
        assert [t['module'] for t in entry['tests']] == \
            ['combo_box_open', 'other'], entry['tests']
        assert entry['tests'][0]['suite'] == 'suite_pickers'
        assert entry['audits'] == ['.shots/a11y_audit.py'], entry['audits']
        text = render(data)
        write(root, text)
        assert check(root, text), 'a fresh map must pass --check'

        # Known negative 1: a suite module missing from the checked-in map.
        put(posix(*TESTS.split(os.sep), 'combo_box_extra.rs'), '')
        with open(os.path.join(root, suite), 'a', encoding='utf-8') as handle:
            handle.write('#[path = "combo_box_extra.rs"]\n'
                         'mod combo_box_extra;\n')
        assert not check(root, render(build(root))), \
            'a suite module missing from the map must fail --check'

        # Known negative 2: unreadable or inconsistent input is an error.
        def fails(label, mutate):
            mutate()
            try:
                build(root)
            except MapError:
                return
            raise AssertionError(label + ' must raise MapError')

        fails('suite file naming a missing module', lambda: put(
            suite, '#[path = "gone.rs"]\nmod gone;\n'))
        put(suite, '#[path = "other.rs"]\nmod other;\n')
        fails('unregistered gallery page', lambda: put(
            posix(*GALLERY_PAGES.split(os.sep), 'pickers.rs'), ''))
        put(posix(*GALLERY_PAGES.split(os.sep), 'pickers.rs'),
            'component_doc_page!("Combo Box", x)')
        fails('missing catalog', lambda: os.remove(
            os.path.join(root, CATALOG)))
    print('feature_map self-test: ok')


def main(argv):
    if '--self-test' in argv:
        self_test()
        return 0
    try:
        text = render(build(ROOT))
        if '--check' in argv:
            if check(ROOT, text):
                print(f'{OUTPUT} is up to date')
                return 0
            print(f'{OUTPUT} is stale; run `python .shots/feature_map.py` '
                  '(or `bash .shots/regen.sh --only feature-map`) and commit it')
            return 1
        write(ROOT, text)
        print(f'wrote {OUTPUT}')
        return 0
    except MapError as error:
        print(f'feature_map: {error}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
