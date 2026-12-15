"""Keep agent guidance short and its pointers alive.

Advisory prose is the weakest constraint and rots. Two mechanical checks keep
it from bloating and from pointing at things that no longer exist:

  * a line budget per always-loaded file (root AGENTS.md and the scoped
    AGENTS.md files). Raising a budget is a deliberate edit to BUDGETS here;
    prefer moving prose into a task guide under docs/agents/ or deleting a
    rule the compiler, clippy or an audit already enforces.
  * every relative markdown link (file and #anchor) and every backticked
    repository path (`.shots/x.py`, `crates/...`, `docs/...`) in the agent
    docs must exist.

    python3 .shots/agent_docs_audit.py              # the report
    python3 .shots/agent_docs_audit.py --self-test  # prove the guard fires
"""
from __future__ import annotations

from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent.parent

# Always-loaded or scoped files: maximum line count.
BUDGETS = {
    'AGENTS.md': 105,
    '.shots/AGENTS.md': 35,
    'crates/herogpui-components/AGENTS.md': 35,
    'gallery/AGENTS.md': 40,
    'web/AGENTS.md': 75,
}

# Files whose links and backticked paths are checked.
CHECKED = ('AGENTS.md', 'docs/agents/*.md', '.shots/AGENTS.md',
           'crates/*/AGENTS.md', 'gallery/AGENTS.md', 'web/AGENTS.md')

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
        _files, empty = checked_files(root, ('web/AGENTS.md',))
        if empty != ['web/AGENTS.md']:
            failures.append('a glob matching nothing was not reported')

    for failure in failures:
        print('! self-test: ' + failure)
    if failures:
        print('self-test FAIL')
        return 1
    print('self-test PASS: over-budget files, dead links, dead anchors and '
          'missing paths are reported; valid, fenced and placeholder '
          'references are not')
    return 0


def main():
    if self_test() != 0:
        return 1
    files, empty = checked_files()
    for pattern in empty:
        print('AUDIT READER ERROR: no file matches %s' % pattern)
    problems = check_budgets()
    for path in files:
        problems.extend(check_file(path))
    print('files checked        : %d' % len(files))
    print('budgeted files       : %d' % len(BUDGETS))
    print('PROBLEMS             : %d' % len(problems))
    for rel, number, text in problems:
        print('- %s:%d: %s' % (rel, number, text))
    return 1 if problems or empty else 0


if __name__ == '__main__':
    if '--self-test' in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(main())
