"""Keep agent guidance short and its pointers alive.

Advisory prose is the weakest constraint and rots. Mechanical checks keep
it from bloating and from pointing at things that no longer exist:

  * version claims in the root guide, skill and API reference match the pins.
  * a line budget per always-loaded file (root AGENTS.md and the scoped
    AGENTS.md files). Raising a budget is a deliberate edit to BUDGETS here;
    prefer moving prose into a task guide under docs/agents/ or deleting a
    rule the compiler, clippy or an audit already enforces.
  * docs/agents/misses.json: every ledger entry has non-empty fields, a unique
    id, a known guard kind, and a guard file that exists and contains the
    named rule, test or self-test string.
  * every relative markdown link (file and #anchor) and every backticked
    repository path (`.shots/x.py`, `crates/...`, `docs/...`) in the agent
    docs must exist.

    python3 .shots/agent_docs_audit.py              # the report
    python3 .shots/agent_docs_audit.py --self-test  # prove the guard fires
"""
from __future__ import annotations

import json
from pathlib import Path
import re
import sys
import tomllib

from bundle import PINNED_RELEASE

ROOT = Path(__file__).resolve().parent.parent

# Always-loaded or scoped files: maximum line count.
BUDGETS = {
    'AGENTS.md': 105,
    '.shots/AGENTS.md': 35,
    'crates/herogpui-components/AGENTS.md': 35,
    'gallery/AGENTS.md': 40,
    'web/AGENTS.md': 75,
    # Task guides: current length rounded up modestly. Ratchet down, never up
    # without moving prose out or deleting a rule a tool already enforces.
    'docs/agents/components.md': 270,
    'docs/agents/gallery.md': 395,
    'docs/agents/parity.md': 345,
    'docs/agents/performance.md': 55,
    'docs/agents/wasm.md': 65,
    'docs/agents/workflow.md': 155,
    'docs/agents/worktrees.md': 45,
}

# Miss ledger: every agent or contributor miss and the mechanical guard that
# now prevents its recurrence.
LEDGER = 'docs/agents/misses.json'
LEDGER_FIELDS = ('id', 'date', 'what', 'root_cause', 'guard_kind',
                 'guard_path', 'guard_marker')
# Optional: a string that must NOT appear in guard_path (required for
# guard_kind 'removed', so the removed thing cannot quietly return).
LEDGER_OPTIONAL = ('guard_absent',)
GUARD_KINDS = ('clippy', 'audit', 'test', 'gitattributes', 'ci', 'removed')

# Files whose links and backticked paths are checked.
CHECKED = ('AGENTS.md', 'docs/agents/*.md', '.shots/AGENTS.md',
           'crates/*/AGENTS.md', 'gallery/AGENTS.md', 'web/AGENTS.md', 'skills/*/SKILL.md', 'llms.txt')

ROOTS = ('.shots/', '.github/', 'crates/', 'docs/', 'gallery/', 'web/', 'skills/')
# Generated or ignored output a fresh clone does not contain.
IGNORED_PREFIXES = ('web/node_modules', 'web/public/gallery', 'web/.next',
                    '.shots/out', 'target/')

LINK = re.compile(r'(?<!!)\[[^\]]*\]\(([^)\s]+)\)')
TICK = re.compile(r'`([^`\n]+)`')
FENCE = re.compile(r'^\s*(```|~~~)')


def slug(heading):
    text = re.sub(r'[`*_]', '', heading.strip().lower())
    text = re.sub(r'[^\w\- ]', '', text)
    return text.replace(' ', '-')


def anchors(path):
    found = set()
    in_fence = False
    for line in path.read_text(encoding='utf-8', errors='replace').splitlines():
        if FENCE.match(line):
            in_fence = not in_fence
        elif not in_fence and line.startswith('#'):
            found.add(slug(line.lstrip('#')))
    return found


def prose(path):
    """(line number, line) outside fenced code blocks."""
    in_fence = False
    for number, line in enumerate(path.read_text(encoding='utf-8', errors='replace').splitlines(), 1):
        if FENCE.match(line):
            in_fence = not in_fence
        elif not in_fence:
            yield number, line


