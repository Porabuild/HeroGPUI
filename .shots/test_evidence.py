"""Behaviour-test evidence for the audits.

An audit claim is normally backed by a source pattern. A pattern over a call
shape breaks on every pure refactor (rounds 2 and 3 of the review loop broke
four of them), so a claim whose behaviour a `TestAppContext` test can observe
is backed by that test instead: the audit names it with `TestEvidence` and
this module verifies the test is still there -- declared with `#[test]` or
`#[gpui::test]`, not `#[ignore]`d, not commented out, and compiled into a test
target. Whether the test *passes* is `cargo test`'s business; whether it
exists is this reader's.

    python .shots/test_evidence.py --self-test
"""
import io
import os
import re
import sys

sys.stdout.reconfigure(encoding='utf-8', errors='replace')

CRATE = os.path.join('crates', 'herogpui-components')

_TEST_FN = re.compile(
    r'(?m)^[ \t]*#\[(?:gpui::)?test\][ \t]*\n'
    r'((?:[ \t]*(?:#\[[^\n]*\]|//[^\n]*)[ \t]*\n)*)'
    r'[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)\s*\('
)


class TestEvidence:
    """Named behaviour tests in `path` (relative to the component crate)."""
    __test__ = False  # not a pytest class

    def __init__(self, path, names):
        self.path = path
        self.names = tuple(names)

    def __repr__(self):
        return 'tests %s::{%s}' % (self.path, ', '.join(self.names))


def declared_tests(text):
    """Names of live (not ignored) test fns in `text`.

    In a `src/` file the tests must sit after its `#[cfg(test)]` marker, so a
    same-named production fn never counts.
    """
    out = set()
    gate = text.find('#[cfg(test)]')
    for match in _TEST_FN.finditer(text):
        if '#[ignore' in match.group(1):
            continue
        out.add((match.group(2), match.start()))
    return out, gate


def _compiled(root, path):
    """Whether the integration-test file `path` is part of a test target."""
    base = os.path.basename(path)
    tests = os.path.join(root, 'tests')
    with io.open(os.path.join(root, 'Cargo.toml'), encoding='utf-8') as f:
        manifest = f.read()
    if re.search(r'path\s*=\s*"tests/%s"' % re.escape(base), manifest):
        return True
    for name in sorted(os.listdir(tests)):
        full = os.path.join(tests, name)
        if name.endswith('.rs') and os.path.isfile(full):
            with io.open(full, encoding='utf-8') as f:
                text = f.read()
            if re.search(r'#\[path\s*=\s*"%s"\]' % re.escape(base), text):
                return True
    return False


def problems(evidence, root=CRATE, text=None):
    """Why `evidence` does not hold; an empty list when it does."""
    path = os.path.join(root, evidence.path)
    if text is None:
        if not os.path.isfile(path):
            return ['%s: no such file' % evidence.path]
        with io.open(path, encoding='utf-8') as f:
            text = f.read()
    found, gate = declared_tests(text)
    in_src = evidence.path.replace('\\', '/').startswith('src/')
    out = []
    for name in evidence.names:
        hits = [pos for n, pos in found if n == name]
        if not hits:
            out.append('%s: no live test fn `%s`' % (evidence.path, name))
        elif in_src and (gate < 0 or all(pos < gate for pos in hits)):
            out.append('%s: `%s` is not inside the #[cfg(test)] module' % (evidence.path, name))
    if not in_src and not out and not _compiled(root, evidence.path):
        out.append('%s: not compiled into any test target' % evidence.path)
    return out


def self_test():
    ok = TestEvidence('src/x.rs', ['good'])
    base = (
        'fn good() {}\n#[cfg(test)]\nmod tests {\n'
        '    #[gpui::test]\n    fn good(cx: &mut Cx) {}\n}\n'
    )
    failures = []
    if problems(ok, text=base):
        failures.append('a live gpui test in a cfg(test) module was rejected')
    for label, text in (
        ('missing', base.replace('fn good(cx', 'fn other(cx')),
        ('commented out', base.replace('    #[gpui::test]', '    // #[gpui::test]')),
        ('ignored', base.replace('    #[gpui::test]\n', '    #[gpui::test]\n    #[ignore]\n')),
        ('production fn only', 'fn good() {}\n#[cfg(test)]\nmod tests {}\n'),
        ('no attribute', base.replace('    #[gpui::test]\n', '')),
        ('outside cfg(test)', base.replace('#[cfg(test)]\nmod tests {', 'mod tests {')),
    ):
        if not problems(ok, text=text):
            failures.append('%s was accepted' % label)
    stacked = base.replace('    #[gpui::test]\n', '    #[gpui::test]\n    #[expect(unused)]\n')
    if problems(ok, text=stacked):
        failures.append('a test with stacked attributes was rejected')
    if not problems(TestEvidence('tests/not-a-file.rs', ['x'])):
        failures.append('a missing file was accepted')
    if not problems(TestEvidence('tests/hover_overrides.rs', ['no_such_test'])):
        failures.append('a missing test in a real file was accepted')
    if problems(TestEvidence('tests/calendars_and_more.rs',
                             ['select_shift_arrows_extend_and_reverse_shrink'])):
        failures.append('a real compiled test was rejected')
    for line in failures:
        print('self-test FAIL: ' + line)
    if not failures:
        print('self-test PASS: live, ignored, commented, mis-scoped and uncompiled tests')
    return 1 if failures else 0


if __name__ == '__main__':
    if '--self-test' in sys.argv:
        sys.exit(self_test())
    print(__doc__)
    sys.exit(2)
