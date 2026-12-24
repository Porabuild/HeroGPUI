"""Keep the GitHub workflows internally consistent.

CI is edited by hand and nothing else checks that its parts still agree. A job
missing from the aggregate `ci` job's `needs`, a `needs.X.outputs.Y` the job X
never declares, a step that calls a script that was renamed, a
`regen.sh --only NAME` that regen.sh does not define, or a path-filter regex
that does not compile all pass silently. This audit reads every workflow under
.github/workflows/ and every composite action under .github/actions/ and
reports:

  * an aggregate job (`ci`) that does not `needs` every other job, except
    jobs listed with a reason in AGGREGATE_EXEMPT;
  * `needs` naming a job that does not exist;
  * `needs.X.outputs.Y` / `needs.X.result` where X is not in the job's own
    `needs`, or where X declares no output Y;
  * `steps.S.outputs.O` where no step has id S in that job/action, or where
    step S is a `run:` step that never mentions O;
  * `.shots/`, `web/scripts/` and `scripts/` paths in `run:` lines that are
    not tracked files;
  * `regen.sh --only a,b` names regen.sh does not define (its ORDER array);
  * `uses: ./...` local actions or workflows that do not exist;
  * a tracked `.shots/**/test_*.py` that no workflow runs, either by a
    `unittest discover -s DIR` of its directory (default or `test_*.py`
    pattern) or by naming the file in a `run:` line;
  * third-party `uses:` not pinned to a 40-hex commit SHA, or pinned without
    a trailing `# version` comment;
  * a `Swatinem/rust-cache` step that may save from anywhere but `master`;
  * path-filter regexes (`grep -E` and `emit key 'pattern'`) that do not
    compile.

Every third-party `uses:` must be pinned to a full 40-hex commit SHA followed
by a version comment (`uses: owner/repo@<sha> # v1.2.3`): tags are mutable, so
a retagged release would otherwise run unreviewed code with the job's tokens.
Dependabot (.github/dependabot.yml) keeps the pins current.

The parser is line-based and stdlib-only (PyYAML is not installed on the CI
runner); it understands the block layout these files use. Whole-line comments
are ignored.

    python3 .shots/workflow_audit.py              # the report
    python3 .shots/workflow_audit.py --self-test  # prove the guard fires
"""
from __future__ import annotations

from pathlib import Path
import posixpath
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent

# Aggregate job ids. Every other job in the same workflow must be in its needs.
AGGREGATE_IDS = ('ci',)
# workflow file -> {job id: reason} for jobs an aggregate deliberately omits.
AGGREGATE_EXEMPT = {}
# Workflows that must contain an aggregate job (reader-error otherwise).
AGGREGATE_REQUIRED = {'ci.yml': 'ci'}

SCRIPT = re.compile(r'(?<![\w/.$-])((?:\.shots|web/scripts|scripts)/[^\s"\'`;|&()<>$*{}]*)')
FILTER_FILE = re.compile(r'(?:\\\.shots|web/scripts)/[\w-]+(?:\\\.\w+)+')
SHA = re.compile(r'^[0-9a-f]{40}$')
BLOCK_SCALAR = re.compile(r'^[|>][+-]?\d*$')


def indent_of(line):
    return len(line) - len(line.lstrip(' '))


def live_lines(text):
    """(line number, line) for every line that is not a whole-line comment."""
    for number, line in enumerate(text.splitlines(), 1):
        if not line.lstrip().startswith('#'):
            yield number, line


