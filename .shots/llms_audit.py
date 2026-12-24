"""Fail when llms.txt names an API that no longer exists in crates/.

`llms.txt` is the public API reference agents copy from. Its ```rust fences
are compiled as doctests (`crates/herogpui/src/lib.rs`, `LlmsTxtSnippets`);
this audit covers the rest, the inline backticked references, which nothing
else reads. Round 3 found `anim::hover_fade` stale for exactly that reason.

It reads backticked spans outside fences and checks, against every `.rs` file
under `crates/`:

* `.method(` -- some `fn method` exists;
* `Type::item` -- `Type` is declared (struct/enum/trait/type, or re-exported
  by a `pub use`) and `item` is a declared fn, const or variant;
* `module::item` -- `module` is a module under crates/ and `item` is declared
  (`herogpui::item` and `herogpui_core::item` likewise);
* `Type::ctor(..).a().b()` chains -- every chained method is defined in the
  module that declares `Type`, or is a shared method (defined in three or
  more files, e.g. `child`, `sx`, `full_width`);
* a bare CamelCase span -- the word appears in crates/ (a type or variant).

Names that belong to GPUI, the standard library or HeroUI/React are listed in
`ALLOW` with the reason; an entry that no longer matches anything is itself
reported, so the list cannot rot.

    python .shots/llms_audit.py              # the report
    python .shots/llms_audit.py --self-test  # prove the guard fires
"""
from __future__ import annotations

from collections import Counter
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent.parent
SHARED_MIN_FILES = 3

# name -> reason. Prefixed by kind: `m:` method, `T:` type, `p:` path.
ALLOW = {
    'm:active': 'gpui Styled::active (pseudo-state style refinement)',
    'm:bg': 'gpui Styled::bg',
    'm:clone': 'std Clone::clone',
    'm:into_any_element': 'gpui IntoElement::into_any_element',
    'm:is_ascii_alphabetic': 'std char::is_ascii_alphabetic',
    'm:map': 'gpui FluentBuilder::map',
    'm:rounded_full': 'gpui Styled::rounded_full',
    'm:set_menus': 'gpui App::set_menus',
    'm:snap_to_window': 'gpui Anchored::snap_to_window',
    'm:when': 'gpui FluentBuilder::when',
    'm:when_none': 'gpui FluentBuilder::when_none',
    'm:when_some': 'gpui FluentBuilder::when_some',
    'T:CursorStyle': 'gpui::CursorStyle',
    'T:Display': 'std::fmt::Display',
    'T:Hsla': 'gpui::Hsla',
    'T:ImageSource': 'gpui::ImageSource',
    'T:Self': 'the Rust keyword',
    'T:WhiteSpace': 'gpui::WhiteSpace',
    'T:Window': 'gpui::Window',
    'p:core::prelude': 'std::prelude path quoted as a collision example',
    'p:f32::from': 'std',
    'p:f64::NAN': 'std',
    'p:v1::test': 'the React Aria / test-runner path, not Rust',
    't:Navbar': 'HeroUI v3 component named as omitted',
    't:Snippet': 'HeroUI v3 component named as omitted',
    't:Spacer': 'HeroUI v3 component named as omitted',
}


def read_sources(root):
    files = {}
    crates = root / 'crates'
    for path in sorted(crates.rglob('*.rs')) if crates.is_dir() else ():
        if 'target' in path.relative_to(root).parts:
            continue
        files[path.relative_to(root).as_posix()] = path.read_text(encoding='utf-8')
    return files


class Index:
    def __init__(self, files):
        self.files = files
        self.src = '\n'.join(files.values())
        self.fns = set(re.findall(r'\bfn\s+([A-Za-z_]\w*)', self.src))
        self.items = set(re.findall(
            r'\b(?:struct|enum|trait|type|const|static|union)\s+([A-Za-z_]\w*)', self.src))
        self.mods = set(re.findall(r'\bmod\s+(\w+)', self.src))
        self.mods |= {Path(p).stem for p in files}
        self.mods |= {Path(p).parent.name for p in files}
        self.words = set(re.findall(r'[A-Za-z_]\w*', self.src))
        self.reexports = set()
        for match in re.finditer(r'pub use [^;]*;', self.src, re.S):
            self.reexports |= set(re.findall(r'[A-Za-z_]\w*', match.group(0)))
        self.fn_files = Counter()
        for text in files.values():
            for name in set(re.findall(r'\bfn\s+([A-Za-z_]\w*)', text)):
                self.fn_files[name] += 1
        # One pass per file: scope_fns runs once per documented chain.
        self.declared_in = {}
        for path, text in files.items():
            for name in set(re.findall(
                    r'\b(?:struct|enum)\s+(?=([A-Za-z_]\w*))', text)):
                self.declared_in.setdefault(name, []).append(path)
        self._scopes = {}

    def scope_fns(self, type_name):
        """Fn names in the module (file or directory) declaring `type_name`."""
        declaring = self.declared_in.get(type_name)
        if not declaring:
            return None
        if type_name not in self._scopes:
            names = set()
            for path in declaring:
                stem = path[:-3]
                for other, text in self.files.items():
                    if other == path or other.startswith(stem + '/'):
                        names |= set(re.findall(r'\bfn\s+([A-Za-z_]\w*)', text))
            self._scopes[type_name] = names
        return self._scopes[type_name]


