"""Run the checks that the files changed on this branch can break.

    python .shots/check_changed.py               # against origin/master
    python .shots/check_changed.py --base HEAD   # uncommitted work only
    python .shots/check_changed.py --list        # print the plan, run nothing

This is the quick check before pushing, not the gate: CI still runs everything.
The gallery interaction sweep is the slowest test in the repository, so it runs
here only with `--sweep`; use that for interaction, focus, overlay or state
changes. A path no rule covers selects every check, so a gap in the rules costs
time instead of hiding a failure.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parent.parent
TESTS = 'crates/herogpui-components/tests/'
COMPONENTS = 'herogpui-components'
EXAMPLES = ['herogpui-example-' + name for name in ('desktop-workbench', 'form', 'hello-button', 'theme-switch')]
# Each library crate, then the workspace crates whose tests exercise it. The
# gallery, the facade and the examples compile against all of them.
DEPENDENTS = {
    'herogpui-core': ['herogpui-core', 'herogpui-theme', COMPONENTS, 'herogpui', 'herogpui-gallery', *EXAMPLES],
    'herogpui-theme': ['herogpui-theme', COMPONENTS, 'herogpui', 'herogpui-gallery', *EXAMPLES],
    COMPONENTS: [COMPONENTS, 'herogpui', 'herogpui-gallery', *EXAMPLES],
    'herogpui': ['herogpui', 'herogpui-gallery', *EXAMPLES],
    'herogpui-web': [],
}
SWEEP = 'sweep_shard_'
# Scans every crate's sources and the gallery's, not only its own package's.
SOURCE_SCAN = 'wasm_portability.rs'
# Everything about how the workspace is compiled or judged.
BUILD_INPUT = re.compile(r'^(Cargo\.(toml|lock)|rust-toolchain\.toml|rustfmt\.toml|clippy\.toml|deny\.toml'
                         r'|\.cargo/.*|\.shots/(run-tests|lint)\.sh|(crates/[^/]+|gallery|examples/.+)/Cargo\.toml)$')


def suites_of(module, suite_sources):
    """The suite binaries whose source links the test module `module`."""
    line = re.compile(r'^#\[path = "%s"\]$' % re.escape(module), re.M)
    return sorted(name for name, text in suite_sources.items() if line.search(text))


def plan(paths, suite_sources, sweep=False):
    """Ordered check names, and `(package, suites)` pairs for `cargo test`.

    `suites` is None for the whole package.
    """
    checks, packages, suites = set(), set(), set()

    def everything():
        checks.update(('fmt', 'clippy', 'deny', 'isolation', 'regen', 'parity', 'scripts'))
        packages.update(DEPENDENTS['herogpui-core'])

    for path in paths:
        if BUILD_INPUT.match(path):
            everything()
        elif path.startswith(TESTS):
            checks.update(('fmt', 'clippy', 'regen', 'parity'))
            name = path[len(TESTS):]
            found = [name[:-3]] if name in suite_sources else suites_of(name, suite_sources)
            if name.endswith('.md'):
                pass
            elif found:
                suites.update(Path(s).stem for s in found)
            else:
                packages.add(COMPONENTS)  # the shared harness, or not linked yet
        elif path.startswith('crates/') and path.split('/')[1] in DEPENDENTS:
            checks.update(('fmt', 'clippy', 'regen', 'parity'))
            packages.update(DEPENDENTS[path.split('/')[1]])
            suites.update(Path(s).stem for s in suites_of(SOURCE_SCAN, suite_sources))
        elif path.startswith('gallery/') or path == 'web/src/data/rust-examples.json':
            checks.update(('fmt', 'clippy', 'regen', 'parity'))
            packages.add('herogpui-gallery')
            suites.update(Path(s).stem for s in suites_of(SOURCE_SCAN, suite_sources))
        elif path.startswith('examples/') and 'herogpui-example-' + path.split('/')[1] in EXAMPLES:
            checks.update(('fmt', 'clippy'))
            packages.add('herogpui-example-' + path.split('/')[1])
        elif path == 'llms.txt':  # its fences are the facade's doctests
            checks.update(('regen', 'parity'))
            packages.add('herogpui')
        elif path.startswith('.shots/isolation/'):
            checks.add('isolation')
        elif path.startswith('.shots/') or path.startswith('.github/'):
            checks.update(('scripts', 'regen', 'parity'))
        elif path.startswith('web/'):
            checks.update(('web', 'regen', 'parity'))
        elif path.startswith('docs/') or path.endswith('.md'):
            checks.update(('regen', 'parity'))
        else:
            everything()
    if COMPONENTS in packages:
        suites.clear()
    tests = [(name, None) for name in DEPENDENTS['herogpui-core'] if name in packages]
    if suites:
        tests.append((COMPONENTS, sorted(suites)))
    order = ('fmt', 'scripts', 'parity', 'regen', 'web', 'isolation', 'deny', 'clippy')
    return [name for name in order if name in checks], tests, sweep and bool(packages)


def self_tests(paths, read):
    """Changed `.shots` scripts that carry a `--self-test` CI also runs."""
    return [p for p in paths if re.fullmatch(r'\.shots/[\w-]+\.(py|sh)', p)
            and p not in ('.shots/check_changed.py', '.shots/test_check_changed.py')
            and '--self-test' in read(p)]


def not_run(paths, tests, sweep, web_ready=True):
    """What CI covers for these paths and this script does not."""
    missing = []
    if any(name == 'herogpui-gallery' for name, _ in tests) and not sweep:
        missing.append('the gallery interaction sweep (--sweep runs it)')
    if any(p.startswith(('crates/', 'gallery/')) or BUILD_INPUT.match(p) for p in paths):
        missing.append('the wasm32 build, rustdoc, semver, each-feature and other-OS jobs')
    if any(p.startswith('web/') for p in paths):
        missing.append('the website lint and production build')
        if not web_ready:
            missing.append('the website type check (run `pnpm install` in web/ to include it)')
    if any(p.startswith('.shots/reference/') or p.endswith(('.ps1', 'visual_regression.py')) for p in paths):
        missing.append('the Pillow and PowerShell script tests')
    return missing


def changed_paths(base):
    def git(*args):
        done = subprocess.run(['git', *args], cwd=ROOT, capture_output=True, text=True, encoding='utf-8')
        if done.returncode != 0:
            raise SystemExit('check: git %s failed: %s' % (args[0], done.stderr.strip()))
        return done.stdout

    start = git('merge-base', base, 'HEAD').strip()
    # --no-renames lists a moved file under both names.
    listed = (git('diff', '--name-only', '--no-renames', '-z', start)
              + git('ls-files', '--others', '--exclude-standard', '-z'))
    return sorted({p for p in listed.split('\0') if p})


def commands(checks, tests, sweep, bash='bash'):
    """(label, argv, cwd) lists: `quick` may run side by side, `builds` may not."""
    shots, py = '.shots/', [sys.executable, '-B']
    pnpm = shutil.which('pnpm') or 'pnpm'
    known = {
        'fmt': ('format', ['cargo', 'fmt', '--all', '--', '--check'], '.'),
        'scripts': ('.shots unit tests', py + ['-m', 'unittest', 'discover', '-s', '.shots', '-p', 'test_*.py'], '.'),
        'parity': ('parity audits', py + [shots + 'parity_report.py'], '.'),
        'regen': ('generated files', [bash, shots + 'regen.sh', '--check'], '.'),
        'web': ('website types', [pnpm, 'run', 'typecheck'], 'web'),
        'deny': ('cargo-deny', ['cargo', 'deny', '--locked', 'check'], '.'),
        'isolation': ('worktree isolation', py + [shots + 'isolation/test_worktree_isolation.py'], '.'),
        'clippy': ('clippy', ['cargo', 'clippy', '--workspace', '--all-targets', '--locked',
                              '--', '-D', 'warnings'], '.'),
    }
    quick = [known[name] for name in checks if name != 'clippy']
    builds = [known['clippy']] if 'clippy' in checks else []
    run = [bash, shots + 'run-tests.sh']
    whole = [name for name, suites in tests if suites is None]
    if whole:
        argv = run + [arg for name in whole for arg in ('-p', name)] + ['--locked']
        if 'herogpui-gallery' in whole and not sweep:
            argv += ['--', '--skip', SWEEP]
        builds.append(('tests: ' + ', '.join(whole), argv, '.'))
    for name, suites in tests:
        if suites is not None:
            argv = run + ['-p', name] + [arg for suite in suites for arg in ('--test', suite)] + ['--locked']
            builds.append(('tests: ' + ', '.join(suites), argv, '.'))
    return quick, builds


def find_bash():
    """Git's bash on Windows: `bash` alone can be the WSL launcher."""
    if os.name != 'nt':
        return 'bash'
    git = shutil.which('git')
    for parent in Path(git).resolve().parents if git else ():
        for rel in ('bin/bash.exe', 'usr/bin/bash.exe'):
            if (parent / rel).is_file():
                return str(parent / rel)
    raise SystemExit('check: Git Bash was not found beside git; the gates are bash scripts')


