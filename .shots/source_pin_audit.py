"""Ratchet: no new tests that match Rust *source text* instead of behaviour.

A source pin is a test that reads a `.rs` file (`include_str!("x.rs")`, the
`source_scan` helpers, a `fn implementation()` that returns source) and asserts
on its text: `source.contains("crate::anim::hover_fade(")`. It passes while the
text survives and breaks on any pure refactor, and it stays green when the code
it names is dead or wrong. Rounds 2 and 3 of the review loop broke a dozen of
them with behaviour-preserving changes. The fix is a test that observes
behaviour (a `TestAppContext` test; see `crates/herogpui-components/src/
test_probe.rs`); what is left is API-shape rules only source can show, and those
belong in clippy configuration or one audit.

This audit counts, per file, the matches (`contains`, `matches`, `find`,
`rfind`, `starts_with`, `ends_with`) made on a value derived from Rust source,
plus the `source_scan` helper call sites, and the regex-literal count of the
behaviour, design, animation, state and accessibility audits (their evidence is
read from Rust source too). It fails when any file's count is above the
checked-in baseline, `docs/parity/source-pins.json`.

Lowering is welcome: the audit says when the baseline can shrink, and

    python .shots/source_pin_audit.py --write-baseline

rewrites it. Raising a count means a reviewer is asked to accept a new pin, so
the baseline is deliberately not part of `regen.sh`.

    python .shots/source_pin_audit.py                  # the check
    python .shots/source_pin_audit.py --write-baseline # accept the current counts
    python .shots/source_pin_audit.py --self-test      # prove the counter fires

Counts are a heuristic over text (comments stripped, names tracked through
`let` bindings); it measures growth, not precision.
"""
from __future__ import annotations

import io
import json
import os
import re
import sys
import tokenize

sys.stdout.reconfigure(encoding='utf-8', errors='replace')

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BASELINE = os.path.join('docs', 'parity', 'source-pins.json')
RUST_ROOTS = ('crates',)
AUDITS = ('behaviour_audit.py', 'design_audit.py', 'anim_audit.py',
          'state_audit.py', 'a11y_audit.py')

# Files that mention source text without being pins, with the reason.
EXEMPT = {
    'crates/herogpui-components/tests/source_scan/mod.rs':
        'the scanner helpers themselves; their call sites are counted',
    'crates/herogpui-components/src/gallery_source.rs':
        'embeds gallery sources for display, asserts nothing on them',
}

# Names a source string is conventionally bound to, in a file that reads source.
SOURCE_NAMES = ('source', 'src', 'compact', 'implementation', 'body')
MATCH = r'(?:contains|matches|find|rfind|starts_with|ends_with)'
HELPERS = ('scope_contains', 'assert_chrome_call_is_under', 'enclosing_function')
SOURCE_READ = re.compile(
    r'include_str!\(\s*"[^"]*\.rs"\s*\)|\bcomponent_src\(|\bimplementation\(\)'
    r'|read_to_string\([^)]*\.rs')
LET = re.compile(r'\blet\s+(?:mut\s+)?(\w+)\s*(?::[^=;]+)?=\s*([^;]*);', re.S)
SOURCE_FN = re.compile(
    r'\bfn\s+(\w+)\s*\([^)]*\)\s*->\s*(?:String|&str|&\'static str)\s*\{(.*?)\n\s*\}', re.S)


def strip_comments(text):
    """Line and block comments removed (a pin named only in prose is no pin)."""
    text = re.sub(r'/\*.*?\*/', '', text, flags=re.S)
    return re.sub(r'(?m)^[ \t]*//.*$', '', text)