class Unit:
    """One job (or composite action): its needs, outputs, steps and text."""

    def __init__(self, name, lines):
        self.name = name
        self.lines = lines  # [(number, line)] without whole-line comments
        self.needs = []
        self.is_call = False  # `uses:` at job level: a reusable workflow
        self.has_steps = False
        self.step_ids = set()
        self.step_run = {}  # id -> run text
        self.runs = []  # [(number, text)] every run command line
        self.uses = []  # [(number, value)]
        self.use_comments = {}  # number -> trailing `# comment` text
        self.outputs = set()
        self._parse()

    def _parse(self):
        lines = self.lines
        base = min((indent_of(l) for _, l in lines if l.strip()), default=0)
        n = len(lines)
        i = 0
        while i < n:
            number, line = lines[i]
            stripped = line.strip()
            ind = indent_of(line)
            if ind == base and re.match(r'needs:', stripped):
                rest = stripped[len('needs:'):].strip()
                if rest.startswith('['):
                    self.needs = [x.strip(' "\'') for x in rest.strip('[]').split(',') if x.strip()]
                elif rest:
                    self.needs = [rest.strip('"\'')]
                else:
                    j = i + 1
                    while j < n and (lines[j][1].lstrip().startswith('- ') or not lines[j][1].strip()):
                        if lines[j][1].strip():
                            self.needs.append(lines[j][1].strip()[2:].strip(' "\''))
                        j += 1
            elif ind == base and re.match(r'uses:', stripped):
                self.is_call = True
            elif ind == base and stripped == 'outputs:':
                j = i + 1
                while j < n and (not lines[j][1].strip() or indent_of(lines[j][1]) > base):
                    m = re.match(r'^(\s*)([\w-]+):', lines[j][1])
                    if m and indent_of(lines[j][1]) == base + 2:
                        self.outputs.add(m.group(2))
                    j += 1
            elif re.match(r'(- )?steps:', stripped) or stripped == 'steps:':
                self.has_steps = True
            m = re.match(r'^(\s*)(?:- )?(run|uses|id):\s*(.*)$', line)
            if m and ind >= base + 2:
                key, rest = m.group(2), m.group(3).strip()
                key_indent = len(m.group(1)) + (2 if line.lstrip().startswith('- ') else 0)
                if key == 'id':
                    self._current_id = rest.strip('"\'')
                    self.step_ids.add(self._current_id)
                elif key == 'uses':
                    self.uses.append((number, re.sub(r'\s+#.*$', '', rest).strip('"\'')))
                    comment = re.search(r'\s#\s*(\S.*)$', rest)
                    self.use_comments[number] = comment.group(1) if comment else ''
                else:
                    body = []
                    if BLOCK_SCALAR.match(rest):
                        j = i + 1
                        while j < n and (not lines[j][1].strip() or indent_of(lines[j][1]) > key_indent):
                            body.append(lines[j])
                            j += 1
                    else:
                        body.append((number, rest))
                    self.runs.extend(body)
                    text = '\n'.join(l for _, l in body)
                    # The step's id may sit before or after `run:`; resolve below.
                    self.step_run.setdefault('__pending__', []).append((i, text))
            i += 1
        self._assign_runs()

    def _assign_runs(self):
        """Attach each run body to the id of the step it belongs to."""
        starts = []  # (line index, id)
        for idx, (_, line) in enumerate(self.lines):
            m = re.match(r'^(\s*)- ', line)
            if m:
                starts.append((idx, indent_of(line)))
        pending = self.step_run.pop('__pending__', [])
        runs = {}
        for idx, text in pending:
            # Nearest preceding `- ` line at the smallest indent <= run's indent.
            run_indent = indent_of(self.lines[idx][1])
            owner = None
            for s_idx, s_ind in starts:
                if s_idx <= idx and s_ind < run_indent + (0 if self.lines[idx][1].lstrip().startswith('- ') else 1):
                    owner = (s_idx, s_ind)
            if owner is None:
                continue
            end = len(self.lines)
            for s_idx, s_ind in starts:
                if s_idx > owner[0] and s_ind <= owner[1]:
                    end = s_idx
                    break
            sid = None
            for _, line in self.lines[owner[0]:end]:
                m = re.match(r'^\s*(?:- )?id:\s*(\S+)', line)
                if m:
                    sid = m.group(1).strip('"\'')
                    break
            if sid:
                runs[sid] = runs.get(sid, '') + '\n' + text
        self.step_run = runs


def split_jobs(text):
    """{job id: Unit} from a workflow's `jobs:` section."""
    lines = list(live_lines(text))
    start = None
    for idx, (_, line) in enumerate(lines):
        if re.match(r'^jobs:\s*$', line):
            start = idx + 1
            break
    if start is None:
        return None
    jobs, current, name = {}, [], None
    for number, line in lines[start:]:
        if line.strip() and indent_of(line) == 0:
            break
        m = re.match(r'^  ([\w-]+):\s*$', line)
        if m:
            if name:
                jobs[name] = Unit(name, current)
            name, current = m.group(1), []
        elif name:
            current.append((number, line))
    if name:
        jobs[name] = Unit(name, current)
    return jobs


