"""Forbid locale-dependent Python text I/O.

Python decodes text with the locale codepage unless told otherwise (cp1251 on
some Windows machines), so a UTF-8 file or child-process stream raises
UnicodeDecodeError there and passes on CI. This audit parses every tracked
*.py file and reports, without an explicit encoding= argument:

  * open() / io.open() / codecs-free text modes (any mode without 'b');
  * Path.read_text() / Path.write_text();
  * io.TextIOWrapper();
  * subprocess run / check_output / Popen / check_call / call with
    text=True, universal_newlines=True or errors=... but no encoding=.

Binary-mode calls are allowed. Receivers of read_text/write_text are not
type-checked, so any such method call is treated as pathlib.

    python3 .shots/encoding_audit.py              # the report
    python3 .shots/encoding_audit.py --self-test  # prove the guard fires
"""
from __future__ import annotations

import ast
from pathlib import Path
import subprocess
import sys
import warnings

ROOT = Path(__file__).resolve().parent.parent

SUBPROCESS_FUNCS = {'run', 'check_output', 'Popen', 'check_call', 'call'}


def _kw(call, name):
    for keyword in call.keywords:
        if keyword.arg == name:
            return keyword.value
    return None


def _has_star_kwargs(call):
    return any(k.arg is None for k in call.keywords)


def _call_name(call):
    func = call.func
    if isinstance(func, ast.Name):
        return None, func.id
    if isinstance(func, ast.Attribute):
        base = func.value.id if isinstance(func.value, ast.Name) else None
        return base, func.attr
    return None, None


def _mode_is_text(call, mode_index):
    mode = _kw(call, 'mode')
    if mode is None and len(call.args) > mode_index:
        mode = call.args[mode_index]
    if mode is None:
        return True
    if isinstance(mode, ast.Constant) and isinstance(mode.value, str):
        return 'b' not in mode.value
    return True  # a computed mode cannot be proven binary


def _has_encoding(call, position=None):
    if _kw(call, 'encoding') is not None:
        return True
    return position is not None and len(call.args) > position


def check_source(source, name='<src>'):
    """(line, message) for each locale-dependent text I/O call in source."""
    return sorted((node.lineno, text) for node, text in findings(source, name))


def findings(source, name='<src>'):
    """(call node, message) for each locale-dependent text I/O call."""
    problems = []
    with warnings.catch_warnings():
        warnings.simplefilter('ignore')  # parsing other files' escape warnings
        tree = ast.parse(source, filename=name)
    for node in ast.walk(tree):
        if not isinstance(node, ast.Call):
            continue
        base, attr = _call_name(node)
        if attr is None:
            continue
        if _has_star_kwargs(node) and _kw(node, 'encoding') is None:
            if attr in SUBPROCESS_FUNCS | {'open', 'read_text', 'write_text', 'TextIOWrapper'}:
                problems.append((node, '%s(**kwargs) hides whether encoding= is set' % attr))
            continue
        if attr == 'open' and base in (None, 'io'):
            if isinstance(node.func, ast.Name) or base == 'io':
                text, enc = _mode_is_text(node, 1), _has_encoding(node, 3)
            else:  # Path(...).open(mode, buffering, encoding)
                text, enc = _mode_is_text(node, 0), _has_encoding(node, 2)
            if text and not enc:
                problems.append((node, 'open() in text mode without encoding='))
        elif attr == 'open' and isinstance(node.func.value, ast.Call):
            # Path(p).open(mode, buffering, encoding)
            if _mode_is_text(node, 0) and not _has_encoding(node, 2):
                problems.append((node, 'open() in text mode without encoding='))
        elif attr == 'read_text' and not _has_encoding(node, 0):
            problems.append((node, 'read_text() without encoding='))
        elif attr == 'write_text' and not _has_encoding(node, 1):
            problems.append((node, 'write_text() without encoding='))
        elif attr == 'TextIOWrapper' and not _has_encoding(node, 1):
            problems.append((node, 'TextIOWrapper() without encoding='))
        elif attr in SUBPROCESS_FUNCS and base in (None, 'subprocess', 'sp'):
            text_kw = [_kw(node, k) for k in ('text', 'universal_newlines')]
            wants_text = any(v is not None and not (isinstance(v, ast.Constant) and not v.value)
                             for v in text_kw) or _kw(node, 'errors') is not None
            if wants_text and _kw(node, 'encoding') is None:
                problems.append((node, 'subprocess.%s text mode without encoding=' % attr))
    return problems


def tracked_python(root=ROOT):
    out = subprocess.run(['git', 'ls-files', '*.py'], cwd=root, check=True,
                         capture_output=True, encoding='utf-8')
    return [line for line in out.stdout.splitlines() if line]


def self_test():
    cases = [
        ("open(p)", 1), ("open(p, 'r')", 1), ("open(p, 'rb')", 0),
        ("open(p, 'wb')", 0), ("open(p, 'w', encoding='utf-8')", 0),
        ("open(p, 'w')", 1), ("open(p, mode='w')", 1),
        ("io.open(p)", 1), ("Path(p).open()", 1), ("Path(p).open('rb')", 0),
        ("Path(p).open('w', encoding='utf-8')", 0),
        ("p.read_text()", 1), ("p.read_text(encoding='utf-8')", 0),
        ("p.write_text(s)", 1), ("p.write_text(s, encoding='utf-8')", 0),
        ("json.load(open(p))", 1), ("json.load(open(p, encoding='utf-8'))", 0),
        ("io.TextIOWrapper(b)", 1), ("io.TextIOWrapper(b, encoding='utf-8')", 0),
        ("subprocess.run(c, text=True)", 1),
        ("subprocess.run(c, capture_output=True, text=True, encoding='utf-8')", 0),
        ("subprocess.run(c, capture_output=True)", 0),
        ("subprocess.run(c, text=False)", 0),
        ("subprocess.check_output(c, universal_newlines=True)", 1),
        ("subprocess.Popen(c, text=True)", 1),
        ("subprocess.Popen(c, text=True, encoding='utf-8', errors='replace')", 0),
        ("subprocess.run(c, **kw)", 1),
        ("os.open(p, 0)", 0),
        ("webbrowser.open(url)", 0),
    ]
    failures = []
    for source, want in cases:
        got = len(check_source(source))
        if got != want:
            failures.append('%r: expected %d finding(s), got %d' % (source, want, got))
    for failure in failures:
        print('! self-test: ' + failure)
    if failures:
        print('self-test FAIL')
        return 1
    print('self-test PASS: text-mode open, read_text, write_text, TextIOWrapper '
          'and text subprocess calls without encoding= are reported; binary '
          'and explicit-encoding calls are not')
    return 0


def main():
    if self_test() != 0:
        return 1
    files = tracked_python()
    if not files:
        print('AUDIT READER ERROR: git ls-files returned no Python files')
        return 1
    problems = []
    for rel in files:
        path = ROOT / rel
        try:
            source = path.read_text(encoding='utf-8')
            found = check_source(source, rel)
        except (OSError, UnicodeDecodeError, SyntaxError) as error:
            print('AUDIT READER ERROR: %s: %s' % (rel, error))
            return 1
        problems.extend((rel, line, text) for line, text in found)
    print('files checked        : %d' % len(files))
    print('PROBLEMS             : %d' % len(problems))
    for rel, line, text in problems:
        print('- %s:%d: %s' % (rel, line, text))
    return 1 if problems else 0


if __name__ == '__main__':
    if '--self-test' in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(main())