def repo_path(token):
    """The repository path a backticked token names, or None."""
    if not token.startswith(ROOTS) or re.search(r'[\s<>*{}$|=()]', token):
        return None
    token = re.sub(r':\d+(?::\d+)?$', '', token).rstrip('.,;:')
    if '::' in token or token.startswith(IGNORED_PREFIXES):
        return None
    return token


def check_file(path, root=ROOT):
    problems = []
    rel = path.relative_to(root).as_posix()
    for number, line in prose(path):
        for target in LINK.findall(line):
            if re.match(r'[a-z][a-z0-9+.-]*:', target, re.I):
                continue
            file_part, _, anchor = target.partition('#')
            dest = path if not file_part else (path.parent / file_part)
            if file_part and not dest.exists():
                problems.append((rel, number, 'dead link: %s' % target))
            elif anchor and dest.suffix == '.md' and dest.exists() \
                    and anchor.lower() not in anchors(dest):
                problems.append((rel, number, 'dead anchor: %s' % target))
        for token in TICK.findall(line):
            found = repo_path(token)
            if found and not (root / found).exists():
                problems.append((rel, number, 'missing path: %s' % found))
    return problems


def check_versions(root=ROOT):
    workspace = tomllib.loads((root / 'Cargo.toml').read_text(encoding='utf-8'))['workspace']
    channel = tomllib.loads((root / 'rust-toolchain.toml').read_text(encoding='utf-8'))['toolchain']['channel']
    version = workspace['package']['version']
    pins = {
        r'Rust (\d+\.\d+(?:\.\d+)?)': channel,
        r'HeroUI (v\d+\.\d+\.\d+)': PINNED_RELEASE,
        r'`(?:gpui = ")?(=\d+\.\d+\.\d+)"?`': workspace['dependencies']['gpui']['version'],
    }
    problems = []
    for rel in ('AGENTS.md', 'llms.txt', 'skills/herogpui/SKILL.md'):
        text = (root / rel).read_text(encoding='utf-8')
        checks = pins.copy()
        if rel == 'llms.txt':
            checks[r'HeroGPUI (\d+\.\d+\.\d+)'] = version
        if rel == 'skills/herogpui/SKILL.md':
            checks[r'^herogpui\s*=\s*"([^"]+)"$'] = version.rsplit('.', 1)[0]
        for pattern, expected in checks.items():
            found = {m.group(1) for m in re.finditer(pattern, text, re.M)}
            if found != {expected}:
                problems.append((rel, 0, f'expected version {expected}, found {sorted(found)}'))
    return problems


def check_budgets(root=ROOT, budgets=BUDGETS):
    problems = []
    for rel, limit in budgets.items():
        path = root / rel
        if not path.is_file():
            problems.append((rel, 0, 'budgeted file is missing'))
            continue
        count = len(path.read_text(encoding='utf-8', errors='replace').splitlines())
        if count > limit:
            problems.append((rel, count, 'over its %d-line budget (%d lines); '
                             'move prose to docs/agents/ or delete rules a tool enforces'
                             % (limit, count)))
    return problems