def action_unit(text):
    lines = list(live_lines(text))
    return Unit('action', lines)


def regen_names(root=ROOT):
    path = root / '.shots' / 'regen.sh'
    if not path.is_file():
        return None
    m = re.search(r'^ORDER=\(([^)]*)\)', path.read_text(encoding='utf-8'), re.M)
    return set(m.group(1).split()) if m else None


def tracked_files(root=ROOT):
    out = subprocess.run(['git', 'ls-files', '--cached', '--others', '--exclude-standard'],
                         cwd=root, capture_output=True, text=True, encoding='utf-8')
    if out.returncode != 0:
        return None
    return {line.strip() for line in out.stdout.splitlines() if line.strip()}


DISCOVER = re.compile(r"""unittest\s+discover\b([^\n]*)""")
TEST_FILE = re.compile(r'^\.shots/(?:[\w-]+/)*test_[\w-]+\.py$')


def uncovered_tests(workflow_texts, files):
    """Tracked .shots test_*.py files that no workflow text runs.

    `discover` only counts for the directory given to -s (it does not recurse
    into directories without __init__.py) and for the default or a `test_*.py`
    pattern. Otherwise the file must be named in a live (non-comment) line.
    """
    live = []
    for text in workflow_texts:
        live.extend(line for _, line in live_lines(text))
    joined = '\n'.join(live)
    dirs = set()
    for m in DISCOVER.finditer(joined):
        args = m.group(1)
        s = re.search(r"""-s\s+['"]?([^\s'"]+)""", args)
        pat = re.search(r"""-p\s+['"]?([^\s'"]+)""", args)
        if pat and pat.group(1) != 'test_*.py':
            continue
        dirs.add(posixpath.normpath(s.group(1) if s else '.'))
    missing = []
    for rel in sorted(files):
        if not TEST_FILE.match(rel):
            continue
        parent = rel.rpartition('/')[0]
        if parent in dirs or re.search(r'(?<![\w/.-])' + re.escape(rel) + r'(?![\w.-])', joined):
            continue
        missing.append(rel)
    return missing


def regexes_in(runs):
    """(number, pattern) for `grep -E 'pat'` and `emit key 'pat'` arguments."""
    found = []
    for number, line in runs:
        for m in re.finditer(r"""grep\s+(?:-\w+\s+)*-\w*E\w*\s+(?:-\w+\s+)*(['"])(.+?)\1""", line):
            found.append((number, m.group(2)))
        m = re.match(r"""^\s*emit\s+[\w-]+\s+(['"])(.+)\1\s*$""", line)
        if m:
            found.append((number, m.group(2)))
    return found


MASTER_ONLY = "save-if: ${{ github.ref == 'refs/heads/master' }}"


def saves_off_master(unit):
    """Line numbers of rust-cache steps without the master-only `save-if`.

    A cache saved by a pull request or tag is readable only from there, and
    the copies evict master's caches from the repository's 10 GB.
    """
    found = []
    for idx, (number, line) in enumerate(unit.lines):
        m = re.match(r'^(\s*)(- )?uses:\s*Swatinem/rust-cache@', line)
        if not m:
            continue
        step_indent = len(m.group(1)) - (0 if m.group(2) else 2)
        body = []
        for _, later in unit.lines[idx + 1:]:
            if later.strip() and indent_of(later) <= step_indent:
                break
            body.append(later.strip())
        if MASTER_ONLY not in body:
            found.append(number)
    return found