def count_pins(text):
    """(source-text matches, helper call sites) in one Rust file's text."""
    text = strip_comments(text)
    if not SOURCE_READ.search(text) and not any(h + '(' in text for h in HELPERS):
        return 0
    tainted = set(SOURCE_NAMES)
    source_fns = {name for name, body in SOURCE_FN.findall(text) if SOURCE_READ.search(body)}
    for _ in range(3):
        for name, rhs in LET.findall(text):
            if SOURCE_READ.search(rhs) or any(
                    re.match(r'\s*&?%s\b' % re.escape(t), rhs) for t in tainted - set(SOURCE_NAMES)):
                tainted.add(name)
            elif any(re.search(r'\b%s\(\)' % re.escape(f), rhs) for f in source_fns):
                tainted.add(name)
    count = 0
    for name in tainted:
        count += len(re.findall(r'\b%s\s*\.\s*%s\s*\(' % (re.escape(name), MATCH), text))
    for fn in source_fns:
        count += len(re.findall(r'\b%s\(\)\s*\.\s*%s\s*\(' % (re.escape(fn), MATCH), text))
    count += len(re.findall(
        r'include_str!\(\s*"[^"]*\.rs"\s*\)(?:\s*\.\s*\w+\([^()]*\))*\s*\.\s*%s\s*\(' % MATCH, text))
    for helper in HELPERS:
        # Call sites only: the definition is `fn helper(`, not a pin.
        count += len(re.findall(r'(?<!fn )(?<![\w])%s\(' % helper, text))
    return count


REGEX_HINT = re.compile(r'\\[sSwWdDb(){}.\[\]]|\(\?|\.\*|\.\+')


def count_regex_literals(text):
    """Raw-string literals in a Python audit that look like regular expressions."""
    count = 0
    try:
        for token in tokenize.generate_tokens(io.StringIO(text).readline):
            if token.type == tokenize.STRING:
                prefix = re.match(r'[A-Za-z]*', token.string).group(0).lower()
                if 'r' in prefix and REGEX_HINT.search(token.string):
                    count += 1
    except (tokenize.TokenError, IndentationError):
        return 0
    return count


def rust_files(root):
    for top in RUST_ROOTS:
        for base, dirs, names in os.walk(os.path.join(root, top)):
            dirs[:] = sorted(d for d in dirs if d not in ('target', 'node_modules', '.git'))
            for name in sorted(names):
                if name.endswith('.rs'):
                    yield os.path.join(base, name)


def measure(root=ROOT):
    """(files scanned, {path: pin count > 0}, {audit: regex-literal count})."""
    pins, scanned = {}, 0
    for path in rust_files(root):
        rel = os.path.relpath(path, root).replace(os.sep, '/')
        scanned += 1
        if rel in EXEMPT:
            continue
        found = count_pins(io.open(path, encoding='utf-8', errors='replace').read())
        if found:
            pins[rel] = found
    audits = {}
    for name in AUDITS:
        path = os.path.join(root, '.shots', name)
        audits['.shots/' + name] = count_regex_literals(
            io.open(path, encoding='utf-8').read()) if os.path.isfile(path) else 0
    return scanned, pins, audits


def compare(baseline, pins, audits):
    """(over, lowerable): per-file regressions and shrinkable entries."""
    over, lowerable = [], []
    for section, now in (('files', pins), ('audits', audits)):
        was = baseline.get(section, {})
        for path in sorted(set(now) | set(was)):
            have, allowed = now.get(path, 0), was.get(path, 0)
            if have > allowed:
                over.append((path, have, allowed))
            elif have < allowed:
                lowerable.append((path, have, allowed))
    return over, lowerable


def render(pins, audits):
    return json.dumps({
        'schema_version': 1,
        'note': 'Ratchet baseline for .shots/source_pin_audit.py: counts may only fall. '
                'Rewrite with `python .shots/source_pin_audit.py --write-baseline`.',
        'files': dict(sorted(pins.items())),
        'audits': dict(sorted(audits.items())),
    }, indent=2) + '\n'