def prose_spans(text):
    text = re.sub(r'```.*?```', '', text, flags=re.S)
    return re.findall(r'`([^`\n]+)`', text)


def check(text, index):
    """Counter of unresolved references, keyed `kind:name`, one per distinct name."""
    missing = Counter()
    for span in prose_spans(text):
        for match in re.finditer(r'\.([a-z_]\w*)\(', span):
            if match.group(1) not in index.fns:
                missing['m:' + match.group(1)] += 1
        for match in re.finditer(r'\b([A-Z]\w*)::([A-Za-z_]\w*)', span):
            owner, item = match.groups()
            if owner not in index.items and owner not in index.reexports:
                missing['T:' + owner] += 1
            elif item not in index.words:
                missing['p:%s::%s' % (owner, item)] += 1
        for match in re.finditer(r'\b([a-z_][a-z0-9_]*)::([A-Za-z_]\w*)', span):
            owner, item = match.groups()
            if owner in ('gpui', 'std', 'self', 'crate', 'cfg', 'target_family'):
                continue
            if owner in ('herogpui', 'herogpui_core', 'herogpui_theme'):
                if item not in index.words:
                    missing['p:%s::%s' % (owner, item)] += 1
            elif owner not in index.mods:
                missing['p:%s::%s' % (owner, item)] += 1
            elif item not in index.words:
                missing['p:%s::%s' % (owner, item)] += 1
        chain = re.match(r'([A-Z]\w+)::\w+\(', span)
        if chain:
            scope = index.scope_fns(chain.group(1))
            if scope is not None:
                for match in re.finditer(r'\.([a-z_]\w*)\(', span):
                    name = match.group(1)
                    if (name in index.fns and name not in scope
                            and index.fn_files[name] < SHARED_MIN_FILES):
                        missing['m:%s (not on %s)' % (name, chain.group(1))] += 1
        if re.fullmatch(r'[A-Z][A-Za-z0-9]+', span) and span not in index.words:
            missing['t:' + span] += 1
    return missing


def unresolved(text, index, allow=ALLOW):
    missing = check(text, index)
    return sorted(k for k in missing if k not in allow), sorted(
        k for k in allow if k not in missing)


def fences(text):
    return re.findall(r'^```([^\n]*)\n', text, re.M)[::2]


def self_test():
    failures = []
    files = {
        'crates/x/src/widget.rs': (
            'pub struct Widget;\nimpl Widget { pub fn new() {} pub fn tint(self) {} }\n'
            'pub enum Kind { Solid, Soft }\npub mod anim { pub fn fade() {} }\n'),
        'crates/x/src/other.rs': 'pub struct Other;\nimpl Other { pub fn tint(self) {} pub fn only_other(self) {} }\n',
    }
    index = Index(files)
    good = '`Widget::new().tint()` `Kind::Soft` `anim::fade` `Kind` `Widget`\n'
    bad = ('`.gone(x)` `Widget::vanished` `Ghost::new` `anim::missing` `Kind::Hollow` '
           '`Widget::new().only_other()` `Phantom`\n')
    if check(good, index):
        failures.append('valid references flagged: %r' % dict(check(good, index)))
    got = set(check(bad, index))
    want = {'m:gone', 'T:Ghost', 'p:anim::missing', 'p:Kind::Hollow', 'p:Widget::vanished',
            'm:only_other (not on Widget)', 't:Phantom'}
    if got != want:
        failures.append('stale references not all reported: %r' % sorted(got ^ want))
    if '`Ghost::new`' not in bad or unresolved(bad, index, {'T:Ghost': 'r'})[0].count('T:Ghost'):
        failures.append('an allowlisted name was still reported')
    if unresolved(good, index, {'m:nothing': 'r'})[1] != ['m:nothing']:
        failures.append('a stale allowlist entry was not reported')
    fenced = 'a call inside a fence is ignored:\n```rust\nlet _ = `a.hidden()`;\n```\n'
    if check(fenced, index):
        failures.append('fence content was read as prose')
    for failure in failures:
        print('! self-test: ' + failure)
    if failures:
        print('self-test FAIL')
        return 1
    print('self-test PASS: stale methods, types, paths, variants, misplaced chain '
          'methods and stale allowlist entries are reported; valid names and fences are not')
    return 0


def main():
    if self_test() != 0:
        return 1
    text = (ROOT / 'llms.txt').read_text(encoding='utf-8')
    index = Index(read_sources(ROOT))
    spans = prose_spans(text)
    tags = fences(text)
    stale, dead = unresolved(text, index)
    ignored = [t for t in tags if t and 'ignore' in re.split(r'[,\s]+', t)]
    print('source files read    : %d' % len(index.files))
    print('backticked spans     : %d' % len(spans))
    print('rust fences          : %d' % sum(1 for t in tags if t.split(',')[0].strip() == 'rust'))
    print('STALE REFERENCES     : %d' % len(stale))
    for name in stale:
        print('- ' + name)
    print('IGNORED FENCES       : %d' % len(ignored))
    print('stale allowlist entries: %d' % len(dead))
    for name in dead:
        print('- %s (%s)' % (name, ALLOW[name]))
    return 1 if stale or ignored or dead or not index.files else 0


if __name__ == '__main__':
    if '--self-test' in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(main())