def check_ledger(root=ROOT, ledger=LEDGER):
    """Problems in the miss ledger, as (path, entry number, text)."""
    path = root / ledger
    if not path.is_file():
        return [(ledger, 0, 'miss ledger is missing')]
    try:
        entries = json.loads(path.read_text(encoding='utf-8'))
    except ValueError as error:
        return [(ledger, 0, 'not valid JSON: %s' % error)]
    if not isinstance(entries, list) or not entries:
        return [(ledger, 0, 'must be a non-empty JSON array')]
    problems, seen = [], set()
    for number, entry in enumerate(entries, 1):
        if not isinstance(entry, dict):
            problems.append((ledger, number, 'entry is not an object'))
            continue
        for field in LEDGER_FIELDS:
            value = entry.get(field)
            if not isinstance(value, str) or not value.strip():
                problems.append((ledger, number, 'empty or missing field: %s' % field))
        for field in sorted(set(entry) - set(LEDGER_FIELDS) - set(LEDGER_OPTIONAL)):
            problems.append((ledger, number, 'unknown field: %s' % field))
        name = entry.get('id')
        if isinstance(name, str) and name.strip():
            if name in seen:
                problems.append((ledger, number, 'duplicate id: %s' % name))
            seen.add(name)
        if entry.get('guard_kind') not in GUARD_KINDS:
            problems.append((ledger, number, 'guard_kind must be one of %s'
                             % ', '.join(GUARD_KINDS)))
        absent = entry.get('guard_absent')
        if 'guard_absent' in entry and (not isinstance(absent, str) or not absent.strip()):
            problems.append((ledger, number, 'empty guard_absent'))
        elif entry.get('guard_kind') == 'removed' and absent is None:
            problems.append((ledger, number, "guard_kind 'removed' requires guard_absent"))
        target, marker = entry.get('guard_path'), entry.get('guard_marker')
        if isinstance(target, str) and target.strip() \
                and isinstance(marker, str) and marker.strip():
            guard = root / target
            if not guard.is_file():
                problems.append((ledger, number, 'guard file missing: %s' % target))
            else:
                text = guard.read_text(encoding='utf-8', errors='replace')
                if marker not in text:
                    problems.append((ledger, number, 'guard marker %r not found in %s'
                                     % (marker, target)))
                if isinstance(absent, str) and absent.strip() and absent in text:
                    problems.append((ledger, number, 'forbidden %r is back in %s'
                                     % (absent, target)))
    return problems


def checked_files(root=ROOT, globs=CHECKED):
    files, empty = set(), []
    for pattern in globs:
        matched = [p for p in root.glob(pattern) if p.is_file()]
        if not matched:
            empty.append(pattern)
        files.update(matched)
    return sorted(files), empty