def self_test():
    failures = []

    def expect(ok, message):
        if not ok:
            failures.append(message)

    bound = (
        '#[test] fn t() {\n'
        '    let source = include_str!("a.rs").split("#[cfg(test)]").next().unwrap();\n'
        '    assert!(source.contains("x") && source.contains("y"));\n'
        '    assert!(!source.matches("z").count() > 0);\n}\n')
    expect(count_pins(bound) == 3, 'a bound include_str! must count each match: %d' % count_pins(bound))
    chained = 'fn t() { assert!(include_str!("a.rs").contains("x")); }'
    expect(count_pins(chained) == 1, 'a chained include_str!(..).contains must count')
    expect(count_pins(bound.replace('    assert', '    // assert')) == 0,
           'commented-out assertions must not count')
    expect(count_pins('fn t() { let source = String::new(); assert!(source.contains("x")); }') == 0,
           'a runtime string in a file that reads no source must not count')
    expect(count_pins('fn t() { let s = include_str!("a.md"); assert!(s.contains("x")); }') == 0,
           'non-Rust includes must not count')
    derived = (
        'fn implementation() -> String {\n    include_str!("a.rs").split_whitespace().collect()\n}\n'
        'fn t() { let compact = implementation(); assert!(compact.contains("x")); '
        'assert!(implementation().contains("y")); }')
    expect(count_pins(derived) == 2, 'a source-returning fn must count: %d' % count_pins(derived))
    scoped = 'fn t() { scope_contains(&component_src("a.rs"), "m", "r").unwrap(); }'
    expect(count_pins(scoped) == 1, 'a source_scan helper call site must count')
    expect(count_pins('pub fn scope_contains(a: &str) {}') == 0, 'a helper definition must not count')
    expect(count_regex_literals("A = r'(?s)foo.*bar'\nB = 'plain'\nC = r'word'\n") == 1,
           'only regex-looking raw literals count')

    baseline = {'files': {'a.rs': 3, 'b.rs': 2}, 'audits': {'x.py': 5}}
    over, lowerable = compare(baseline, {'a.rs': 3, 'b.rs': 1, 'c.rs': 1}, {'x.py': 6})
    expect(sorted(o[0] for o in over) == ['c.rs', 'x.py'],
           'a new file and a raised audit count must fail: %r' % over)
    expect([entry[0] for entry in lowerable] == ['b.rs'], 'a lowered count must be reported shrinkable')
    over, lowerable = compare(baseline, {'a.rs': 3, 'b.rs': 2}, {'x.py': 5})
    expect(not over and not lowerable, 'an unchanged tree must pass cleanly')

    rendered = render({'b.rs': 2, 'a.rs': 1}, {'x.py': 5})
    expect(rendered == render({'a.rs': 1, 'b.rs': 2}, {'x.py': 5}), 'the baseline must be deterministic')
    expect(json.loads(rendered)['files'] == {'a.rs': 1, 'b.rs': 2}, 'the baseline must round-trip')

    for line in failures:
        print('! self-test: ' + line)
    if not failures:
        print('self-test PASS: bound, chained, derived and commented pins; helper call sites; '
              'baseline comparison, growth failure and deterministic rewrite')
    return int(bool(failures))


def main(argv):
    if '--self-test' in argv:
        return self_test()
    scanned, pins, audits = measure()
    path = os.path.join(ROOT, BASELINE)
    if '--write-baseline' in argv:
        with io.open(path, 'w', encoding='utf-8', newline='\n') as handle:
            handle.write(render(pins, audits))
        print('wrote %s: %d files with pins' % (BASELINE, len(pins)))
        return 0
    if not os.path.isfile(path):
        print('AUDIT READER ERROR: %s is missing; create it with --write-baseline' % BASELINE)
        return 1
    with io.open(path, encoding='utf-8') as handle:
        baseline = json.load(handle)
    over, lowerable = compare(baseline, pins, audits)
    for file, have, allowed in over:
        print('OVER BASELINE  %s: %d > %d' % (file, have, allowed))
    if over:
        print()
        print('A new source-text pin was added. Observe the behaviour instead (a TestAppContext '
              'test; crates/herogpui-components/src/test_probe.rs) or, for an API-shape rule only '
              'source can show, a clippy lint. If the pin is truly unavoidable, a reviewer accepts it '
              'by running --write-baseline.')
    for file, have, allowed in lowerable:
        print('can lower      %s: %d < %d' % (file, have, allowed))
    if lowerable and not over:
        print('The baseline can shrink: run `python .shots/source_pin_audit.py --write-baseline`.')
    print()
    print('rust files scanned           : %d' % scanned)
    print('source-text pins counted     : %d' % sum(pins.values()))
    print('audit regex literals counted : %d' % sum(audits.values()))
    print('baseline entries can shrink  : %d' % len(lowerable))
    print('PINS OVER BASELINE           : %d' % len(over))
    return 1 if over else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