def check_unit(rel, unit, root, files, regen, workflow_jobs=None, is_action=False):
    problems = []

    def bad(number, text):
        problems.append((rel, number, '%s%s' % ('' if is_action else 'job %s: ' % unit.name, text)))

    for number, line in unit.lines:
        for m in re.finditer(r'steps\.([\w-]+)\.outputs\.([\w-]+)', line):
            sid, out = m.groups()
            if sid not in unit.step_ids:
                bad(number, 'steps.%s.outputs.%s: no step has id %s' % (sid, out, sid))
            elif sid in unit.step_run and not re.search(r'\b%s\b' % re.escape(out), unit.step_run[sid]):
                bad(number, 'step %s never writes output %s' % (sid, out))
        if workflow_jobs is None:
            continue
        for m in re.finditer(r'needs\.([\w-]+)\.(?:outputs\.([\w-]+)|result)', line):
            dep, out = m.groups()
            if dep not in unit.needs:
                bad(number, 'needs.%s referenced but %s is not in its needs' % (dep, dep))
            elif dep in workflow_jobs and out and not workflow_jobs[dep].is_call \
                    and out not in workflow_jobs[dep].outputs:
                bad(number, 'needs.%s.outputs.%s: job %s declares no output %s' % (dep, out, dep, out))
    for number, text in unit.runs:
        is_filter = bool(re.match(r'\s*emit\s', text))
        if is_filter and files is not None:
            # A path filter naming a script that no longer exists never fires.
            for m in FILTER_FILE.finditer(text):
                path = m.group(0).replace('\\', '')
                if path not in files:
                    bad(number, 'path filter names a file that does not exist in git: %s' % path)
        for m in ([] if is_filter else SCRIPT.finditer(text)):
            path = m.group(1).rstrip('.,:')
            if '${{' in path or path.endswith('/') or files is None:
                continue
            if path not in files and not any(f.startswith(path + '/') for f in files):
                bad(number, 'script path does not exist in git: %s' % path)
        if 'regen.sh' in text:
            for m in re.finditer(r'--only[ =]([\w,-]+)', text):
                for name in m.group(1).split(','):
                    if regen is not None and name and name not in regen:
                        bad(number, 'regen.sh has no generator %r (has: %s)' % (name, ', '.join(sorted(regen))))
    for number, pattern in regexes_in(unit.runs):
        try:
            re.compile(pattern)
        except re.error as exc:
            bad(number, 'path-filter regex does not compile (%s): %s' % (exc, pattern[:60]))
    for number in saves_off_master(unit):
        bad(number, 'rust-cache must save only from master: %s' % MASTER_ONLY)
    for number, value in unit.uses:
        if value.startswith('./'):
            target = root / value[2:]
            if not (target.is_dir() and (target / 'action.yml').is_file()
                    or target.is_file() or (target.is_dir() and (target / 'action.yaml').is_file())):
                bad(number, 'local action does not exist: %s' % value)
        else:
            ref = value.partition('@')[2]
            if not SHA.match(ref):
                bad(number, 'third-party action is not pinned to a commit SHA: %s' % value)
            elif not unit.use_comments.get(number):
                bad(number, 'pinned action has no `# version` comment: %s' % value)
    return problems


def check_workflow(rel, text, root=ROOT, files=None, regen=None):
    """(problems, job count)."""
    jobs = split_jobs(text)
    if jobs is None or not jobs:
        return [(rel, 0, 'no jobs: found')], 0
    problems = []
    for name, unit in jobs.items():
        for dep in unit.needs:
            if dep not in jobs:
                problems.append((rel, unit.lines[0][0] if unit.lines else 0,
                                 'job %s: needs unknown job %s' % (name, dep)))
        problems.extend(check_unit(rel, unit, root, files, regen, jobs))
        if name in AGGREGATE_IDS and unit.has_steps and not unit.is_call:
            exempt = AGGREGATE_EXEMPT.get(Path(rel).name, {})
            for other in jobs:
                if other != name and other not in unit.needs and other not in exempt:
                    problems.append((rel, unit.lines[0][0] if unit.lines else 0,
                                     'aggregate job %s does not need %s '
                                     '(add it, or exempt it with a reason in AGGREGATE_EXEMPT)'
                                     % (name, other)))
    required = AGGREGATE_REQUIRED.get(Path(rel).name)
    if required and not (required in jobs and jobs[required].has_steps):
        problems.append((rel, 0, 'aggregate job %s is missing' % required))
    return problems, len(jobs)


def check_action(rel, text, root=ROOT, files=None, regen=None):
    unit = action_unit(text)
    return check_unit(rel, unit, root, files, regen, None, is_action=True)