def run_one(step):
    label, argv, cwd = step
    started = time.time()
    try:
        done = subprocess.run(argv, cwd=ROOT / cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              text=True, encoding='utf-8', errors='replace')
        code, output = done.returncode, done.stdout
    except OSError as error:
        code, output = 127, str(error)
    print('%-4s %6.1fs  %s' % ('ok' if code == 0 else 'FAIL', time.time() - started, label), flush=True)
    return label, code, output


def main():
    # Tool output is UTF-8; a Windows console code page cannot print all of it.
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--base', default='origin/master', help='compare with this ref (default: origin/master)')
    parser.add_argument('--list', action='store_true', help='print the plan and run nothing')
    parser.add_argument('--sweep', action='store_true', help='also run the gallery interaction sweep')
    args = parser.parse_args()
    paths = changed_paths(args.base)
    if not paths:
        print('check: nothing changed against %s' % args.base)
        return 0
    sources = {p.name: p.read_text(encoding='utf-8') for p in (ROOT / TESTS).glob('suite_*.rs')}
    if not sources:
        raise SystemExit('check: no suite_*.rs under %s' % TESTS)
    checks, tests, sweep = plan(paths, sources, args.sweep)
    web_ready = (ROOT / 'web' / 'node_modules').is_dir()
    if not web_ready:
        checks = [name for name in checks if name != 'web']
    bash = find_bash()
    quick, builds = commands(checks, tests, sweep, bash)
    for path in self_tests(paths, lambda p: (ROOT / p).read_text(encoding='utf-8') if (ROOT / p).is_file() else ''):
        runner = [bash] if path.endswith('.sh') else [sys.executable, '-B']
        quick.append((path + ' --self-test', runner + [path, '--self-test'], '.'))
    print('check: %d changed files against %s' % (len(paths), args.base))
    if args.list:
        for label, argv, _ in quick + builds:
            print('  %-28s %s' % (label, ' '.join(argv)))
        for name in not_run(paths, tests, sweep, web_ready):
            print('left to CI: ' + name)
        return 0
    if builds and not os.environ.get('CI'):
        subprocess.run([sys.executable, '-B', str(ROOT / '.shots' / 'seed_target.py')], cwd=ROOT)
    # Quick checks compile nothing in target/, so they share the machine. Builds
    # take turns: Cargo locks the build folder, and rustc is what uses memory.
    with ThreadPoolExecutor(max_workers=3) as pool:
        results = list(pool.map(run_one, quick))
    results += [run_one(step) for step in builds]
    failed = [row for row in results if row[1] != 0]
    for label, code, output in failed:
        print('\n--- %s (exit %d)\n%s' % (label, code, output.rstrip()))
    for name in not_run(paths, tests, sweep, web_ready):
        print('left to CI: ' + name)
    print('check: %s' % ('FAILED: ' + ', '.join(row[0] for row in failed) if failed else 'passed'))
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main())