def self_test():
    import tempfile

    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / 'docs' / 'agents').mkdir(parents=True)
        (root / '.shots').mkdir()
        (root / '.shots' / 'real.py').write_text('', encoding='utf-8')
        (root / 'docs' / 'agents' / 'a.md').write_text('# Title\n\n## Good Part\n', encoding='utf-8')
        bad = root / 'AGENTS.md'
        bad.write_text(
            '\n'.join(['filler'] * 12) + '\n'
            '[gone](docs/agents/missing.md)\n'
            '[anchor](docs/agents/a.md#no-such-part)\n'
            'see `.shots/ghost.py` and `crates/nowhere/src/lib.rs:12`\n',
            encoding='utf-8')
        good = root / 'docs' / 'agents' / 'b.md'
        good.write_text(
            '[ok](a.md#good-part) [web](https://example.com/x) `.shots/real.py:3`\n'
            '`web/node_modules/x` `crates/<name>/src` `docs/*.md` `docs::path`\n'
            '```\n[fenced](nope.md) `.shots/fenced.py`\n```\n',
            encoding='utf-8')

        got = check_file(bad, root)
        kinds = sorted(p[2].split(':')[0] for p in got)
        if kinds != ['dead anchor', 'dead link', 'missing path', 'missing path']:
            failures.append('known-dead references not all reported: %r' % got)
        if check_file(good, root):
            failures.append('valid references flagged: %r' % check_file(good, root))
        if not check_budgets(root, {'AGENTS.md': 10}):
            failures.append('an over-budget file was not reported')
        if check_budgets(root, {'AGENTS.md': 20}):
            failures.append('an in-budget file was flagged')
        if not check_budgets(root, {'nope/AGENTS.md': 10}):
            failures.append('a missing budgeted file was not reported')
        def ledger_problems(entries):
            (root / 'm.json').write_text(json.dumps(entries), encoding='utf-8')
            return check_ledger(root, 'm.json')

        good_entry = {'id': 'a', 'date': '2026-01-01', 'what': 'w', 'root_cause': 'r',
                      'guard_kind': 'audit', 'guard_path': '.shots/real.py',
                      'guard_marker': 'rule'}
        (root / '.shots' / 'real.py').write_text('a rule\n', encoding='utf-8')
        if ledger_problems([good_entry]):
            failures.append('a valid ledger was flagged: %r' % ledger_problems([good_entry]))
        for why, entries in (
                ('a duplicate id', [good_entry, dict(good_entry)]),
                ('an empty field', [dict(good_entry, what=' ')]),
                ('a missing field', [{k: v for k, v in good_entry.items() if k != 'date'}]),
                ('an unknown guard kind', [dict(good_entry, guard_kind='hope')]),
                ('a missing guard file', [dict(good_entry, guard_path='.shots/gone.py')]),
                ('an absent guard marker', [dict(good_entry, guard_marker='nowhere')]),
                ('an unknown field', [dict(good_entry, extra='x')]),
                ('removed without guard_absent', [dict(good_entry, guard_kind='removed')]),
                ('guard_absent present in the file', [dict(good_entry, guard_absent='rule')]),
                ('an empty guard_absent', [dict(good_entry, guard_absent=' ')]),
                ('an empty ledger', [])):
            if not ledger_problems(entries):
                failures.append('ledger with %s was not reported' % why)
        ok_removed = dict(good_entry, guard_kind='removed', guard_absent='gone')
        if ledger_problems([ok_removed]):
            failures.append('a valid removed entry was flagged')
        if not check_ledger(root, 'absent.json'):
            failures.append('a missing ledger was not reported')
        (root / 'm.json').write_text('{', encoding='utf-8')
        if not check_ledger(root, 'm.json'):
            failures.append('an unparsable ledger was not reported')
        _files, empty = checked_files(root, ('web/AGENTS.md',))
        if empty != ['web/AGENTS.md']:
            failures.append('a glob matching nothing was not reported')

        (root / 'Cargo.toml').write_text(
            '[workspace.package]\nversion = "1.2.3"\n[workspace.dependencies]\ngpui = { version = "=0.3.0" }\n',
            encoding='utf-8')
        (root / 'rust-toolchain.toml').write_text('[toolchain]\nchannel = "1.101.0"\n', encoding='utf-8')
        skill = root / 'skills/herogpui/SKILL.md'
        skill.parent.mkdir(parents=True)
        reference = root / 'llms.txt'
        current = f'HeroUI {PINNED_RELEASE} Rust 1.101.0 `=0.3.0`\n'
        bad.write_text(current, encoding='utf-8')
        reference.write_text(current + 'HeroGPUI 1.2.3', encoding='utf-8')
        skill.write_text(current + 'herogpui = "1.2"\n', encoding='utf-8')
        if check_versions(root):
            failures.append('matching versions flagged')
        bad.write_text(current + 'Rust 1.100.0', encoding='utf-8')
        reference.write_text(current.replace('`=0.3.0`', '`gpui = "=0.2.2"`') + 'HeroGPUI 1.2.2', encoding='utf-8')
        skill.write_text(current.replace(PINNED_RELEASE, 'v0.0.0'), encoding='utf-8')
        if len(check_versions(root)) != 5:
            failures.append('missing, conflicting or outdated versions escaped the check')

    for failure in failures:
        print('! self-test: ' + failure)
    if failures:
        print('self-test FAIL')
        return 1
    print('self-test PASS: over-budget files, dead links, dead anchors and '
          'missing paths and bad miss-ledger guards (including returned removals) are reported; valid, fenced and placeholder '
          'references are not')
    return 0


def main():
    if self_test() != 0:
        return 1
    files, empty = checked_files()
    for pattern in empty:
        print('AUDIT READER ERROR: no file matches %s' % pattern)
    problems = check_budgets() + check_ledger() + check_versions()
    for path in files:
        problems.extend(check_file(path))
    print('files checked        : %d' % len(files))
    print('budgeted files       : %d' % len(BUDGETS))
    print('ledger entries       : %d' % len(json.loads(
        (ROOT / LEDGER).read_text(encoding='utf-8'))) if (ROOT / LEDGER).is_file() else 0)
    print('PROBLEMS             : %d' % len(problems))
    for rel, number, text in problems:
        print('- %s:%d: %s' % (rel, number, text))
    return 1 if problems or empty else 0


if __name__ == '__main__':
    if '--self-test' in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(main())