def self_test():
    import tempfile

    good = '''name: T
jobs:
  changes:
    runs-on: x
    outputs:
      rust: ${{ steps.files.outputs.rust }}
    steps:
      - uses: actions/checkout@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa # v7
      - id: files
        run: |
          emit rust '^(a|b)/'
          echo "rust=true" >> "$GITHUB_OUTPUT"
  build:
    needs: [changes]
    if: needs.changes.outputs.rust == 'true'
    steps:
      - uses: ./.github/actions/env
      - name: Cache
        uses: Swatinem/rust-cache@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa # v2
        with:
          key: x
          save-if: ${{ github.ref == 'refs/heads/master' }}
      - run: bash .shots/real.sh && bash .shots/regen.sh --check --only gen-a,gen-b
      # needs.ghost.result in a comment is ignored
      - run: |
          grep -qE '^(x|y)$' file
  ci:
    needs:
      - changes
      - build
    if: always()
    steps:
      - run: echo ${{ needs.build.result }}
'''
    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / '.github' / 'actions' / 'env').mkdir(parents=True)
        (root / '.github' / 'actions' / 'env' / 'action.yml').write_text('runs:\n', encoding='utf-8')
        files = {'.shots/real.sh', '.shots/regen.sh'}
        regen = {'gen-a', 'gen-b'}

        def run(text, name='ci.yml'):
            return check_workflow(name, text, root, files, regen)

        got, jobs = run(good)
        if got or jobs != 3:
            failures.append('a consistent workflow was flagged: %r (%d jobs)' % (got, jobs))
        pinned = 'actions/checkout@' + 'a' * 40
        cache_save = "github.ref == 'refs/heads/master'"

        mutations = {
            'job missing from the aggregate needs': (
                good.replace('      - build\n', ''), 'does not need build'),
            'needs naming an unknown job': (
                good.replace('needs: [changes]', 'needs: [changes, nope]'), 'unknown job nope'),
            'needs context without a needs entry': (
                good.replace('needs: [changes]', 'needs: []'), 'is not in its needs'),
            'undeclared job output': (
                good.replace('needs.changes.outputs.rust', 'needs.changes.outputs.web'), 'declares no output web'),
            'step id that does not exist': (
                good.replace('steps.files.outputs', 'steps.other.outputs'), 'no step has id other'),
            'step output never written': (
                good.replace('steps.files.outputs.rust', 'steps.files.outputs.zzz'), 'never writes output zzz'),
            'missing script': (
                good.replace('.shots/real.sh', '.shots/ghost.sh'), 'ghost.sh'),
            'unknown regen name': (
                good.replace('gen-a,gen-b', 'gen-a,gen-c'), "no generator 'gen-c'"),
            'tag-pinned third-party action': (
                good.replace(pinned + ' # v7', 'actions/checkout@v7 # v7'), 'not pinned to a commit SHA'),
            'short-SHA third-party action': (
                good.replace(pinned, 'actions/checkout@' + 'a' * 7), 'not pinned to a commit SHA'),
            'branch-pinned third-party action': (
                good.replace(pinned + ' # v7', 'actions/checkout@main'), 'not pinned to a commit SHA'),
            'SHA pin without a version comment': (
                good.replace(' # v7', ''), 'no `# version` comment'),
            'missing local action': (
                good.replace('actions/env', 'actions/none'), 'local action does not exist'),
            'path filter naming a missing file': (
                good.replace("'^(a|b)/'", "'^(a|b)/|\\.shots/ghost\\.py$'"), 'path filter names a file'),
            'rust-cache saving from pull requests': (
                good.replace(cache_save, "github.ref_type != 'tag'"), 'save only from master'),
            'rust-cache with no save-if': (
                good.replace("          save-if: ${{ %s }}\n" % cache_save, ''), 'save only from master'),
            'bad path-filter regex': (
                good.replace("'^(a|b)/'", "'^(a|b/'"), 'does not compile'),
        }
        for label, (text, needle) in mutations.items():
            got = run(text)[0]
            if not any(needle in p[2] for p in got):
                failures.append('%s was not reported (wanted %r): %r' % (label, needle, got))
        if not any('is missing' in p[2] for p in run('jobs:\n  a:\n    steps:\n      - run: x\n')[0]):
            failures.append('a ci.yml without an aggregate job was not reported')
        if not run('name: nope\n')[0]:
            failures.append('a workflow without jobs was not reported')

        exempt_text = good.replace('      - build\n', '').replace('needs.build.result', 'needs.changes.result')
        AGGREGATE_EXEMPT['ci.yml'] = {'build': 'test fixture'}
        try:
            if run(exempt_text)[0]:
                failures.append('an exempted job was still reported')
        finally:
            del AGGREGATE_EXEMPT['ci.yml']

        ci = 'run: python -B -m unittest discover -s .shots -p \'test_*.py\'\n'
        tests = {'.shots/test_a.py', '.shots/sub/test_b.py', '.shots/notatest.py'}
        if uncovered_tests([ci], tests) != ['.shots/sub/test_b.py']:
            failures.append('discover of .shots did not cover exactly its own directory: %r'
                            % uncovered_tests([ci], tests))
        if uncovered_tests([ci + 'run: python .shots/sub/test_b.py\n'], tests):
            failures.append('an explicitly run test was reported uncovered')
        if uncovered_tests(['run: unittest discover -s .shots/sub\n  # python .shots/test_a.py\n'],
                           tests) != ['.shots/test_a.py']:
            failures.append('a commented-out test run or other-dir discover counted as coverage')
        if uncovered_tests(['run: python -m unittest discover -s .shots -p "other_*.py"\n'],
                           {'.shots/test_a.py'}) != ['.shots/test_a.py']:
            failures.append('discover with a narrowing pattern was counted as coverage')

        action = '''runs:
  using: composite
  steps:
    - id: probe
      shell: bash
      run: echo "value=1" >> "$GITHUB_OUTPUT"
    - run: echo ${{ steps.probe.outputs.value }}
'''
        if check_action('a.yml', action, root, files, regen):
            failures.append('a consistent composite action was flagged')
        if not check_action('a.yml', action.replace('steps.probe', 'steps.gone'), root, files, regen):
            failures.append('a dangling step reference in an action was not reported')

    for failure in failures:
        print('! self-test: ' + failure)
    if failures:
        print('self-test FAIL')
        return 1
    print('self-test PASS: aggregate needs, needs/step outputs, missing scripts, '
          'regen names, local actions, unrun tests, unpinned actions, off-master cache saves and path-filter regexes are reported; '
          'consistent workflows and composite actions are not')
    return 0


def main():
    if self_test() != 0:
        return 1
    files = tracked_files()
    regen = regen_names()
    errors = []
    if files is None:
        errors.append('git ls-files failed')
    if not regen:
        errors.append('could not read the ORDER array from .shots/regen.sh')
    workflows = sorted((ROOT / '.github' / 'workflows').glob('*.y*ml'))
    actions = sorted((ROOT / '.github' / 'actions').glob('*/action.y*ml'))
    if not workflows:
        errors.append('no workflows under .github/workflows/')
    problems, job_count = [], 0
    for path in workflows:
        rel = path.relative_to(ROOT).as_posix()
        got, count = check_workflow(rel, path.read_text(encoding='utf-8'), ROOT, files, regen)
        problems.extend(got)
        job_count += count
    for path in actions:
        rel = path.relative_to(ROOT).as_posix()
        got = check_action(rel, path.read_text(encoding='utf-8'), ROOT, files, regen)
        problems.extend(got)
    for error in errors:
        print('AUDIT READER ERROR: %s' % error)
    if files is not None:
        texts = [p.read_text(encoding='utf-8') for p in workflows + actions]
        for rel in uncovered_tests(texts, files):
            problems.append((rel, 0, 'test is not run by any workflow '
                             '(add it, or cover its directory with unittest discover)'))
    print('workflows checked    : %d' % (len(workflows) + len(actions)))
    print('jobs checked         : %d' % job_count)
    print('PROBLEMS             : %d' % len(problems))
    for rel, number, text in problems:
        print('- %s:%d: %s' % (rel, number, text))
    return 1 if problems or errors else 0


if __name__ == '__main__':
    if '--self-test' in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(main())
