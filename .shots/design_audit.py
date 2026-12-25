"""Diff v3's component stylesheets against the metrics this port renders.

The prop and animation audits both read documentation, and neither says anything
about whether a control is the right *size*: `api_audit.py` was perfectly happy
with a button whose corner radius was a third of v3's. This reads the real
stylesheets from the v3.2.7 tag of the React repo, resolves the Tailwind
utilities through v3's own token scales, and compares the result with the
constants this port renders from.

    python .shots/design_audit.py --fetch    # once; caches under $TEMP
    python .shots/design_audit.py

Both sides are mechanical -- v3's from its CSS, ours from the Rust that defines
each metric -- so neither can quietly go stale. A check whose pattern stops
matching is reported as unreadable rather than skipped.

Two things this got wrong before they were fixed, both worth keeping in mind:

* **Scope each rule.** Reading every `@apply` in a file mixes the base rule with
  the size modifiers, which made a medium button measure 32px because
  `.button--sm` lives in the same file.
* **Prefer the largest breakpoint.** v3's sheet is mobile-first, so `.button` is
  `h-10 md:h-9`: 40px on a phone, 36px from `md` up. A desktop app is past every
  breakpoint, so the `md` value is the one to match. Taking the base value makes
  every control a step too big.
"""
import functools
import io
import os
import re
import subprocess
import sys

sys.stdout.reconfigure(encoding='utf-8', errors='replace')

from bundle import CSS_CACHE as CACHE
COMPONENTS = ('https://raw.githubusercontent.com/heroui-inc/heroui/v3.2.7'
              '/packages/styles/components/%s.css')
# The same stylesheets are vendored so the audit needs no network and
# every run measures the same v3.2.7 tag. `--fetch` still refreshes upstream.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from component_source import list_modules, read_module, read_path
from test_evidence import TestEvidence, problems as test_evidence_problems
from bundle import css_cache as unpack

# v3's own scales, from themes/shared/theme.css and themes/default/variables.css.
SPACING = 4.0            # --spacing: 0.25rem
RADIUS_BASE = 8.0        # --radius: 0.5rem
RADIUS = {
    'none': 0.0, 'xs': RADIUS_BASE * 0.25, 'sm': RADIUS_BASE * 0.5,
    'md': RADIUS_BASE * 0.75, 'lg': RADIUS_BASE, 'xl': RADIUS_BASE * 1.5,
    '2xl': RADIUS_BASE * 2, '3xl': RADIUS_BASE * 3, '4xl': RADIUS_BASE * 4,
    'full': 9999.0, 'field': RADIUS_BASE * 1.5,
}
TEXT = {'xs': 12.0, 'sm': 14.0, 'base': 16.0, 'lg': 18.0, 'xl': 20.0, '2xl': 24.0,
        '3xl': 30.0, '4xl': 36.0}
# Tailwind's `text-*` utilities set a default line height alongside the size
# (text-4xl is 36/40). A rule only inherits the pair when it declares no
# explicit `leading-*` of its own -- `.typography--body` is `text-base
# leading-7`, and the leading-7 wins.
TEXT_LEADING = {'xs': 16.0, 'sm': 20.0, 'base': 24.0, 'lg': 28.0, 'xl': 28.0,
                '2xl': 32.0, '3xl': 36.0, '4xl': 40.0}
BREAKPOINTS = ['', 'sm', 'md', 'lg', 'xl', '2xl']

# A metric v3 deliberately does not declare. Absent means zero here, not
# unreadable: `.button` has no `min-w-*` because a v3 button hugs its label, and
# that is a real expectation to hold us to.
ABSENT_IS_ZERO = {('button', '.button', 'min_w')}

# A metric v3 declares that no `CHECKS` row can name, with the reason. Two kinds
# only, and both are about *where* the value lives rather than whether it is
# honoured:
#
# * `drives-the-height` -- a v3 field is `py-2` plus a line box, and this port
#   sets the 36px that comes to instead (`util::FIELD_HEIGHT`, compared as `h`
#   or `min_h` on the same rule). Comparing the padding as well would ask the
#   code for a number it deliberately does not spell.
# * `no-such-part` -- v3 declares a part this port does not render, so there is
#   nothing to measure. Each one names what is missing rather than waving at it.
COVERED_ELSEWHERE = {
    # `.menu`'s own `gap-1 p-1` never applies here: the only menu this port
    # renders is a dropdown's, and `.dropdown__menu` restates both (`gap-0.5`),
    # which is what the two `.dropdown__menu` rows compare.
    ('menu', '.menu', 'gap'): 'restated-by-dropdown-menu',
    ('menu', '.menu', 'p'): 'restated-by-dropdown-menu',
    # A v3 date picker pads a box (`p-1`) around a nested date input group and
    # its button; this port draws one field, so the trigger *is* the field and
    # its padding is the field's (compared as `.input`'s `px`).
    ('date-picker', '.date-picker__trigger', 'p'): 'trigger-is-the-field',
    ('date-range-picker', '.date-range-picker__trigger', 'p'): 'trigger-is-the-field',
    ('input', '.input', 'py'): 'drives-the-height',
    ('textarea', '.textarea', 'py'): 'drives-the-height',
    ('select', '.select__trigger', 'py'): 'drives-the-height',
    ('autocomplete', '.autocomplete__trigger', 'py'): 'drives-the-height',
    ('input-group', '.input-group__input', 'py'): 'drives-the-height',
    ('search-field', '.search-field__input', 'py'): 'drives-the-height',
    ('number-field', '.number-field__input', 'py'): 'drives-the-height',
    ('color-input-group', '.color-input-group__input', 'py'): 'drives-the-height',
    ('date-input-group', '.date-input-group__input', 'py'): 'drives-the-height',
    # Icon-only SVG chevron (`icons::CHEVRON_DOWN`): renders no text line box.
    ('calendar-year-picker', '.calendar-year-picker__trigger-indicator', 'leading'): 'icon-only',
    # `.input-group` owns the 12px field shell radius and suppresses inner corners via `.when(self.in_group.is_none(), ...)`.
    ('input-group', '.input-group__input', 'radius'): 'group-owns-radius',
}

CORE = 'crates/herogpui-core/src/enums.rs'
LAYOUT = 'crates/herogpui-theme/src/layout.rs'
SRC = 'crates/herogpui-components/src/'

def field_box_px_from(src, name):
    """The stock value a `util::FieldBox::resolved_*` resolver falls back to.

    The reader follows the resolver body in `util.rs`, not just the constants
    beside it: a height fallback must be the `FIELD_HEIGHT` constant (whose
    literal is then read) or its own `px(..)` literal, and the padding
    fallback must be the `unwrap_or(px(..))` inside `resolved_padding_x`.
    A commented-out, renamed, or foreign fallback stays unreadable instead of
    passing on an unrelated constant.
    """
    src = mask_comments(mask_literals(src))
    impl = re.search(r'impl FieldBox \{(.*?)\n\}', src, re.S)
    if not impl:
        return None
    body = impl.group(1)
    if 'resolved_height' in name:
        method = re.search(
            r'pub\(crate\) fn resolved_height\(&self\) -> Pixels \{(.*?)\n    \}',
            body, re.S)
        expr = method.group(1).strip() if method else ''
        if expr == 'self.height.unwrap_or(FIELD_HEIGHT)':
            height = re.search(r'FIELD_HEIGHT: Pixels = gpui::px\((\d+(?:\.\d*)?)\)', src)
            return float(height.group(1)) if height else None
        literal = re.fullmatch(
            r'self\.height\.unwrap_or\((?:gpui::)?px\((\d+(?:\.\d*)?)\)\)', expr)
        return float(literal.group(1)) if literal else None
    if 'resolved_padding_x' in name:
        method = re.search(
            r'pub\(crate\) fn resolved_padding_x\(&self\) -> Pixels \{(.*?)\n    \}',
            body, re.S)
        expr = method.group(1).strip() if method else ''
        literal = re.fullmatch(
            r'self\.padding_x\.unwrap_or\((?:gpui::)?px\((\d+(?:\.\d*)?)\)\)', expr)
        return float(literal.group(1)) if literal else None
    return None


def field_box_px(name):
    """`field_box_px_from` against the repository's `util.rs`."""
    return field_box_px_from(read_path(SRC + 'util.rs'), name)


def helper_px(name):
    """Resolve one of `util`'s radius helpers to pixels, by reading it.

    The helper names moved once already -- `control_radius` went from
    `radius_lg` to `radius_3xl` -- so this follows the source rather than
    restating the mapping here and going stale.
    """
    src = read_path(SRC + 'util.rs')
    body = re.search(
        r'pub fn ' + re.escape(name) + r'\(cx: &App\) -> Pixels \{(.*?)\n\}',
        src, re.S)
    if not body:
        return None
    nested = re.search(r'\(cx\.layout\(\)\.radius_(\w+)\(\) \+ gpui::px\(([\d.]+)\)\)\.min\(gpui::px\(([\d.]+)\)\)', body.group(1))
    if nested:
        step = RADIUS.get(nested.group(1))
        return min(step + float(nested.group(2)), float(nested.group(3))) if step is not None else None
    step = re.search(r'radius_(\w+)\(\)', body.group(1))
    if step:
        return RADIUS.get(step.group(1))
    if 'field_radius' in body.group(1):
        return RADIUS['field']
    return None


def field_value_leading_px(_name):
    """Desktop line-height returned by `util::field_value_metrics`."""
    src = read_path(SRC + 'util.rs')
    body = re.search(
        r'pub\(crate\) fn field_value_metrics\(window: &gpui::Window\)[\s\S]{0,400}?\}\s*else\s*\{([^}]*)\}',
        src,
    )
    if not body:
        return None
    m = re.search(r'\(FIELD_HEIGHT,\s*FIELD_TEXT,\s*(?:gpui::)?px\((\d+(?:\.\d*)?)\.\)\)', body.group(1))
    return float(m.group(1)) if m else None


def leading_for_px(text_px_str):
    """Resolve `util::leading_for` for a captured pixel size string (e.g. '12' or '14')."""
    src = read_path(SRC + 'util.rs')
    body = re.search(r'pub\(crate\) fn leading_for\(text_size: Pixels\)[\s\S]{0,600}?\n\}', src)
    if not body:
        return None
    target = '%.1f' % float(text_px_str)
    m = re.search(
        r'\(size\s*-\s*' + re.escape(target) + r'\)\.abs\(\)\s*<\s*f32::EPSILON\s*\{\s*Some\((?:gpui::)?px\((\d+(?:\.\d*)?)\.\)\)',
        body.group(0),
    )
    return float(m.group(1)) if m else None


# The two override forms a hoisted radius binding may take. `bound_radius_px`
# accepts exactly these: both keep the per-component `radius` override winning
# over the shared `util::*_radius` helper, which is the property the radius
# rows exist to prove. A bare `let r = crate::util::x_radius(cx);` is *not*
# accepted -- that is the un-overridden helper read the anchored rows reject.
_BOUND_RADIUS_INITS = (
    # `self.radius.unwrap_or_else(|| crate::util::x_radius(cx))`
    r'self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
    # `match self.radius { Some(r) => r, None => crate::util::x_radius(cx), }`
    r'match self\.radius \{\s*Some\((\w+)\) => \1\s*,\s*'
    r'None => crate::util::(\w+_radius)\(cx\)\s*,?\s*\}',
)


def _let_initialiser(src, name):
    """The initialiser of the single `let <name> = ...;` statement in `src`.

    `None` when the binding is absent or declared more than once: a reader that
    silently picked the first of two bindings would be guessing which one the
    `.rounded(..)` call meant. The statement ends at the first `;` outside any
    bracket, so a `match` arm list is followed rather than truncated.
    """
    starts = [m.end() for m in
              re.finditer(r'\blet\s+' + re.escape(name) + r'\s*=\s*', src)]
    if len(starts) != 1:
        return None
    depth = 0
    for index in range(starts[0], len(src)):
        char = src[index]
        if char in '({[':
            depth += 1
        elif char in ')}]':
            depth -= 1
            if depth < 0:
                return None
        elif char == ';' and depth == 0:
            return src[starts[0]:index]
    return None


def bound_radius_px(path):
    """A transform that follows a hoisted radius binding to its helper.

    Skeleton and Link hoist the resolved radius into a local so the shimmer
    band and the focus ring can share the same value, then style with
    `.rounded(<binding>)`. The helper name is therefore one step away from the
    call. This follows that single step -- `let <binding> = <override form>;`
    in the same file, where the captured group is the binding the row's regex
    read out of the `.rounded(..)` call -- and resolves the helper it names.

    The step is deliberately one deep and deliberately narrow: only the two
    override forms in `_BOUND_RADIUS_INITS` resolve, so a binding that drops
    the override, names a helper indirectly, or is declared twice stays
    unreadable rather than passing on a guess.
    """

    def read(binding):
        src = mask_comments(mask_literals(read_path(path)))
        init = _let_initialiser(src, binding)
        if init is None:
            return None
        init = ' '.join(init.split())
        for pattern in _BOUND_RADIUS_INITS:
            match = re.fullmatch(pattern, init)
            if match:
                return helper_px(match.groups()[-1])
        return None

    return read


def size_md_metrics(src, owner, count):
    """Read only the owning production `metrics` method's direct Md arm."""
    src = mask_literals(strip_cfg_test(src))
    owners = list(rust_blocks_after(src, 'impl ' + owner + ' '))
    if len(owners) != 1:
        return None
    methods = list(rust_blocks_after(owners[0], 'fn metrics(self)'))
    if len(methods) != 1:
        return None
    body = methods[0].strip()
    header = re.match(r'match\s+self\s*\{', body)
    if not header or _balanced_block_end(body, header.end() - 1) != len(body):
        return None
    arm = re.search(r'\bSelf::Md\s*=>\s*\(([^()]*(?:px\([^()]*\)[^()]*)*)\)\s*,', body)
    if not arm or _brace_depth_at(body, header.end(), arm.start()) != 0:
        return None
    value = r'px\((\d+(?:\.\d*)?)\)'
    match = re.fullmatch(r'\s*' + r'\s*,\s*'.join([value] * count) + r'\s*', arm.group(1))
    return tuple(float(group) for group in match.groups()) if match else None


def tabs_md_metrics(src):
    """The `Md` `(height, padding_x, text)` from `TabsSize::metrics`."""
    return size_md_metrics(src, 'TabsSize', 3)


def radio_md_metrics(src):
    """The `Md` `(control, dot, text, gap)` from `RadioSize::metrics`."""
    return size_md_metrics(src, 'RadioSize', 4)


def checkbox_md_metrics(src):
    """The `Md` `(control, indicator, text)` pair from `CheckboxSize::metrics`.

    The `Sm` arm must not satisfy it: the audit's default is the pinned `Md`.
    """
    return size_md_metrics(src, 'CheckboxSize', 3)


def supporting_text_indent_from(src, owner):
    """Description and error must both use the owning control's size metrics."""
    src = mask_literals(strip_cfg_test(src))
    renders = list(rust_blocks_after(src, 'impl RenderOnce for ' + owner + ' '))
    if len(renders) != 1:
        return None
    body = renders[0]
    if owner == 'Checkbox':
        metrics = checkbox_md_metrics(src)
        binding = r'let\s+\(box_px,\s*icon_px,\s*text\)\s*=\s*self\.size\.metrics\(\);'
        indent = r'box_px\s*\+\s*px\(([\d.]+)\)'
    elif owner == 'RadioGroup':
        metrics = radio_md_metrics(src)
        binding = r'let\s+\(circle,\s*dot,\s*text,\s*gap\)\s*=\s*self\.size\.metrics\(\);'
        indent = r'circle\s*\+\s*gap'
    else:
        return None
    if owner == 'Checkbox' and 'let (box_px, icon_px, mark) = self.mark_metrics();' in body:
        if not metrics or checkbox_checkmark_canvas_from(src) is None:
            return None
        match = re.search(r'if let Some\(description\) = message\.or\(self\.description\) \{[^;]*?'
                          r'\.pl\(' + indent + r'\)[^;]*?\.child\(crate::field::Description::new\(description\)\)', body)
        return metrics[0] + float(match[1]) if match else None
    if not metrics or not re.search(binding, body):
        return None
    values = []
    for part in ['Description', 'ErrorMessage']:
        match = re.search(r'\.pl\(' + indent + r'\)\s*(?:\.when\(row_disabled, \|el\| \{\s*el\.opacity\([^()]+\)\s*\}\)\s*)?\.child\(crate::field::' + part + r'::new', body)
        if not match:
            return None
        values.append(metrics[0] + (float(match.group(1)) if owner == 'Checkbox' else metrics[3]))
    return values[0] if values[0] == values[1] else None


def input_grouped_padding_from(src):
    """Input's grouped exposed-edge padding (the NumberField default too)."""
    match = re.search(
        r'let padding_x = self\.group_padding_x\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\);',
        mask_comments(mask_literals(src)))
    return float(match.group(1)) if match else None


def pagination_summary_text(_body):
    src = mask_comments(strip_cfg_test(read_path(SRC + 'pagination.rs')))
    body = re.search(r'\.children\(self\.summary\.map\(\|text\| \{([\s\S]*?)\n            \}\)\)', src)
    if not body or not re.search(r'\.text_size\(cell_text\)', body.group(1)):
        return None
    if not re.search(r'let cell_text = self\.size\.text_size\(\);', src):
        return None
    core = mask_comments(strip_cfg_test(read_path(CORE)))
    block = re.search(r'pub fn text_size\(self\)[\s\S]*?match self \{([\s\S]*?)\n        \}', core)
    value = re.search(r'Size::Md => gpui::px\(([\d.]+)\)', block.group(1)) if block else None
    return float(value.group(1)) if value else None


def accordion_body_metric(property):
    source = mask_comments(strip_cfg_test(read_path(SRC + 'accordion.rs')))
    for opening in re.finditer(r'gpui::div\(\)', mask_literals(source)):
        value = None
        owns_body = False
        for name, args in builder_chain_methods(source, opening.end()):
            if name == 'child' and args.strip() == 'item.content':
                owns_body = True
            if name == property:
                number = re.fullmatch(r'px\(([\d.]+)\)', args.strip())
                value = float(number.group(1)) if number else None
        if owns_body:
            return value
    return None


def fraction_leading(text_px):
    """A unitless `leading-[f]` resolves against the rule's own text size.

    The badge rows capture the fraction the port renders; each pattern's
    `px(...)` anchor already pins the text size that multiplies it, so the
    helper applies that size instead of comparing the bare multiplier.
    """
    return lambda fraction: text_px * float(fraction)


def press_scale(name):
    """`anim::PRESSED_SCALE_*` -> its f32, as a percentage, read from the
    constant itself.

    v3 spells a press scale as plain CSS (`transform: scale(0.95)`), the port
    as a named constant, so this follows the constant rather than restating
    0.95 here and going stale when a scale is retuned. The percentage matches
    `measure`'s scale unit, where the half-pixel tolerance is one point.
    """
    src = read_path(SRC + 'anim.rs')
    m = re.search(r'pub const ' + re.escape(name) + r': f32 = ([\d.]+);', src)
    return float(m.group(1)) * 100.0 if m else None


def relative_pct(fraction):
    """`gpui::relative(f)` -> its percentage, to compare with `h-<n>/<m>`.

    v3 sizes a toolbar's separator as a fraction of the bar; the port spells
    the same thing as a relative length, so the two meet in percent.
    """
    return float(fraction) * 100.0


def SIZE_XL(name):
    """`SizeXl` variant -> pixels, matching `SizeXl::swatch_px`.

    Read out of the enum rather than restated, since that is the mapping under
    test: a shared 16/20/24/32/40 scale matched neither of v3's two sheets.
    """
    src = read_path(CORE)
    body = re.search(r'pub fn swatch_px\(self\) -> gpui::Pixels \{([\s\S]*?)\n    \}', src)
    if not body:
        return None
    m = re.search(r'SizeXl::' + re.escape(name) + r'(?: \| SizeXl::\w+)? => gpui::px\(([0-9.]+)\)',
                  body.group(1))
    return float(m.group(1)) if m else None


def swatch_picker_default(field):
    """`ColorSwatchPicker::new`'s default `size` / `shape`, read from the
    constructor literal.

    The item's box, border and radius are `match`es computed from that default
    pair, so the `__item` readers below resolve the mapping instead of
    restating 32/2/16 here; a default that moves takes the readers with it.
    """
    return swatch_picker_default_from(read_path(SRC + 'color_picker.rs'), field)


def swatch_picker_default_from(source, field):
    constructors = [body for impl in rust_blocks_after(source, 'impl ColorSwatchPicker ')
                    for body in rust_blocks_after(impl, 'pub fn new(')]
    if len(constructors) != 1:
        return None
    literal = re.fullmatch(r'\s*Self\s*\{(.*)\}\s*', constructors[0], re.S)
    if not literal:
        return None
    enum = {'size': 'SizeXl', 'shape': 'SwatchShape'}[field]
    pattern = r'(?m)^\s*' + field + r':\s*' + enum + r'::(\w+),'
    matches = [match[1] for match in re.finditer(pattern, literal[1])
               if _brace_depth_at(literal[1], 0, match.start()) == 0]
    return matches[0] if len(matches) == 1 else None


def swatch_picker_size(_group):
    """The item box: `item_edge` is `swatch_px()` at the constructor default."""
    return SIZE_XL(swatch_picker_default('size') or '')


def swatch_picker_border(_group):
    """The item border: v3 pins `border-2` on `.color-swatch-picker__item`,
    and the port maps the width per size. Read the arm the default size picks,
    merging arms (`Sm | Md`) included."""
    src = read_path(SRC + 'color_picker.rs')
    block = re.search(r'let border_width = match self\.size \{([\s\S]*?)\n        \};', src)
    size = swatch_picker_default('size')
    if not block or not size:
        return None
    for arm in re.finditer(r'([\s\S]*?)=> px\(([\d.]+)\)', block.group(1)):
        keys = re.findall(r'SizeXl::(\w+)', arm.group(1))
        if size in keys:
            return float(arm.group(2))
    return None


def swatch_picker_radius(_group):
    """The item radius: v3 pins `rounded-2xl` (16) on `.color-swatch-picker__item`,
    and the port maps the radius per shape and then per size. Walk both matches
    from the constructor's default pair."""
    src = read_path(SRC + 'color_picker.rs')
    block = re.search(r'let item_radius = match self\.shape \{([\s\S]*?)\n        \};', src)
    shape = swatch_picker_default('shape')
    size = swatch_picker_default('size')
    if not block or not shape or not size:
        return None
    arm = re.search(r'SwatchShape::' + re.escape(shape)
                    + r' => match self\.size \{(.*?)\n            \}',
                    block.group(1), re.S)
    if not arm:
        return None
    for piece in re.finditer(r'([\s\S]*?)=> px\(([\d.]+)\)', arm.group(1)):
        if size in re.findall(r'SizeXl::(\w+)', piece.group(1)):
            return float(piece.group(2))
    return None


# `.input-group__prefix` / `__suffix` are `px-3` on the slot itself, so the
# inset is the `addon_slot` wrapper's padding in `InputGroup::render`, which
# frames text addons and bare icons alike.
INPUT_GROUP_SLOT_PX = (
    r"let addon_slot = \|el: AnyElement, name: &'static str\|[\s\S]{0,1200}?"
    r'\.justify_center\(\)\s*\.px\(px\((\d+(?:\.\d*)?)\.\)\)\s*'
    r'\.text_color\(colors\.field\.placeholder\)')

CALENDAR_HEADER_PX = (
    r'pub\(crate\) fn panel_header\([^{}]*\) -> gpui::Div \{\s*(?:use gpui::[^;]+;\s*)?'
    r'let row = div\(\)\s*\.flex\(\)\s*\.items_center\(\)\s*\.justify_between\(\)'
    r'\s*\.w_full\(\)\s*\.px\(px\((\d+(?:\.\d*)?)\.\)\);')

# (css file, rule selector, metric, our label, our file, regex, transform)
#
# The regex must capture our value in group 1, or the transform turns the match
# into one. `None` means "parse group 1 as a float".
CHECKS = [
    ('close-button', '.close-button', 'w', 'CloseButton width',
     SRC + 'close_button.rs',
     r'let \(box_size, icon_size\) = \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('close-button', '.close-button', 'radius', 'CloseButton -> util::_radius',
     SRC + 'close_button.rs',
     # Anchored on the hoisted declaration, like the toggle-button row: the
     # press-scale radius multiplies the resolved value, and a bare helper
     # read must not satisfy this.
     r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
     helper_px),
    ('checkbox', '.checkbox__indicator', 'size', 'Checkbox tick size',
     SRC + 'checkbox.rs', 'checkbox_md_indicator', None),
    ('color-area', '.color-area', 'radius', 'ColorArea -> util::_radius',
     SRC + 'color_picker.rs',
     r'`\.color-area` is `rounded-2xl`[\s\S]{0,120}?util::(\w+_radius)', helper_px),
    ('color-area', '.color-area__thumb', 'size', 'ColorArea thumb',
     SRC + 'color_picker.rs',
     r'const COLOR_AREA_THUMB_IDLE_PX:\s*f32\s*=\s*(\d+(?:\.\d*)?)', None),
    ('color-area', '.color-area__thumb', 'border', 'ColorArea thumb border',
     SRC + 'color_picker.rs',
     r'`\.color-area__thumb` is `border: 3px solid white`[\s\S]{0,100}?'
     r'\.border\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('button-group', '.button-group__separator', 'radius', 'ButtonGroup separator -> util::_radius',
     SRC + 'button_group.rs',
     r'let separator_radius = util::(\w+_radius)', helper_px),
    ('calendar', '.calendar__header', 'px', 'Calendar header px',
     SRC + 'calendar_view.rs', CALENDAR_HEADER_PX, None),
    ('accordion', '.accordion__body-inner', 'px', 'Accordion body px',
     SRC + 'accordion.rs',
     r'px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert', '.alert__indicator', 'p', 'Alert indicator padding',
     SRC + 'alert.rs', 'alert_indicator_padding', None),
    ('textfield', '.textfield', 'gap', 'textfield field column gap',
     SRC + 'input.rs',
     r'let mut el = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('search-field', '.search-field', 'gap', 'search-field field column gap',
     SRC + 'input.rs',
     r'let mut el = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('number-field', '.number-field', 'gap', 'number-field field column gap',
     SRC + 'number_field.rs',
     r'let mut el = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('time-field', '.time-field', 'gap', 'time-field field column gap',
     SRC + 'date_picker.rs',
     r'let mut el = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('select', '.select', 'gap', 'select field column gap',
     SRC + 'select.rs',
     r'let mut wrapper = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-picker', '.date-picker', 'gap', 'date-picker field column gap',
     SRC + 'date_picker.rs',
     r'let mut wrapper = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('tag-group', '.tag-group', 'gap', 'tag-group field column gap',
     SRC + 'tag_group.rs',
     r'let mut root = div\(\)\.relative\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('tag-group', '.tag-group__list', 'gap', 'TagGroup list gap',
     SRC + 'tag_group.rs',
     r'let mut list = div\(\)\.relative\(\)\.flex\(\)\.flex_row\(\)\.flex_wrap\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('separator', '.separator--vertical', 'min_h', 'Separator vertical minimum',
     SRC + 'separator.rs',
     r'`\.separator--vertical` is `min-h-2`[\s\S]{0,200}?\.min_h\(gpui::px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('separator', '.separator', 'radius', 'Separator -> util::_radius',
     SRC + 'separator.rs',
     r'let radius = crate::util::(\w+_radius)\(cx\)', helper_px),
    # Anchored on the declaration that builds the half-length mark, so a
    # reader follows the construction rather than a character window.
    # v3 declares a heading's leading through the `text-base` pair rather than
    # a `leading-*` utility, so a port that sets only the size inherits
    # whatever the host shell says -- 20px in this repository's gallery, four
    # short. `Drawer` and `AlertDialog` always had the pair; `Modal` and
    # `Switch` did not, and nothing compared them.
    ('modal', '.modal__heading', 'leading', 'Modal heading leading', SRC + 'modal.rs',
     r'`\.modal__heading` is `text-base`[\s\S]{0,400}?'
     r'\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('label', '.label', 'leading', 'Switch label -> shared .label leading', SRC + 'switch.rs',
     r'The label is the shared `Label` part, `\.label` = `text-sm[\s\S]{0,400}?'
     r'\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # Meter's track, read off the ProgressBar the component delegates to.
    ('meter', '.meter .meter__track', 'h', 'Meter md track', SRC + 'progress.rs',
     r'let \(h, radius\) = match self\.size \{[\s\S]{0,300}?'
     r'Size::Md => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('meter', '.meter .meter__track', 'radius', 'Meter md radius', SRC + 'progress.rs',
     r'Size::Md => \(px\(8\.\), crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('meter', '.meter--sm .meter__track', 'h', 'Meter sm track', SRC + 'progress.rs',
     r'let \(h, radius\) = match self\.size \{[\s\S]{0,300}?'
     r'Size::Sm => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('meter', '.meter--sm .meter__track', 'radius', 'Meter sm radius', SRC + 'progress.rs',
     r'Size::Sm => \(px\(4\.\), crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('meter', '.meter--lg .meter__track', 'h', 'Meter lg track', SRC + 'progress.rs',
     r'let \(h, radius\) = match self\.size \{[\s\S]{0,300}?'
     r'Size::Lg => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('meter', '.meter--lg .meter__track', 'radius', 'Meter lg radius', SRC + 'progress.rs',
     r'Size::Lg => \(px\(12\.\), crate::util::(\w+_radius)\(cx\)\)', helper_px),
    # ColorSlider's thumb, and the thickness of its horizontal track. The
    # track's own corner is deliberately not compared: v3 leaves the
    # horizontal track `rounded-none` and rounds the two overhanging caps
    # `rounded-*-2xl`, which CSS then clamps to half the 20px cross size. The
    # port spells the clamped 10 directly, so the declared numbers differ
    # while the drawn corner does not.
    ('color-slider',
     '.color-slider[data-orientation="horizontal"] .color-slider__track', 'h',
     'ColorSlider track thickness', SRC + 'color_picker.rs',
     r'let track_h = px\((\d+(?:\.\d*)?)\.\)', None),
    ('color-slider', '.color-slider__thumb', 'radius', 'ColorSlider thumb radius',
     SRC + 'color_picker.rs',
     r'`\.color-slider__thumb` is `size-4`\.[\s\S]{0,120}?'
     r'\.rounded\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('color-slider', '.color-slider__thumb', 'border', 'ColorSlider thumb border',
     SRC + 'color_picker.rs',
     r'`\.color-slider__thumb` is `size-4`\.[\s\S]{0,180}?'
     r'\.border\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # `.color-area` is `w-full max-w-56`: the square never grows past 224.
    ('color-area', '.color-area', 'max_w', 'ColorArea maximum width',
     SRC + 'color_picker.rs',
     r'width: px\((\d+(?:\.\d*)?)\.\),\s*\n\s*height: px\(\d+(?:\.\d*)?\.\),', None),
    # `.calendar` and `.range-calendar` are both `w-63 max-w-63`, so the width
    # the port pins is also its ceiling.
    ('calendar', '.calendar', 'max_w', 'Calendar maximum width', SRC + 'calendar.rs',
     r'pub const CALENDAR_WIDTH: gpui::Pixels = px\((\d+(?:\.\d*)?)\.\)', None),
    ('range-calendar', '.range-calendar', 'max_w', 'RangeCalendar maximum width',
     SRC + 'calendar.rs',
     r'pub const CALENDAR_WIDTH: gpui::Pixels = px\((\d+(?:\.\d*)?)\.\)', None),
    # `.textarea`'s `min-height: 38px` floor, which `rows` raises.
    ('textarea', '.textarea', 'min_h', 'TextArea minimum height', SRC + 'input.rs',
     r'let multiline_h = self\.min_h\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # The stepper glyph inside a NumberField button.
    ('number-field', '[data-slot="number-field-decrement-button-icon"]', 'size',
     'NumberField stepper icon', SRC + 'number_field.rs',
     r'\.size\(crate::util::(FIELD_ICON)\)', lambda _: 16.0),
    ('toolbar', '.toolbar .separator--vertical', 'h_pct',
     'Toolbar vertical divider length', SRC + 'separator.rs',
     r'"toolbar-separator-mark"[\s\S]{0,500}?Orientation::Vertical =>'
     r'[\s\S]{0,260}?\.h\(gpui::relative\((\d(?:\.\d*)?)\)\)',
     relative_pct),
    ('toolbar', '.toolbar .separator--horizontal', 'w_pct',
     'Toolbar horizontal divider length', SRC + 'separator.rs',
     r'"toolbar-separator-mark"[\s\S]{0,300}?Orientation::Horizontal =>'
     r'[\s\S]{0,260}?\.w\(gpui::relative\((\d(?:\.\d*)?)\)\)',
     relative_pct),
    ('toolbar', '.toolbar--attached', 'p', 'Toolbar attached padding',
     SRC + 'toolbar.rs',
     r'`\.toolbar--attached` is `p-1 rounded-3xl bg-surface shadow-overlay`\.'
     r'[\s\S]{0,240}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('toolbar', '.toolbar--attached', 'radius', 'Toolbar attached -> util::_radius',
     SRC + 'toolbar.rs',
     r'`p-1 rounded-3xl bg-surface shadow-overlay`[\s\S]{0,240}?'
     r'\.rounded\(crate::util::(\w+_radius)', helper_px),
    ('tooltip', '.tooltip', 'p', 'Tooltip padding',
     SRC + 'tooltip.rs',
     r'fn build_tooltip_surface[\s\S]*?`\.tooltip` is `p-2` all round[\s\S]{0,160}?\.p\(spec\.padding\)'
     r'[\s\S]*?impl Render for SeparateTooltipView[\s\S]*?build_tooltip_surface\([\s\S]{0,400}?padding:\s*self\.padding'
     r'[\s\S]*?let tip_padding = theme_padding\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);'
     r'[\s\S]*?build_tooltip_surface\([\s\S]{0,400}?padding:\s*tip_padding'
     r'[\s\S]*?if using_external_presenter[\s\S]*?if phase != util::OverlayPhase::Closed[\s\S]*?build_tooltip_surface\([\s\S]{0,400}?padding:\s*tip_padding',
     None),
    ('switch-group', '.switch-group', 'gap', 'SwitchGroup gap',
     SRC + 'switch.rs',
     r'gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\.child', None),
    ('spinner', '.spinner--sm', 'size', 'Spinner Sm',
     SRC + 'spinner.rs',
     r'SpinnerSize::Sm => px\((\d+(?:\.\d*)?)\)', None),
    ('spinner', '.spinner--lg', 'size', 'Spinner Lg',
     SRC + 'spinner.rs',
     r'SpinnerSize::Lg => px\((\d+(?:\.\d*)?)\)', None),
    ('spinner', '.spinner--xl', 'size', 'Spinner Xl',
     SRC + 'spinner.rs',
     r'SpinnerSize::Xl => px\((\d+(?:\.\d*)?)\)', None),
    ('table', '.table__column-resizer', 'px', 'Table resizer grab margin',
     SRC + 'table.rs',
     r'8px grab margin either side[\s\S]{0,80}?\.right\(px\(-(\d+(?:\.\d*)?)\.\)\)', None),
    ('toggle-button', '.toggle-button', 'text', 'ToggleButton Md text',
     SRC + 'toggle_button.rs',
     r'Size::Sm \| Size::Md => \(px\((\d+(?:\.\d*)?)\.\), px\(20\.\)\)', None),
    # The Rust readers below anchor on the quoted upstream selector comment
    # (or the owning `let` declaration) and stay inside that Rust statement:
    # `[^;{]*?` cannot cross a `;` or open a `{`, so an edited comment line
    # cannot push the span into a neighbouring builder chain -- it fails the
    # statement instead.
    ('calendar-year-picker', '.calendar-year-picker__trigger', 'gap', 'Year trigger gap',
     SRC + 'calendar.rs',
     r'`\.calendar-year-picker__trigger` is `gap-1 rounded-lg`[^;{]*?'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar-year-picker', '.calendar-year-picker__trigger', 'radius', 'Year trigger -> util::_radius',
     SRC + 'calendar.rs',
     r'`gap-1 rounded-lg`[^;{]*?\.rounded\(crate::util::(\w+_radius)', helper_px),
    ('calendar-year-picker', '.calendar-year-picker__trigger-heading', 'text', 'Year heading text',
     SRC + 'calendar.rs',
     r'let heading = \|text: String[\s\S]{0,400}?let label = gpui::div\(\)[\s\S]{0,120}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar', '.calendar__heading', 'text', 'Calendar heading text',
     SRC + 'calendar.rs',
     r'let heading = \|text: String[\s\S]{0,400}?let label = gpui::div\(\)[\s\S]{0,120}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('checkbox', '.checkbox__content', 'gap', 'Checkbox content gap',
     SRC + 'checkbox.rs',
     r'`\.checkbox__content` is `gap-3`\.[\s\S]{0,60}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('accordion', '.accordion__trigger', 'text', 'Accordion trigger text',
     SRC + 'accordion.rs',
     r'px\(px\(16\.\)\)[\s\S]{0,300}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('avatar', '.avatar--sm', 'size', 'Avatar Sm box',
     SRC + 'avatar.rs',
     r'herogpui_core::Size::Sm => px\((\d+(?:\.\d*)?)\.\)', None),
    ('avatar', '.avatar--lg', 'size', 'Avatar Lg box',
     SRC + 'avatar.rs',
     r'herogpui_core::Size::Lg => px\((\d+(?:\.\d*)?)\.\)', None),
    ('avatar', '.avatar', 'size', 'Avatar Md box',
     SRC + 'avatar.rs',
     r'herogpui_core::Size::Md => px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge--sm', 'min_w', 'Badge Sm box (square)',
     SRC + 'badge.rs',
     r'Size::Sm => \(\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge--lg', 'min_w', 'Badge Lg box (square)',
     SRC + 'badge.rs',
     r'Size::Lg => \(\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge', 'min_w', 'Badge Md box (square)',
     SRC + 'badge.rs',
     r'Size::Md => \(\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--sm', 'text', 'Chip Sm text',
     SRC + 'chip.rs',
     r'Size::Sm => \(px\(4\.\), px\(0\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--md', 'text', 'Chip Md text (again)',
     SRC + 'chip.rs',
     r'Size::Md => \(px\(8\.\), px\(2\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('alert', '.alert__title', 'text', 'Alert title text',
     SRC + 'alert.rs',
     r'\.text_size\(px\((\d+(?:\.\d*)?)\.\)\) // `\.alert__title` is `text-sm',
     None),
    ('toggle-button', '.toggle-button', 'px', 'ToggleButton Md px',
     SRC + 'toggle_button.rs',
     r'Size::Md => \(px\(36\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button', '.toggle-button--sm', 'px', 'ToggleButton Sm px',
     SRC + 'toggle_button.rs',
     r'Size::Sm => \(px\(32\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button', '.toggle-button--sm', 'gap', 'ToggleButton Sm gap',
     SRC + 'toggle_button.rs',
     r'Size::Sm => \(px\(32\.\), px\(12\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button', '.toggle-button--sm', 'text', 'ToggleButton Sm text',
     SRC + 'toggle_button.rs',
     r'Size::Sm \| Size::Md => \(px\((\d+(?:\.\d*)?)\.\), px\(20\.\)\)', None),
    ('toggle-button', '.toggle-button--lg', 'px', 'ToggleButton Lg px',
     SRC + 'toggle_button.rs',
     r'Size::Lg => \(px\(40\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button', '.toggle-button', 'gap', 'ToggleButton Md gap',
     SRC + 'toggle_button.rs',
     r'Size::Md => \(px\(36\.\), px\(16\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button', '.toggle-button', 'radius', 'ToggleButton -> util::_radius',
     SRC + 'toggle_button.rs',
     r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
     helper_px),
    ('toggle-button', '.toggle-button--icon-only', 'w', 'ToggleButton icon-only box',
     SRC + 'toggle_button.rs',
     r'Size::Md => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('textarea', '.textarea', 'px', 'TextArea px -> Input',
     SRC + 'input.rs',
     r'None => f\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('toast', '.toast__title', 'text', 'Toast title text',
     SRC + 'toast.rs',
     r'`\.toast__title` is `text-sm leading-5 font-medium`\.[\s\S]{0,60}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('toast', '.toast__description', 'text', 'Toast description text',
     SRC + 'toast.rs',
     r'`\.toast__description` is `text-sm text-muted`\.[\s\S]{0,60}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('toast', '.toast__close-button', 'size', 'Toast close button',
     SRC + 'toast.rs',
     r'`\.toast__close-button` is `absolute -end-1 -top-1 size-5`[\s\S]{0,800}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-picker', '.date-picker__popover', 'p', 'DatePicker popover padding',
     SRC + 'date_picker.rs',
     r'are `p-3`\.[\s\S]{0,60}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-range-picker', '.date-range-picker__popover', 'p', 'DateRangePicker popover padding',
     SRC + 'date_picker.rs',
     r'are `p-3`\.[\s\S]{0,60}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('color-picker', '.color-picker__popover', 'min_w', 'ColorPicker popover min width',
     SRC + 'color_picker.rs',
     r'\.min_w\(px\(([\d.]+)\)\)(?:\s*\.\w+\(px\([\d.]+\)\))*\s*\.id\(element_id::scoped\(&self\.id, "panel"\)\)', None),
    ('color-picker', '.color-picker__popover', 'px', 'ColorPicker popover px',
     SRC + 'color_picker.rs',
     r'\.px\(px\(([\d.]+)\)\)(?:\s*\.\w+\(px\([\d.]+\)\))*\s*\.id\(element_id::scoped\(&self\.id, "panel"\)\)', None),
    ('color-picker', '.color-picker__popover', 'gap', 'ColorPicker popover gap',
     SRC + 'color_picker.rs',
     r'\.gap\(px\(([\d.]+)\)\)(?:\s*\.\w+\(px\([\d.]+\)\))*\s*\.id\(element_id::scoped\(&self\.id, "panel"\)\)', None),
    ('color-picker', '.color-picker__popover', 'radius', 'ColorPicker popover radius',
     SRC + 'color_picker.rs',
     r'let popover_radius = layout\.capped\(layout\.radius_lg\(\) \* (\d+(?:\.\d*)?)\)',
     lambda multiplier: min(32.0, RADIUS_BASE * float(multiplier))),
    ('input-otp', '.input-otp__slot-value', 'text', 'InputOTP digit text',
     SRC + 'input_otp.rs',
     r'`\.input-otp__slot-value` is `text-lg[\s\S]{0,800}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-otp', '.input-otp__caret', 'w', 'InputOTP caret width',
     SRC + 'input_otp.rs',
     r'`\.input-otp__caret` is `h-4[\s\S]{0,500}?\.w\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-otp', '.input-otp__caret', 'h', 'InputOTP caret height',
     SRC + 'input_otp.rs',
     r'`\.input-otp__caret` is `h-4[\s\S]{0,500}?\.h\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-otp', '.input-otp__caret', 'radius', 'InputOTP caret -> util::_radius',
     SRC + 'input_otp.rs',
     r'`\.input-otp__caret` is `h-4[\s\S]{0,650}?\.rounded\(crate::util::(\w+_radius)', helper_px),
    ('input-otp', '.input-otp__slot', 'radius', 'InputOTP slot -> field_radius',
     SRC + 'util.rs',
     r'pub fn (field_radius)', helper_px),
    ('input-otp', '.input-otp__group', 'gap', 'InputOTP slot gap',
     SRC + 'input_otp.rs',
     r'let \(cell_w, cell_h, text, slot_gap\) = \(px\(38\.\), px\(40\.\), px\(14\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('search-field', '.search-field__clear-button', 'size', 'Clear button box',
     SRC + 'input.rs',
     r'let clear_box = px\((\d+(?:\.\d*)?)\.\)', None),
    ('range-calendar', '.range-calendar', 'w', 'RangeCalendar width',
     SRC + 'range_calendar.rs',
     r'crate::calendar::(CALENDAR_WIDTH)', lambda _: 252.0),
    ('range-calendar', '.range-calendar__heading', 'text', 'RangeCalendar heading text',
     SRC + 'range_calendar.rs',
     r'let heading = \|text: String,[^{]*\{\s*let heading_name = text\.clone\(\);\s*let label = div\(\)[^;]*?\.text_size\(px\(([\d.]+)\)\)', None),
    ('table', '.table__cell', 'text', 'Table cell text',
     SRC + 'table.rs',
     r'let mut table = gpui::div\([\s\S]{0,240}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('card', '.card', 'p', 'Card padding',
     SRC + 'card.rs',
     r'the card is the padded box[\s\S]{0,320}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('card', '.card', 'gap', 'Card gap',
     SRC + 'card.rs',
     r'the card is the padded box[\s\S]{0,280}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('card', '.card', 'radius', 'Card root -> util::_radius',
     SRC + 'card.rs',
     r'the card is the padded box[\s\S]{0,400}?\.rounded\(\s*self\.radius\s*'
     r'\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
     helper_px),
    ('card', '.card__content', 'gap', 'Card content gap',
     SRC + 'card.rs',
     r'`\.card__content` is[\s\S]{0,360}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('card', '.card__title', 'text', 'Card title text',
     SRC + 'card.rs',
     r'`\.card__title` is `text-sm leading-6 font-medium text-foreground`'
     r'[\s\S]{0,200}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('card', '.card__title', 'leading', 'Card title leading',
     SRC + 'card.rs',
     r'`\.card__title` is `text-sm leading-6 font-medium text-foreground`'
     r'[\s\S]{0,200}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('card', '.card__description', 'text', 'Card description text',
     SRC + 'card.rs',
     r'`\.card__description` is `text-sm leading-5 text-muted`'
     r'[\s\S]{0,200}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('card', '.card__description', 'leading', 'Card description leading',
     SRC + 'card.rs',
     r'`\.card__description` is `text-sm leading-5 text-muted`'
     r'[\s\S]{0,200}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('switch', '.switch__content', 'text', 'Switch content text',
     SRC + 'switch.rs',
     r'let mut el = gpui::div\(\)[\s\S]{0,500}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('label', '.label', 'text', 'Switch label -> shared .label text',
     SRC + 'switch.rs',
     r'The label is the shared `Label` part, `\.label` = `text-sm[\s\S]{0,300}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('switch', '.switch__content', 'gap', 'Switch content gap',
     SRC + 'switch.rs',
     r'`\.switch__content` is `gap-3`[\s\S]{0,500}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('dropdown', '.dropdown__popover', 'min_w', 'Dropdown menu min width',
     SRC + 'dropdown.rs',
     r'\.min_w\(self\.panel_min_width\.unwrap_or\(if dropdown_composition\s*\{\s*px\(([0-9.]+)\)\.min\(viewport_width\)', None),
    ('dropdown', '.dropdown__menu', 'gap', 'Dropdown menu gap',
     SRC + 'dropdown.rs',
     r'\.gap\(self\.panel_gap\.unwrap_or\(px\(([0-9.]+)\)\)\)\s*\.p\(panel_padding\)', None),
    ('dropdown', '.dropdown__menu', 'p', 'Dropdown menu padding',
     SRC + 'dropdown.rs',
     'let panel_padding\\s*=\\s*self\\.panel_padding\\s*\\.unwrap_or\\(if dropdown_composition\\s*\\{\\s*px\\([0-9.]+\\)\\s*\\}\\s*else\\s*\\{\\s*px\\(([0-9.]+)\\)\\s*\\}\\)', None),
    ('dropdown', '.dropdown__popover [data-slot="dropdown-menu"]', 'p',
     'Dropdown contextual menu padding', SRC + 'dropdown.rs', None, None),
    ('color-swatch', '.color-swatch--xs', 'size', 'ColorSwatch Xs', CORE,
     r'SizeXl::Xs => gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('color-swatch', '.color-swatch--sm', 'size', 'ColorSwatch Sm', CORE,
     r'SizeXl::Sm => gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('color-swatch', '.color-swatch--lg', 'size', 'ColorSwatch Lg', CORE,
     r'SizeXl::Lg => gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('color-swatch', '.color-swatch--xl', 'size', 'ColorSwatch Xl', CORE,
     r'SizeXl::Xl => gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('calendar-year-picker', '.calendar-year-picker__year-grid', 'gap',
     'Year grid gap', SRC + 'calendar.rs',
     r'\.track_scroll\(&view\.scroll\.handle\)[^;]*?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar-year-picker', '.calendar-year-picker__year-grid', 'p',
     'Year grid padding', SRC + 'calendar.rs',
     r'\.absolute\(\)\s*\.inset_0\(\)\s*\.p\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.child\(grid\)', None),
    ('calendar-year-picker', '.calendar-year-picker__year-cell', 'h',
     'Year cell height', SRC + 'calendar.rs',
     r'`h-8 px-2\.5[\s\S]{0,120}?\.h\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar-year-picker', '.calendar-year-picker__year-cell', 'px',
     'Year cell px', SRC + 'calendar.rs',
     r'`h-8 px-2\.5[\s\S]{0,160}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar-year-picker', '.calendar-year-picker__year-cell', 'text',
     'Year cell text', SRC + 'calendar.rs',
     r'`h-8 px-2\.5[\s\S]{0,320}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('autocomplete', '.autocomplete__trigger', 'min_h', 'autocomplete height',
     SRC + 'autocomplete.rs',
     r'\.min_h\(util::(FIELD_HEIGHT)\)', lambda _: 36.0),
    ('search-field', '.search-field__group', 'h', 'search-field height',
     SRC + 'input.rs',
     'responsive:input_height', None),
    ('color-input-group', '.color-input-group', 'h', 'color-input-group height',
     SRC + 'color_picker.rs',
     r'\.h\((field_box\.resolved_height\(\))\)', field_box_px),
    ('autocomplete', '.autocomplete__trigger', 'radius', 'autocomplete radius -> field_radius',
     SRC + 'util.rs',
     r'pub fn (field_radius)', helper_px),
    ('search-field', '.search-field__group', 'radius', 'search-field radius -> field_radius',
     SRC + 'util.rs',
     r'pub fn (field_radius)', helper_px),
    ('color-input-group', '.color-input-group', 'radius', 'color-input-group radius -> field_radius',
     SRC + 'util.rs',
     r'pub fn (field_radius)', helper_px),
    ('date-input-group', '.date-input-group', 'radius', 'date-input-group radius -> field_radius',
     SRC + 'util.rs',
     r'pub fn (field_radius)', helper_px),
    ('select', '.select__trigger', 'radius', 'select radius -> field_radius',
     SRC + 'util.rs',
     r'pub fn (field_radius)', helper_px),
    ('autocomplete', '.autocomplete__trigger', 'text', '.autocomplete__trigger text -> FIELD_TEXT',
     SRC + 'autocomplete.rs',
     r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('autocomplete', '.autocomplete__value', 'text', '.autocomplete__value text -> FIELD_TEXT',
     SRC + 'autocomplete.rs',
     r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('select', '.select__trigger', 'text', '.select__trigger text -> FIELD_TEXT',
     SRC + 'select.rs',
     'responsive:select_text', None),
    ('select', '.select__value', 'text', '.select__value text -> FIELD_TEXT',
     SRC + 'select.rs',
     'responsive:value_text', None),
    ('color-input-group', '.color-input-group', 'text', '.color-input-group text -> FIELD_TEXT',
     SRC + 'color_picker.rs',
     r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('date-input-group', '.date-input-group', 'text', '.date-input-group text -> FIELD_TEXT',
     SRC + 'date_picker.rs',
     r'\.text_size\(crate::util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('search-field', '.search-field__input', 'px', '.search-field__input px -> Input',
     SRC + 'input.rs',
     r'None => f\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('color-input-group', '.color-input-group__input', 'px', '.color-input-group__input px -> Input',
     SRC + 'input.rs',
     r'None => f\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-input-group', '.date-input-group__input', 'px', '.date-input-group__input px -> Input',
     SRC + 'input.rs',
     r'None => f\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # NumberField calls `in_group(false, false)`, so its exposed-edge padding
    # is Input's grouped binding, not the standalone `None` arm.
    ('number-field', '.number-field__input', 'px', '.number-field__input px -> Input',
     SRC + 'input.rs', 'input_grouped_padding', None),
    ('search-field', '.search-field__search-icon', 'size', 'SearchField icon -> FIELD_ICON',
     SRC + 'input.rs',
     r'\.size\(crate::util::(FIELD_ICON)\)', lambda _: 16.0),
    ('search-field', '.search-field__search-icon', 'ms', 'SearchField icon inset -> Input px',
     SRC + 'input.rs',
     r'(?s)(?=.*None => f\.px\(px\((\d+(?:\.\d*)?)\.\)\))'
     r'(?=.*\.start_content\(match self\.search_icon)', None),
    ('color-input-group', '.color-input-group__prefix', 'ms',
     'ColorField prefix inset -> group px', SRC + 'color_picker.rs',
     # The chrome and hover-fade helpers take and return the same element, so
     # a swatch added after them is still a child of the padded box; only a
     # rebinding of `field` would move it out of that box.
     r'let mut field = div\(\)(?:(?!;)[\s\S])*?\.px\((field_box\.resolved_padding_x\(\))\)'
     r'(?:(?!let (?:mut )?field\b)[\s\S])*?field = field\.children\(prefix\)',
     field_box_px),
    ('date-input-group', '.date-input-group__prefix', 'ms',
     'DateField prefix inset -> group px', SRC + 'date_picker.rs',
     r'\.when\(!self\.bare, \|el\| \{(?:(?!\.when\(self\.bare)[\s\S])*?'
     r'el\.px\(self\.padding_x\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)\)', None),
    # --- Avatar, Alert, Accordion, the swatches ---------------------------
    ('avatar', '.avatar--sm', 'radius', 'Avatar Sm -> util::_radius', SRC + 'avatar.rs',
     r'if self\.small [\s\S]{0,40}?crate::util::(\w+_radius)', helper_px),
    ('avatar', '.avatar__fallback', 'text', 'Avatar fallback text', SRC + 'avatar.rs',
     'avatar_fallback_text_md', None),
    ('avatar', '.avatar--sm .avatar__fallback', 'text', 'Avatar Sm fallback text',
     SRC + 'avatar.rs', 'avatar_fallback_text_sm', None),
    ('avatar', '.avatar--lg .avatar__fallback', 'text', 'Avatar Lg fallback text',
     SRC + 'avatar.rs', 'avatar_fallback_text_lg', None),
    ('alert', '.alert__description', 'text', 'Alert description text', SRC + 'alert.rs',
     r'`\.alert__description` is `text-sm`\.[\s\S]{0,40}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('accordion', '.accordion__indicator', 'size', 'Accordion indicator', SRC + 'accordion.rs',
     r'`\.accordion__indicator` is one `size-4` down-chevron[\s\S]{0,700}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('color-swatch-picker', '.color-swatch-picker', 'gap', 'ColorSwatchPicker gap',
     SRC + 'color_picker.rs',
     r'let mut row = div\(\)[\s\S]{0,200}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-otp', '.input-otp__separator', 'w', 'InputOTP separator width',
     SRC + 'input_otp.rs',
     r'group separator every 3 cells[\s\S]{0,200}?\.w\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-otp', '.input-otp__separator', 'h', 'InputOTP separator height',
     SRC + 'input_otp.rs',
     r'group separator every 3 cells[\s\S]{0,240}?\.h\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-otp', '.input-otp__separator', 'radius', 'InputOTP separator -> util::_radius',
     SRC + 'input_otp.rs',
     r'group separator every 3 cells[\s\S]{0,300}?\.rounded\(crate::util::(\w+_radius)', helper_px),
    # --- The calendars ----------------------------------------------------
    # The two calendars are not the same component twice: the range one's nav
    # button is `rounded-xl` where the single one's is `rounded-2xl`.
    ('calendar', '.calendar__nav-button', 'size', 'Calendar nav button', SRC + 'calendar.rs',
     r'`size-6 rounded-2xl`\.[\s\S]{0,40}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar', '.calendar__nav-button', 'radius', 'Calendar nav -> util::_radius',
     SRC + 'calendar.rs',
     r'`size-6 rounded-2xl`[\s\S]{0,80}?\.rounded\(crate::util::(\w+_radius)', helper_px),
    ('calendar', '.calendar__nav-button-icon', 'size', 'Calendar nav icon', SRC + 'calendar.rs',
     r'`\.calendar__nav-button-icon` is `size-4`\.[\s\S]{0,40}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar', '.calendar__header-cell', 'text', 'Calendar header cell', SRC + 'calendar.rs',
     r'`\.calendar__header-cell` is `text-xs`\.[\s\S]{0,40}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar', '.calendar__cell', 'text', 'Calendar day cell text', SRC + 'calendar.rs',
     r'let mut circle = gpui::div\(\)[^;]*?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # `rounded-3xl` on a 36px box is clamped to a circle by any renderer, so
    # `rounded_full` is the same pixels -- the equality only holds because the
    # cell is smaller than twice the radius, which is why it is stated here.
    ('calendar', '.calendar__cell', 'radius', 'Calendar day cell (circle == 3xl at 36px)',
     SRC + 'calendar.rs',
     r'let mut circle = gpui::div\(\)[^;]*?\.rounded_(full)\(\)', lambda _: 24.0),
    ('calendar', '.calendar__cell-indicator', 'size', 'Calendar cell indicator',
     SRC + 'calendar.rs',
     r'smaller than any radius[\s\S]{0,120}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar', '.calendar', 'w', 'Calendar width', SRC + 'calendar.rs',
     r'CALENDAR_WIDTH: gpui::Pixels = px\((\d+(?:\.\d*)?)\.\)', None),
    ('range-calendar', '.range-calendar__nav-button', 'size', 'RangeCalendar nav button',
     SRC + 'range_calendar.rs',
     r'is `size-6 rounded-xl`[\s\S]{0,200}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('range-calendar', '.range-calendar__nav-button', 'radius',
     'RangeCalendar nav -> util::_radius', SRC + 'range_calendar.rs',
     r'`size-6 rounded-xl`[\s\S]{0,200}?\.rounded\(util::(\w+_radius)', helper_px),
    ('range-calendar', '.range-calendar__nav-button-icon', 'size', 'RangeCalendar nav icon',
     SRC + 'range_calendar.rs',
     r'`\.range-calendar__nav-button-icon` is `size-4`[^;{]*?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('range-calendar', '.range-calendar__header-cell', 'text', 'RangeCalendar header cell',
     SRC + 'range_calendar.rs',
     r'`\.range-calendar__header-cell` is `text-xs`\.[\s\S]{0,40}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # The range day cell is a seventh of the root: `.range-calendar` is
    # `w-63` -- the 252px the root row compares -- and its grid is seven
    # gap-free `1fr` columns, so the outer cell the track paints is 36px,
    # not the 38px a two-pixel gutter would suggest.
    ('range-calendar', '.range-calendar', 'w',
     'RangeCalendar: seven day cells fill the 252px root',
     SRC + 'range_calendar.rs',
     'range_calendar_grid_width', None),
    # The selected outer cell is `rounded-none bg-accent-soft` -- a square
    # that reads as one continuous run. The port rounds it per corner: caps
    # take `3xl` and row edges `lg` (the two rows below), while the interior
    # stays at the zero this row captures from the fallback arms, applied
    # through the corner setters.
    ('range-calendar',
     '.range-calendar__cell[data-selected="true"]:not([data-outside-month="true"])',
     'radius', 'RangeCalendar selected track interior stays square',
     SRC + 'range_calendar.rs',
     r'let left = if draw_start \{[\s\S]{0,160}?\} else if slot\.is_first\(\) \{'
     r'[\s\S]{0,120}?\} else \{\s*px\(([\d.]+)\.\)\s*\};[\s\S]{0,600}?'
     r'\.rounded_tl\(left\)\s*\n\s*\.rounded_bl\(left\)\s*\n\s*'
     r'\.rounded_tr\(right\)\s*\n\s*\.rounded_br\(right\)',
     None),
    # A cap rounds its own side with `3xl` (`rounded-ss-3xl rounded-es-3xl`
    # for a start, the mirrored pair for an end) over the square fill.
    ('range-calendar',
     '.range-calendar__cell[data-selection-start="true"]:not([data-outside-month="true"])',
     'radius', 'RangeCalendar cap corner -> 3xl', SRC + 'range_calendar.rs',
     r'\n            let cap_radius = util::(control_radius)\(cx\);', helper_px),
    # A selected row edge rounds off with `lg`, so a run crossing a week
    # boundary reads as one shape.
    ('range-calendar',
     '.range-calendar__cell[data-selected="true"]:is(td:first-child > *, [aria-disabled] + td > *)',
     'radius', 'RangeCalendar row edge -> lg', SRC + 'range_calendar.rs',
     r'\n            let edge_radius = util::(key_radius)\(cx\);', helper_px),
    # The cap pill: `.range-calendar__cell-button` is `rounded-3xl`, which on
    # a 36px box clamps to the circle `rounded_full` draws -- the same pixels
    # as the single calendar's cell, for the same reason.
    ('range-calendar', '.range-calendar__cell-button', 'radius',
     'RangeCalendar cap (circle == 3xl at 36px)', SRC + 'range_calendar.rs',
     r'if draw_start \|\| draw_end \{[^;]*?\.rounded_(full)\(\)', lambda _: 24.0),
    # The pinned `.calendar__nav-button:active` is a bare
    # `transform: scale(0.95)` on the same 24px box -- `anim::pressed` with
    # no background, whose scale is the constant named here, read from
    # `anim` itself. Both calendars press at 0.95.
    ('calendar', '.calendar__nav-button[data-pressed]', 'scale',
     'Calendar nav press scale', SRC + 'calendar.rs',
     r'let state_for_nav = self\.state\.clone\(\);[\s\S]*?'
     r'scale: crate::anim::(PRESSED_SCALE_\w+),', press_scale),
    ('range-calendar', '.range-calendar__nav-button[data-pressed]', 'scale',
     'RangeCalendar nav press scale', SRC + 'range_calendar.rs',
     r'let state_for_nav = self\.state\.clone\(\);[\s\S]*?'
     r'scale: crate::anim::(PRESSED_SCALE_\w+),', press_scale),
    # --- Tabs, Table, Pagination -----------------------------------------
    ('tabs', '.tabs__list', 'p', 'Tabs list padding', SRC + 'tabs.rs',
     r'list = list[\s\S]{0,40}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('tabs', '.tabs__tab', 'h', 'Tabs tab height', SRC + 'tabs.rs',
     'tabs_md_height', None),
    ('tabs', '.tabs__tab', 'px', 'Tabs tab px', SRC + 'tabs.rs',
     'tabs_md_px', None),
    ('tabs', '.tabs__tab', 'text', 'Tabs tab text', SRC + 'tabs.rs',
     'tabs_md_text', None),
    ('tabs', '.tabs__tab', 'radius', 'Tabs tab -> util::_radius', SRC + 'tabs.rs',
     r'\.map\(\|tab\| self\.align\.apply\(tab\)\)\s*\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('tabs', '.tabs__panel', 'p', 'Tabs panel padding', SRC + 'tabs.rs',
     r'`\.tabs__panel` is `w-full p-2`[\s\S]{0,240}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('tabs', '.tabs__list-container', 'radius', 'Tabs list container radius',
     SRC + 'tabs.rs',
     r'let container_radius = layout\.radius_lg\(\) \* (\d+(?:\.\d*)?);',
     lambda factor: 8.0 * float(factor)),
    ('tabs', '.tabs__list[data-orientation="vertical"]', 'gap',
     'Tabs vertical list gap', SRC + 'tabs.rs',
     r'list = list\.flex_col\(\)\.items_start\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('tabs', '.tabs__list[data-orientation="vertical"] .tabs__tab', 'min_w',
     'Tabs vertical tab minimum width', SRC + 'tabs.rs',
     r'never narrows below 80px[\s\S]{0,120}?VERTICAL_TAB_MIN_WIDTH: gpui::Pixels = px\((\d+(?:\.\d*)?)\.\)',
     None),
    ('tabs', '.tabs__panel[data-orientation="horizontal"]', 'mt',
     'Tabs horizontal panel margin', SRC + 'tabs.rs',
     r'\.when\(!vertical, \|panel\| panel\.mt\(px\((\d+(?:\.\d*)?)\.\)\)\)', None),
    ('tabs', '.tabs__panel[data-orientation="vertical"]', 'ms',
     'Tabs vertical panel margin', SRC + 'tabs.rs',
     r'\.when\(vertical, \|panel\| panel\.ml\(px\((\d+(?:\.\d*)?)\.\)\)\)', None),
    ('table', '.table__column', 'px', 'Table header px', SRC + 'table.rs',
     r'`\.table__column` is `px-4 py-2\.5 text-xs`\.[\s\S]{0,40}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__column', 'py', 'Table header py', SRC + 'table.rs',
     r'`\.table__column` is[\s\S]{0,80}?\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__column', 'text', 'Table header text', SRC + 'table.rs',
     r'`\.table__column` is[\s\S]{0,120}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__cell', 'px', 'Table cell px', SRC + 'table.rs',
     r'`\.table__cell` is `px-4 py-3`\.[\s\S]{0,40}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__cell', 'py', 'Table cell py', SRC + 'table.rs',
     r'`\.table__cell` is[\s\S]{0,80}?\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__content', 'text', 'Table text', SRC + 'table.rs',
     r'let mut table = gpui::div\([\s\S]{0,240}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__column-resizer', 'h', 'Table resizer line height', SRC + 'table.rs',
     r'\.w\(px\(1\.\)\)[\s\S]{0,40}?\.h\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__column-resizer', 'radius', 'Table resizer -> util::_radius',
     SRC + 'table.rs',
     r'\.h\(px\(16\.\)\)[\s\S]{0,40}?\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('table', '.table__load-more-content', 'gap', 'Table load-more gap', SRC + 'table.rs',
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)[\s\S]{0,40}?\.w_full\(\)[\s\S]{0,40}?//', None),
    ('table', '.table__load-more-content', 'py', 'Table load-more py', SRC + 'table.rs',
     r'`\.table__load-more-content` is `gap-2 py-2`[\s\S]{0,160}?\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('pagination', '.pagination__content', 'gap', 'Pagination row gap',
     SRC + 'pagination.rs',
     r'let mut row = gpui::div\(\)\s*\.flex\(\)\s*\.items_center\(\)\s*\.gap\(px\(([\d.]+)\)\)', None),
    ('pagination', '.pagination__link', 'size', 'Pagination cell Md', SRC + 'pagination.rs',
     r'Size::Md => px\((\d+(?:\.\d*)?)\.\)', None),
    ('pagination', '.pagination__link--nav', 'gap', 'Pagination nav gap',
     SRC + 'pagination.rs',
     r'`w-auto gap-1\.5 px-2\.5`[\s\S]{0,220}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('pagination', '.pagination__link--nav', 'px', 'Pagination nav px',
     SRC + 'pagination.rs',
     r'let nav_padding = match self\.size \{[\s\S]{0,120}?Size::Md => px\((\d+(?:\.\d*)?)\.\)', None),
    # --- Chip -------------------------------------------------------------
    ('chip', '.chip', 'px', 'Chip Md px', SRC + 'chip.rs',
     r'Size::Md => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip', 'py', 'Chip Md py', SRC + 'chip.rs',
     r'Size::Md => \(px\(8\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip', 'text', 'Chip Md text', SRC + 'chip.rs',
     r'Size::Md => \(px\(8\.\), px\(2\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--sm', 'px', 'Chip Sm px', SRC + 'chip.rs',
     r'Size::Sm => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--sm', 'py', 'Chip Sm py', SRC + 'chip.rs',
     r'Size::Sm => \(px\(4\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--lg', 'px', 'Chip Lg px', SRC + 'chip.rs',
     r'Size::Lg => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--lg', 'py', 'Chip Lg py', SRC + 'chip.rs',
     r'Size::Lg => \(px\(12\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--lg', 'text', 'Chip Lg text', SRC + 'chip.rs',
     r'Size::Lg => \(px\(12\.\), px\(4\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip__label', 'px', 'Chip label px', SRC + 'chip.rs',
     r'"chip-label"[\s\S]{0,60}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # The base `.chip` rule is `text-xs leading-5`. Compiled Tailwind 4
    # lowers `leading-5` to `--tw-leading: var(--leading-5)` and lowers every
    # `text-*` utility to `line-height: var(--tw-leading, <its pair>)`, so
    # the size rules' restated `text-xs`/`text-sm` keep the base 20px line at
    # every size instead of resetting it -- and the port sets 20 for each.
    ('chip', '.chip', 'leading', 'Chip base leading-5 (all sizes)', SRC + 'chip.rs',
     r'Size::Md => \(px\(8\.\), px\(2\.\), px\(12\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--sm', 'leading', 'Chip Sm leading', SRC + 'chip.rs',
     r'Size::Sm => \(px\(4\.\), px\(0\.\), px\(12\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--md', 'leading', 'Chip Md leading', SRC + 'chip.rs',
     r'Size::Md => \(px\(8\.\), px\(2\.\), px\(12\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('chip', '.chip--lg', 'leading', 'Chip Lg leading', SRC + 'chip.rs',
     r'Size::Lg => \(px\(12\.\), px\(4\.\), px\(14\.\), px\((\d+(?:\.\d*)?)\.\)', None),

    # --- The field groups -------------------------------------------------
    # Every v3 field is one height (`h-9`) and one radius (`rounded-field`); the
    # number field's steppers are `w-10` slots inside that box.
    ('number-field', '.number-field__group', 'h', 'NumberField group height',
     SRC + 'number_field.rs', r'let h = field_box\.(resolved_height)\(\);', field_box_px),
    ('number-field', '.number-field__decrement-button', 'w', 'NumberField stepper width',
     SRC + 'number_field.rs', r'let btn_px = px\((\d+(?:\.\d*)?)\.\)', None),
    ('number-field', '.number-field__group', 'text', 'NumberField group text',
     SRC + 'number_field.rs', r'\.text_size\(crate::util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('input-group', '.input-group', 'min_h', 'InputGroup height', SRC + 'input_group.rs',
     r'\.min_h\(explicit_height\.unwrap_or\(util::(FIELD_HEIGHT)\)\)', lambda _: 36.0),
    ('input-group', '.input-group', 'text', 'InputGroup text', SRC + 'input_group.rs',
     r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('input-group', '.input-group__prefix', 'px', 'InputGroup addon slot px',
     SRC + 'input_group.rs', INPUT_GROUP_SLOT_PX, None),
    ('input-group', '.input-group__input', 'px', 'Input px', SRC + 'input.rs',
     r'None => f\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # --- Badge and Tag ----------------------------------------------------
    # Both are padding-driven boxes with a radius *step* per size, not pills:
    # `rounded_full` on a 32px badge is not `rounded-2xl`, and a tag has no
    # height of its own at all.
    ('badge', '.badge', 'min_h', 'Badge Md box', SRC + 'badge.rs',
     r'Size::Md => \(\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge--sm', 'min_h', 'Badge Sm box', SRC + 'badge.rs',
     r'Size::Sm => \(\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge--lg', 'min_h', 'Badge Lg box', SRC + 'badge.rs',
     r'Size::Lg => \(\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge', 'text', 'Badge Md text', SRC + 'badge.rs',
     r'Size::Md => \(\s*px\(28\.\),\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge--lg', 'text', 'Badge Lg text', SRC + 'badge.rs',
     r'Size::Lg => \(\s*px\(32\.\),\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('badge', '.badge', 'radius', 'Badge Md -> util::_radius', SRC + 'badge.rs',
     r'Size::Md => \(\s*px\(28\.\),\s*px\(12\.\),\s*crate::util::(\w+_radius)', helper_px),
    ('badge', '.badge--sm', 'radius', 'Badge Sm -> util::_radius', SRC + 'badge.rs',
     r'Size::Sm => \(\s*px\(16\.\),\s*px\(10\.\),\s*crate::util::(\w+_radius)', helper_px),
    ('badge', '.badge--lg', 'radius', 'Badge Lg -> util::_radius', SRC + 'badge.rs',
     r'Size::Lg => \(\s*px\(32\.\),\s*px\(14\.\),\s*crate::util::(\w+_radius)', helper_px),
    ('badge', '.badge', 'gap', 'Badge gap', SRC + 'badge.rs',
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)[\s\S]{0,20}?\.rounded\(radius\)', None),
    ('badge', '.badge__label', 'px', 'Badge label px', SRC + 'badge.rs',
     r'"badge-label"[\s\S]{0,60}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # `leading-[1.34]` / `leading-[1.43]` are unitless multipliers of each
    # size's own text size; the CSS side resolves them the same way (see
    # `measure`), and `fraction_leading` applies the size the pattern pins.
    ('badge', '.badge', 'leading', 'Badge Md leading', SRC + 'badge.rs',
     r'Size::Md => \(\s*px\(\d+(?:\.\d*)?\.\),\s*px\(12\.\),\s*crate::util::\w+_radius\(cx\),\s*'
     r'DefiniteLength::Fraction\((\d+(?:\.\d*)?)\)',
     fraction_leading(12.0)),
    ('badge', '.badge--sm', 'leading', 'Badge Sm leading', SRC + 'badge.rs',
     r'Size::Sm => \(\s*px\(\d+(?:\.\d*)?\.\),\s*px\(10\.\),\s*crate::util::\w+_radius\(cx\),\s*'
     r'DefiniteLength::Fraction\((\d+(?:\.\d*)?)\)',
     fraction_leading(10.0)),
    ('badge', '.badge--lg', 'leading', 'Badge Lg leading', SRC + 'badge.rs',
     r'Size::Lg => \(\s*px\(\d+(?:\.\d*)?\.\),\s*px\(14\.\),\s*crate::util::\w+_radius\(cx\),\s*'
     r'DefiniteLength::Fraction\((\d+(?:\.\d*)?)\)',
     fraction_leading(14.0)),
    ('tag', '.tag', 'gap', 'Tag gap', SRC + 'tag_group.rs',
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)[\s\S]{0,20}?\.px\(pad_x\)', None),
    ('tag', '.tag--sm', 'px', 'Tag Sm px', SRC + 'tag_group.rs',
     r'Size::Sm => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag--sm', 'py', 'Tag Sm py', SRC + 'tag_group.rs',
     r'Size::Sm => \(px\(8\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag--sm', 'text', 'Tag Sm text', SRC + 'tag_group.rs',
     r'Size::Sm => \(px\(8\.\), px\(2\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag', 'px', 'Tag Md (base .tag) px', SRC + 'tag_group.rs',
     r'Size::Md => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag', 'py', 'Tag Md (base .tag) py', SRC + 'tag_group.rs',
     r'Size::Md => \(px\(8\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag', 'text', 'Tag Md (base .tag) text', SRC + 'tag_group.rs',
     r'Size::Md => \(px\(8\.\), px\(4\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag--lg', 'px', 'Tag Lg px', SRC + 'tag_group.rs',
     r'Size::Lg => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag--lg', 'py', 'Tag Lg py', SRC + 'tag_group.rs',
     r'Size::Lg => \(px\(10\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag--lg', 'text', 'Tag Lg text', SRC + 'tag_group.rs',
     r'Size::Lg => \(px\(10\.\), px\(6\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('tag', '.tag--sm', 'leading', 'Tag Sm leading', SRC + 'tag_group.rs',
     'tag_leading_Sm', None),
    ('tag', '.tag', 'leading', 'Tag Md (base .tag) leading', SRC + 'tag_group.rs',
     'tag_leading_Md', None),
    ('tag', '.tag--lg', 'leading', 'Tag Lg leading', SRC + 'tag_group.rs',
     'tag_leading_Lg', None),
    ('tag', '.tag', 'radius', 'Tag Sm/Md -> util::_radius', SRC + 'tag_group.rs',
     r'Size::Sm \| Size::Md => crate::util::(\w+_radius)', helper_px),
    ('tag', '.tag--lg', 'radius', 'Tag Lg -> util::_radius', SRC + 'tag_group.rs',
     r'Size::Lg => crate::util::(\w+_radius)', helper_px),
    ('tag', '.tag__remove-button', 'size', 'Tag remove button', SRC + 'tag_group.rs',
     r'let mut remove_visual = div\(\)\s*\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # --- The three dialogs ------------------------------------------------
    # v3's dialog is one padded box with unpadded parts, and the spacing between
    # them comes from `+` rules rather than a gap. This port had a padded header,
    # a padded body and a padded footer with a separator between them -- a shape
    # v3 does not have -- so every number here was wrong at once.
    ('modal', '.modal__dialog', 'p', 'Modal dialog p-6', SRC + 'modal.rs',
     r'let panel = gpui::div\(\)\s*\.relative\(\)[\s\S]*?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('modal', '.modal__header', 'gap', 'Modal header gap-3', SRC + 'modal.rs',
     r'let header = if self\.title[\s\S]*?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('modal', '.modal__heading', 'text', 'Modal heading text-base', SRC + 'modal.rs',
     r'let header = if self\.title[\s\S]*?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('modal', '.modal__body', 'text', 'Modal body text-sm', SRC + 'modal.rs',
     r'\.id\(element_id::scoped\(&self\.id, "body"\)\)[\s\S]*?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('modal', '.modal__body', 'leading', 'Modal body leading-[1.43]', SRC + 'modal.rs',
     r'\.id\(element_id::scoped\(&self\.id, "body"\)\)[\s\S]{0,400}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('modal', '.modal__footer', 'gap', 'Modal footer gap-2', SRC + 'modal.rs',
     r'v3\'s sheet[\s\S]*?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert-dialog', '.alert-dialog__dialog', 'p', 'AlertDialog dialog p-6',
     SRC + 'alert_dialog.rs',
     r'\.min_h\(panel_max_h\)\s*\n\s*\}\)\s*\n\s*\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert-dialog', '.alert-dialog__header', 'gap', 'AlertDialog header gap-3',
     SRC + 'alert_dialog.rs',
     r'let mut header = div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert-dialog', '.alert-dialog__heading', 'text', 'AlertDialog heading text-base',
     SRC + 'alert_dialog.rs',
     r'header\s*\.child\(\s*\n\s*div\(\)\s*\n\s*\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert-dialog', '.alert-dialog__icon', 'size', 'AlertDialog icon size-10',
     SRC + 'alert_dialog.rs',
     r'\.flex_shrink_0\(\)\s*\n\s*\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert-dialog', '.alert-dialog__icon', 'radius', 'AlertDialog icon rounded-3xl',
     SRC + 'alert_dialog.rs',
     r'\.size\(px\(40\.\)\)\s*\n\s*\.rounded\(util::(\w+_radius)\(cx\)\)', helper_px),
    ('alert-dialog', '.alert-dialog__footer', 'gap', 'AlertDialog footer gap-2',
     SRC + 'alert_dialog.rs',
     r'\.justify_end\(\)\s*\n\s*\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\s*\n\s*//', None),
    ('breadcrumbs', '.breadcrumbs__link', 'text', 'Breadcrumbs link text-sm',
     SRC + 'breadcrumbs.rs',
     r'let text_size = self\.text_size\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('breadcrumbs', '.breadcrumbs', 'gap', 'Breadcrumbs root gap-1.5',
     SRC + 'breadcrumbs.rs',
     r'gpui::div\(\)\s*\.flex\(\)\s*\.items_center\(\)\s*\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.children\(crumbs\)', None),
    ('breadcrumbs', '.breadcrumbs__item', 'gap', 'Breadcrumbs item gap-1',
     SRC + 'breadcrumbs.rs',
     r'\.justify_center\(\)\s*\n\s*\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('breadcrumbs', '.breadcrumbs__separator', 'size', 'Breadcrumbs separator size-3',
     SRC + 'breadcrumbs.rs',
     r'breadcrumbs__separator` is `size-3[\s\S]{0,600}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('drawer', '.drawer__dialog', 'p', 'Drawer dialog p-6', SRC + 'drawer.rs',
     r'let mut panel = gpui::div\(\)[\s\S]*?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('drawer', '.drawer__header', 'gap', 'Drawer header gap-3', SRC + 'drawer.rs',
     r'let mut header = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('drawer', '.drawer__heading', 'text', 'Drawer heading text-base', SRC + 'drawer.rs',
     r'header = header\.child\([\s\S]*?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('drawer', '.drawer__body', 'text', 'Drawer body text-sm', SRC + 'drawer.rs',
     r'\.when\(has_header, \|b\| b\.mt\(px\(8\.\)\)\)\s*\n\s*\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('drawer', '.drawer__body', 'leading', 'Drawer body leading-[1.43]', SRC + 'drawer.rs',
     r'\.drawer__header \+ \.drawer__body[\s\S]{0,200}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('drawer', '.drawer__footer', 'gap', 'Drawer footer gap-2', SRC + 'drawer.rs',
     r'not in v3\'s sheet[\s\S]*?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # --- Button, the whole size scale -------------------------------------
    # The radius reaches the button through `group_radius`, which is what lets a
    # grouped member round only its outer corners.
    ('button', '.button', 'radius', 'Button -> util::_radius', SRC + 'button.rs',
     r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| util::(\w+_radius)\(cx\)\);',
     helper_px),
    ('button', '.button', 'h', 'Size::control_height Md', CORE,
     r'Control height[\s\S]*?Size::Md => gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('button', '.button--sm', 'h', 'Size::control_height Sm', CORE,
     r'Control height[\s\S]*?Size::Sm => gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('button', '.button--lg', 'h', 'Size::control_height Lg', CORE,
     r'Control height[\s\S]*?Size::Lg => gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('button', '.button', 'px', 'button_metrics px Md', SRC + 'button.rs',
     r'padding_x: match size[\s\S]*?Size::Md \| Size::Lg => gpui::px\((\d+(?:\.\d*)?)\.\)',
     None),
    ('button', '.button--sm', 'px', 'button_metrics px Sm', SRC + 'button.rs',
     r'padding_x: match size \{\s*Size::Sm => gpui::px\((\d+(?:\.\d*)?)\.\)', None),
    ('button', '.button--lg', 'px', 'button_metrics px Lg', SRC + 'button.rs',
     r'padding_x: match size[\s\S]*?Size::Md \| Size::Lg => gpui::px\((\d+(?:\.\d*)?)\.\)',
     None),
    ('button', '.button', 'text', 'button_metrics text Md', SRC + 'button.rs',
     r'fn button_metrics[\s\S]*?Size::Sm \| Size::Md => \(gpui::px\((\d+(?:\.\d*)?)\.\)',
     None),
    ('button', '.button--sm', 'text', 'button_metrics text Sm', SRC + 'button.rs',
     r'fn button_metrics[\s\S]*?Size::Sm \| Size::Md => \(gpui::px\((\d+(?:\.\d*)?)\.\)',
     None),
    ('button', '.button--lg', 'text', 'button_metrics text Lg', SRC + 'button.rs',
     r'fn button_metrics[\s\S]*?Size::Lg => \(gpui::px\((\d+(?:\.\d*)?)\.\)', None),
    ('button', '.button', 'gap', 'button_metrics gap Md', SRC + 'button.rs',
     r'gap: gpui::px\((\d+(?:\.\d*)?)\.\),\s*\}', None),
    ('button', '.button--sm', 'gap', 'button_metrics gap Sm', SRC + 'button.rs',
     r'gap: gpui::px\((\d+(?:\.\d*)?)\.\),\s*\}', None),
    ('button', '.button--lg', 'gap', 'button_metrics gap Lg', SRC + 'button.rs',
     r'gap: gpui::px\((\d+(?:\.\d*)?)\.\),\s*\}', None),
    # `.button` is `w-fit` with no `min-w-*`: a v3 button hugs its label. Ours
    # used to force 64/80/96px, which made every short label sit in a wide pill.
    ('button', '.button', 'min_w', 'Button min_w (none)', SRC + 'button.rs',
     r'el\.px\(metrics\.padding_x\)\.gap\(metrics\.gap\)',
     lambda _: 0.0),
    ('button', '.button--icon-only', 'w', 'Size::icon_control_size Md', CORE,
     r'Control height[\s\S]*?Size::Md => gpui::px\((\d+(?:\.\d*)?)\)', None),

    # --- Fields -----------------------------------------------------------
    # The field box passes its resolved radius to the shared chrome.
    ('input', '.input', 'radius', 'util::field_radius', SRC + 'input.rs',
     r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
     helper_px),
    ('input', '.input', 'text', 'util::FIELD_TEXT', SRC + 'util.rs',
     r'pub const FIELD_TEXT: Pixels = gpui::px\((\d+(?:\.\d*)?)\)', None),
    ('date-input-group', '.date-input-group', 'h', 'util::FIELD_HEIGHT',
     SRC + 'util.rs',
     r'pub const FIELD_HEIGHT: Pixels = gpui::px\((\d+(?:\.\d*)?)\)', None),

    # --- Everything else --------------------------------------------------
    ('spinner', '.spinner', 'size', 'SpinnerSize::Md', SRC + 'spinner.rs',
     r'SpinnerSize::Md => px\((\d+(?:\.\d*)?)\)', None),
    ('avatar', '.avatar', 'size', 'Avatar default size', SRC + 'avatar.rs',
     r'size_px: px\((\d+(?:\.\d*)?)\)', None),
    ('avatar', '.avatar', 'radius', 'Avatar Md/Lg -> util::_radius', SRC + 'avatar.rs',
     r'if self\.small \{[\s\S]{0,120}?\} else \{[\s\S]{0,40}?crate::util::(\w+_radius)',
     helper_px),
    ('close-button', '.close-button', 'h', 'CloseButton box', SRC + 'close_button.rs',
     r'let \(box_size, icon_size\) = \(px\((\d+(?:\.\d*)?)\)', None),
    ('kbd', '.kbd', 'h', 'Kbd height', SRC + 'kbd.rs',
     r'let \(h, text\) = \(px\((\d+(?:\.\d*)?)\)', None),
    ('kbd', '.kbd', 'text', 'Kbd text', SRC + 'kbd.rs',
     r'let \(h, text\) = \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)',
     None),
    # `text-sm` also pairs a 20px leading, which the port must set explicitly
    # (gpui's phi default would round 14 x 1.618 to 23).
    ('kbd', '.kbd', 'leading', 'Kbd text-sm line height', SRC + 'kbd.rs',
     r'\.text_size\(text\)\s*\n\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),

    # --- Typography -------------------------------------------------------
    # Each type's (size, leading) pair lives in `TypographyType::metrics`;
    # the two rows per type read the same arm's first and second `px`.
    ('typography', '.typography--h1', 'text', 'Typography h1 size', SRC + 'typography.rs',
     r'Self::H1 => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h1', 'leading', 'Typography h1 leading', SRC + 'typography.rs',
     r'Self::H1 => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h2', 'text', 'Typography h2 size', SRC + 'typography.rs',
     r'Self::H2 => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h2', 'leading', 'Typography h2 leading', SRC + 'typography.rs',
     r'Self::H2 => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h3', 'text', 'Typography h3 size', SRC + 'typography.rs',
     r'Self::H3 => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h3', 'leading', 'Typography h3 leading', SRC + 'typography.rs',
     r'Self::H3 => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h4', 'text', 'Typography h4 size', SRC + 'typography.rs',
     r'Self::H4 => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h4', 'leading', 'Typography h4 leading', SRC + 'typography.rs',
     r'Self::H4 => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h5', 'text', 'Typography h5 size', SRC + 'typography.rs',
     r'Self::H5 => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h5', 'leading', 'Typography h5 leading', SRC + 'typography.rs',
     r'Self::H5 => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h6', 'text', 'Typography h6 size', SRC + 'typography.rs',
     r'Self::H6 => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--h6', 'leading', 'Typography h6 leading', SRC + 'typography.rs',
     r'Self::H6 => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--body', 'text', 'Typography body size', SRC + 'typography.rs',
     r'Self::Body => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--body', 'leading', 'Typography body leading', SRC + 'typography.rs',
     r'Self::Body => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--body-sm', 'text', 'Typography body-sm size', SRC + 'typography.rs',
     r'Self::BodySm => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--body-sm', 'leading', 'Typography body-sm leading', SRC + 'typography.rs',
     r'Self::BodySm => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--body-xs', 'text', 'Typography body-xs size', SRC + 'typography.rs',
     r'Self::BodyXs => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--body-xs', 'leading', 'Typography body-xs leading', SRC + 'typography.rs',
     r'Self::BodyXs => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--code', 'text', 'Typography code size', SRC + 'typography.rs',
     r'Self::Code => \(px\((\d+(?:\.\d*)?)\)', None),
    ('typography', '.typography--code', 'leading', 'Typography code leading', SRC + 'typography.rs',
     r'Self::Code => \(px\(\d+(?:\.\d*)?\), px\((\d+(?:\.\d*)?)\)', None),
    # The code chip's own box, anchored on the `is_mono` block that paints it.
    # Its radius resolves through the instance override, so the padding reads
    # the same resolved call it sits beside.
    ('typography', '.typography--code', 'px', 'Typography code px', SRC + 'typography.rs',
     r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::mark_radius\(cx\)\)\)'
     r'\s*\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('typography', '.typography--code', 'py', 'Typography code py', SRC + 'typography.rs',
     r'\.px\(px\(\d+(?:\.\d*)?\.\)\)\s*\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('typography', '.typography--code', 'radius', 'Typography code -> util::_radius', SRC + 'typography.rs',
     r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(mark_radius)\(cx\)\)',
     helper_px),
    # The base fill and the shimmer band share one hoisted radius, so the
    # helper is one `let` away from the `.rounded(..)` call: read the binding
    # here and let `bound_radius_px` follow it.
    ('skeleton', '.skeleton', 'radius', 'Skeleton -> util::_radius', SRC + 'skeleton.rs',
     r'\.rounded\((\w+_radius)\)', bound_radius_px(SRC + 'skeleton.rs')),
    # Anchor the menu metrics to the row's own construction chain. A fixed
    # window was outrun when the row gained a bounds-recording canvas.
    ('menu-item', '.menu-item', 'radius', 'Menu row -> util::_radius', SRC + 'dropdown.rs',
     '\\.px\\(row_padding_x\\)\\s*\\.rounded\\(crate::util::(\\w+_radius)\\(cx\\)\\)', helper_px),
    ('menu-item', '.menu-item', 'px', 'Menu row padding_x', SRC + 'dropdown.rs',
     'let row_padding_x\\s*=\\s*self\\.row_padding_x\\.unwrap_or\\(if dropdown_composition\\s*\\{\\s*px\\([0-9.]+\\)\\s*\\}\\s*else\\s*\\{\\s*px\\(([0-9.]+)\\)\\s*\\}\\)', None),
    ('dropdown', '.dropdown__popover [data-slot="menu-item"]', 'px',
     'Dropdown contextual menu row padding_x', SRC + 'dropdown.rs', None, None),
    ('toast', '.toast', 'px', 'Toast padding_x', SRC + 'toast.rs',
     r'let panel_padding_x = self\.t\.padding\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);', None),
    ('toast', '.toast', 'py', 'Toast padding_y', SRC + 'toast.rs',
     r'let panel_padding_y = self\.t\.padding\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);', None),
    ('tooltip', '.tooltip', 'text', 'Tooltip text', SRC + 'tooltip.rs',
     r'fn build_tooltip_surface[\s\S]*?\.text_size\(spec\.text_size\)'
     r'[\s\S]*?impl Render for SeparateTooltipView[\s\S]*?build_tooltip_surface\([\s\S]{0,400}?text_size:\s*self\.text_size'
     r'[\s\S]*?let tip_text_size = theme_text_size\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);'
     r'[\s\S]*?build_tooltip_surface\([\s\S]{0,400}?text_size:\s*tip_text_size'
     r'[\s\S]*?if using_external_presenter[\s\S]*?if phase != util::OverlayPhase::Closed[\s\S]*?build_tooltip_surface\([\s\S]{0,400}?text_size:\s*tip_text_size',
     None),
    ('chip', '.chip', 'radius', 'Chip -> util::_radius', SRC + 'chip.rs',
     r'let radius = self\.radius\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
     helper_px),
    # --- The sweep: the rest of the measurable geometry -------------------
    ('chip', '.chip', 'gap', 'Chip gap', SRC + 'chip.rs',
     '\\.gap\\(px\\((\\d+(?:\\.\\d*)?)\\)\\)', None),
    ('popover', '.popover__dialog', 'p', 'Popover padding', SRC + 'popover.rs',
     'let panel_padding_y = self\\.padding\\.or\\(theme_padding\\)\\.unwrap_or\\(px\\(16\\.\\)\\);'
     '\\s*let panel_padding_x = self\\.padding\\.or\\(theme_padding\\)\\.unwrap_or\\(px\\((\\d+(?:\\.\\d*)?)\\)\\);'
     '[\\s\\S]{0,1600}?\\.px\\(panel_padding_x\\)\\s*\\.py\\(panel_padding_y\\)', None),
    ('pagination', '.pagination', 'gap', 'Pagination root gap', SRC + 'pagination.rs',
     r'\.justify_between\(\)[\s\S]{0,40}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert', '.alert', 'gap', 'Alert gap', SRC + 'alert.rs',
     '\\.gap\\(px\\((\\d+(?:\\.\\d*)?)\\)\\)', None),
    ('alert', '.alert', 'px', 'Alert padding_x', SRC + 'alert.rs',
     '\\.px\\(px\\((\\d+(?:\\.\\d*)?)\\)\\)', None),
    ('alert', '.alert', 'py', 'Alert padding_y', SRC + 'alert.rs',
     '\\.py\\(px\\((\\d+(?:\\.\\d*)?)\\)\\)', None),
    ('alert', '.alert', 'radius', 'Alert -> util::_radius', SRC + 'alert.rs',
     r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
     helper_px),
    # Same hoist: the box and its focus ring round to one binding.
    ('link', '.link', 'radius', 'Link -> util::_radius', SRC + 'link.rs',
     r'\.rounded\((\w+_radius)\)', bound_radius_px(SRC + 'link.rs')),
    ('badge', '.badge', 'min_w', 'Badge min width Md', SRC + 'badge.rs',
     'Size::Md => \\(\\s*px\\((\\d+(?:\\.\\d*)?)\\)', None),
    ('kbd', '.kbd', 'px', 'Kbd padding_x', SRC + 'kbd.rs',
     '\\n            \\.px\\(px\\((\\d+(?:\\.\\d*)?)\\)\\)', None),
    ('fieldset', '.fieldset', 'gap', 'Fieldset gap', SRC + 'field.rs',
     '\\n            gap: px\\((\\d+(?:\\.\\d*)?)\\),', None),
    ('fieldset', '.fieldset__field-group', 'gap', 'Fieldset group gap', SRC + 'field.rs',
     r'impl FieldGroup \{[\s\S]{0,160}?gap: px\((\d+(?:\.\d*)?)\.\)', None),
    ('fieldset', '.fieldset__actions', 'pt', 'Fieldset actions pt', SRC + 'field.rs',
     r'`\.fieldset__actions` is `gap-2 pt-1`[\s\S]{0,120}?\.pt\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('checkbox', '.checkbox__control', 'size', 'Checkbox control', SRC + 'checkbox.rs',
     'checkbox_md_control', None),
    ('checkbox', '.checkbox__control', 'radius', 'Checkbox -> util::_radius', SRC + 'checkbox.rs',
     'checkbox_control_radius', None),
    # v3 sizes the checkmark slot itself (`size-2.5` inside the `size-3`
    # indicator), not the generic `& svg` (`size-full`); ours is the canvas
    # handed to `check_layer` inside the `size(icon_px)` mark box.
    ('checkbox', '[data-slot="checkbox-default-indicator--checkmark"]', 'size',
     'Checkbox checkmark canvas', SRC + 'checkbox.rs', 'checkbox_checkmark_canvas', None),
    ('radio', '.radio__control', 'size', 'Radio control', SRC + 'radio_group.rs',
     'radio_md_control', None),
    # Anchored on the resolved binding rather than the paint alone: the
    # control and its pressed box share it, and the selected dot's own
    # `key_radius` must not satisfy this. The span crosses the option loop's
    # prologue, hence the generous window.
    ('radio', '.radio__control', 'radius', 'Radio -> util::_radius', SRC + 'radio_group.rs',
     r'let control_radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);'
     r'[\s\S]{0,2600}?\.size\(circle\)\s+\.rounded\(control_radius\)',
     helper_px),
    ('radio', '.radio__content', 'gap', 'Radio row gap', SRC + 'radio_group.rs',
     'radio_md_gap', None),
    ('list-box-item', '.list-box-item', 'gap', 'ListBox row gap', SRC + 'list_box.rs',
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\s*'
     r'\.px\(self\.row_padding_x\.unwrap_or\(px\(8\.\)\)\)', None),
    # A row is `min_h(row_h)` on the plain path and a fixed height on the virtual
    # one, so the two arms of that `match` sit between the height and the padding.
    ('list-box-item', '.list-box-item', 'py', 'ListBox row padding_y', SRC + 'list_box.rs',
     r'None => el\.min_h\(row_h\),\s*\}\)\s*'
     r'\.py\(self\.row_padding_y\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)\)', None),
    # Anchored on the row, since the panel around it has a radius too.
    ('list-box-item', '.list-box-item', 'radius', 'ListBox row -> util::_radius', SRC + 'list_box.rs',
     r'\.py\(self\.row_padding_y\.unwrap_or\(px\(6\.\)\)\)\s*'
     r'\.rounded\(util::(\w+_radius)\(cx\)\)', helper_px),
    ('color-swatch', '.color-swatch', 'size', 'ColorSwatch default', SRC + 'color_picker.rs',
     'size: SizeXl::(\\w+),', SIZE_XL),
    ('card', '.card', 'gap', 'Card gap', SRC + 'card.rs',
     '\\.gap\\(px\\((\\d+(?:\\.\\d*)?)\\)\\)', None),
    ('toolbar', '.toolbar', 'gap', 'Toolbar default gap', SRC + 'toolbar.rs',
     r'let gap = self\.gap\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('toast', '.toast', 'gap_x', 'Toast horizontal gap', SRC + 'toast.rs',
     '\\.gap\\(px\\((\\d+(?:\\.\\d*)?)\\)\\)', None),
    ('tabs', '.tabs', 'gap', 'Tabs root gap', SRC + 'tabs.rs',
     r'let mut el = gpui::div\(\)[\s\S]{0,220}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('progress-bar', '.progress-bar__track', 'h', 'ProgressBar md track', SRC + 'progress.rs',
     r'let \(h, radius\) = match self\.size \{[\s\S]{0,300}?'
     r'Size::Md => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('progress-bar', '.progress-bar__track', 'radius', 'ProgressBar md radius',
     SRC + 'progress.rs',
     r'Size::Md => \(px\(8\.\), crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('progress-bar', '.progress-bar--sm .progress-bar__track', 'h',
     'ProgressBar sm track', SRC + 'progress.rs',
     r'let \(h, radius\) = match self\.size \{[\s\S]{0,300}?'
     r'Size::Sm => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('progress-bar', '.progress-bar--sm .progress-bar__track', 'radius',
     'ProgressBar sm radius', SRC + 'progress.rs',
     r'Size::Sm => \(px\(4\.\), crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('progress-bar', '.progress-bar--lg .progress-bar__track', 'h',
     'ProgressBar lg track', SRC + 'progress.rs',
     r'let \(h, radius\) = match self\.size \{[\s\S]{0,300}?'
     r'Size::Lg => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('progress-bar', '.progress-bar--lg .progress-bar__track', 'radius',
     'ProgressBar lg radius', SRC + 'progress.rs',
     r'Size::Lg => \(px\(12\.\), crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('progress-circle', '.progress-circle__track', 'size', 'ProgressCircle md',
     SRC + 'progress.rs',
     r'pub fn size\(mut self, s: Size\) -> Self \{\s*self\.size_px = match s \{[\s\S]{0,200}?'
     r'Size::Md => px\((\d+(?:\.\d*)?)\.\)', None),
    ('progress-circle', '.progress-circle__track', 'size', 'ProgressCircle default',
     SRC + 'progress.rs',
     r'impl ProgressCircle\s*\{[\s\S]{0,400}?size_px: px\((\d+(?:\.\d*)?)\.\)', None),
    ('progress-circle', '.progress-circle--sm .progress-circle__track', 'size',
     'ProgressCircle sm', SRC + 'progress.rs',
     r'pub fn size\(mut self, s: Size\) -> Self \{\s*self\.size_px = match s \{[\s\S]{0,200}?'
     r'Size::Sm => px\((\d+(?:\.\d*)?)\.\)', None),
    ('progress-circle', '.progress-circle--lg .progress-circle__track', 'size',
     'ProgressCircle lg', SRC + 'progress.rs',
     r'pub fn size\(mut self, s: Size\) -> Self \{\s*self\.size_px = match s \{[\s\S]{0,200}?'
     r'Size::Lg => px\((\d+(?:\.\d*)?)\.\)', None),
    ('checkbox', '.checkbox__content', 'gap', 'Checkbox row gap', SRC + 'checkbox.rs',
     r'`\.checkbox__content` is `gap-3`\.\s+\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('checkbox-group', '[data-slot="checkbox"]', 'mt', 'CheckboxGroup option gap',
     SRC + 'checkbox.rs',
     r'let mut list = gpui::div\(\)\.flex\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('radio-group', '&[data-orientation="horizontal"]', 'gap', 'RadioGroup horizontal gap',
     SRC + 'radio_group.rs',
     r'Orientation::Horizontal => gpui::div\(\)\.flex\(\)\.items_center\(\)\.flex_wrap\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('switch', '.switch__control', 'w', 'Switch md track width', SRC + 'switch.rs',
     r'Size::Md => \(px\((\d+(?:\.\d*)?)\.\), px\(20\.\)', None),
    ('switch', '.switch__control', 'h', 'Switch md track height', SRC + 'switch.rs',
     r'Size::Md => \(px\(40\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('switch', '.switch--sm .switch__control', 'w', 'Switch sm track width',
     SRC + 'switch.rs',
     r'Size::Sm => \(px\((\d+(?:\.\d*)?)\.\), px\(16\.\)', None),
    ('switch', '.switch--lg .switch__control', 'h', 'Switch lg track height',
     SRC + 'switch.rs',
     r'Size::Lg => \(px\(48\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('switch', '.switch__thumb', 'w', 'Switch md thumb width', SRC + 'switch.rs',
     r'Size::Md => \(px\(40\.\), px\(20\.\), px\((\d+(?:\.\d*)?)\.?\)', None),
    ('switch', '.switch__thumb', 'h', 'Switch md thumb height', SRC + 'switch.rs',
     r'Size::Md => \(px\(40\.\), px\(20\.\), px\(22\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('switch', '.switch__thumb', 'ms', 'Switch thumb inset', SRC + 'switch.rs',
     r'let thumb_inset = px\((\d+(?:\.\d*)?)\.\);'
     r'\s*let scaled_thumb_inset = thumb_inset \* scale;'
     r'(?:(?!let mut thumb_el)[\s\S])*?\.px\(scaled_thumb_inset\)', None),
    ('input-otp', '.input-otp__slot', 'w', 'InputOTP slot width', SRC + 'input_otp.rs',
     r'let \(cell_w, cell_h, text, slot_gap\) = \(px\((\d+(?:\.\d*)?)\.?\)', None),
    ('input-otp', '.input-otp__slot', 'h', 'InputOTP slot height', SRC + 'input_otp.rs',
     r'let \(cell_w, cell_h, text, slot_gap\) = \(px\(38\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('input-otp', '.input-otp__slot', 'text', 'InputOTP slot text', SRC + 'input_otp.rs',
     r'px\(38\.\), px\(40\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('input-otp', '.input-otp', 'gap', 'InputOTP slot gap', SRC + 'input_otp.rs',
     r'px\(38\.\), px\(40\.\), px\(14\.\), px\((\d+(?:\.\d*)?)\.\)', None),
    ('select', '.select__trigger', 'min_h', 'Select trigger height',
     SRC + 'select.rs',
     'responsive:select_height', None),
    ('select', '.select__trigger', 'radius', 'field chrome -> util::_radius',
     SRC + 'util.rs',
     r'radius_override\.unwrap_or_else\(\|\| (field_radius)\(cx\)\)', helper_px),
    ('calendar', '.calendar', 'w', 'Calendar width', SRC + 'calendar.rs',
     r'CALENDAR_WIDTH: gpui::Pixels = px\((\d+(?:\.\d*)?)\.\)', None),
    ('calendar', '.calendar__cell', 'text', 'Calendar cell text', SRC + 'calendar.rs',
     r'\.size\(frame\.cell_size\)\s+\.rounded_full\(\)(?:\s+\.\w+\(\))*\s+\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('list-box-item', '.list-box-item', 'radius', 'Select row -> util::_radius',
     SRC + 'select.rs',
     r'let mut item = gpui::div\(\)(?:(?!if opt_disabled)[\s\S])*?'
     r'\.rounded\(util::(\w+_radius)\(cx\)\)', helper_px),
    ('list-box-item', '.list-box-item', 'gap', 'ComboBox row gap', SRC + 'combo_box.rs',
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\s+\.rounded\(util::soft_radius', None),
    ('toggle-button', '.toggle-button', 'h', 'ToggleButton md height',
     SRC + 'toggle_button.rs',
     r'Size::Md => \(px\((\d+(?:\.\d*)?)\.\), px\(16\.\)', None),
    ('toggle-button', '.toggle-button--sm', 'h', 'ToggleButton sm height',
     SRC + 'toggle_button.rs',
     r'Size::Sm => \(px\((\d+(?:\.\d*)?)\.\), px\(12\.\)', None),
    ('toggle-button', '.toggle-button--lg', 'h', 'ToggleButton lg height',
     SRC + 'toggle_button.rs',
     r'Size::Lg => \(px\((\d+(?:\.\d*)?)\.\), px\(16\.\)', None),
    ('toggle-button-group', '.toggle-button-group--detached', 'gap',
     'ToggleButtonGroup detached gap', SRC + 'toggle_button.rs',
     r'is_detached \{ px\((\d+(?:\.\d*)?)\.\) \} else \{ px\(0\.\) \}', None),
    ('accordion', '.accordion__trigger', 'px', 'Accordion trigger padding_x',
     SRC + 'accordion.rs',
     r'`\.accordion__trigger` is `px-4 py-4`\.\s+\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('accordion', '.accordion__trigger', 'py', 'Accordion trigger padding_y',
     SRC + 'accordion.rs',
     r'\.px\(px\(16\.\)\)\s+\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    # `ListLayout`'s `padding` prop overrides it, so the stylesheet's value lives
    # in the field's default rather than at the call site.
    ('list-box', '.list-box', 'p', 'ListBox padding default', SRC + 'list_box.rs',
     r'padding: px\((\d+(?:\.\d*)?)\.\),', None),

    # --- the shared field parts: one struct in `field.rs` each ----------------
    ('label', '.label', 'text', 'Label text', SRC + 'field.rs',
     r'impl RenderOnce for Label[\s\S]{0,400}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('description', '.description', 'text', 'Description text', SRC + 'field.rs',
     r'impl RenderOnce for Description\s*\{[^;]*?\.text_size\(px\(([\d.]+)\)\)', None),
    ('error-message', '.error-message', 'text', 'ErrorMessage text', SRC + 'field.rs',
     r'impl RenderOnce for ErrorMessage[\s\S]{0,200}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    # A `FieldError` renders an `ErrorMessage`, so it is the same size ...
    ('field-error', '.field-error', 'text', 'FieldError text -> ErrorMessage', SRC + 'field.rs',
     r'impl RenderOnce for ErrorMessage[\s\S]{0,200}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    # ... but only `.field-error` carries the `px-1`.
    ('field-error', '.field-error', 'px', 'FieldError px', SRC + 'field.rs',
     r'`\.field-error` is `px-1`[\s\S]{0,120}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('fieldset', '.fieldset__legend', 'text', 'Fieldset legend text', SRC + 'field.rs',
     r'impl RenderOnce for FieldsetLegend[\s\S]{0,200}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('fieldset', '.fieldset__actions', 'gap', 'Fieldset actions gap', SRC + 'field.rs',
     r'impl FieldsetActions \{[\s\S]{0,160}?gap: px\((\d+(?:\.\d*)?)\.\)', None),

    # --- a collection's section header and its empty state -------------------
    ('header', '.header', 'px', 'Section header px', SRC + 'list_box.rs',
     r'ListBoxItem::Section\(label\)[\s\S]{0,200}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('header', '.header', 'text', 'Section header text', SRC + 'list_box.rs',
     r'ListBoxItem::Section\(label\)[\s\S]{0,300}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('empty-state', '.empty-state', 'p', 'Empty state padding', SRC + 'tag_group.rs',
     r'`\.empty-state` is `p-2 text-sm text-muted`\.[\s\S]{0,60}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('empty-state', '.empty-state', 'text', 'Empty state text', SRC + 'tag_group.rs',
     r'`\.empty-state` is `p-2 text-sm text-muted`\.'
     r'[\s\S]{0,120}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),

    # --- the dialogs' padded container, and the modal icon -------------------
    ('modal', '.modal__container', 'p', 'Modal container padding', SRC + 'modal.rs',
     'responsive:modal_padding', None),
    ('alert-dialog', '.alert-dialog__container', 'p', 'AlertDialog container padding',
     SRC + 'alert_dialog.rs',
     'responsive:alert_padding', None),
    ('modal', '.modal__icon', 'size', 'Modal icon box', SRC + 'modal.rs',
     r'`\.modal__icon` is `size-10 rounded-3xl`[\s\S]{0,900}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('modal', '.modal__icon', 'radius', 'Modal icon radius -> control_radius', SRC + 'modal.rs',
     r'`\.modal__icon` is `size-10 rounded-3xl`[\s\S]{0,1000}?'
     r'\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('accordion', '.accordion__body', 'text', 'Accordion body text', SRC + 'accordion.rs',
     r'impl RenderOnce for (Accordion)', lambda _: accordion_body_metric('text_size')),
    ('accordion', '.accordion__body', 'leading', 'Accordion body leading', SRC + 'accordion.rs',
     r'impl RenderOnce for (Accordion)', lambda _: accordion_body_metric('line_height')),
    ('accordion', '.accordion__body-inner', 'pt', 'Accordion body top inset', SRC + 'accordion.rs',
     r'impl RenderOnce for (Accordion)', lambda _: accordion_body_metric('pt')),

    # --- every field wrapper is `gap-1` --------------------------------------
    ('checkbox', '.checkbox', 'gap', 'Checkbox content/description gap',
     SRC + 'checkbox.rs',
     r'let mut root = gpui::div\(\)\s*\.flex\(\)\s*\.flex_col\(\)\s*'
     r'\.items_start\(\)\s*\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('checkbox', '.checkbox > [data-slot="description"]', 'ps',
     'Checkbox description/error indent', SRC + 'checkbox.rs',
     'supporting_text_indent:Checkbox', None),
    ('checkbox', '.checkbox__content', 'text', 'Checkbox content text',
     SRC + 'checkbox.rs', 'checkbox_md_text', None),
    ('color-field', '.color-field', 'gap', 'ColorField wrapper gap', SRC + 'color_picker.rs',
     'field_wrapper_gap:ColorField:root', None),
    ('color-slider', '.color-slider', 'gap', 'ColorSlider wrapper gap', SRC + 'color_picker.rs',
     r'`\.color-slider` is `grid w-full gap-1`\.\s*\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-field', '.date-field', 'gap', 'DateField wrapper gap', SRC + 'date_picker.rs',
     'field_wrapper_gap:DateField:el', None),
    ('time-field', '.time-field', 'gap', 'TimeField wrapper gap', SRC + 'time_field.rs',
     'field_wrapper_gap:TimeField:root', None),
    ('dropdown', '.dropdown', 'gap', 'Dropdown wrapper gap', SRC + 'dropdown.rs',
     r'`\.dropdown` is `flex flex-col gap-1`\.\s*\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('combo-box', '.combo-box', 'gap', 'ComboBox wrapper gap', SRC + 'combo_box.rs',
     r'let mut root = div\(\)[\s\S]{0,300}?\.flex\(\)\s*\.flex_col\(\)\s*'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('progress-bar', '.progress-bar', 'gap', 'ProgressBar wrapper gap', SRC + 'progress.rs',
     r'let mut el = gpui::div\(\)[\s\S]{0,180}?\.flex\(\)\s*\.flex_col\(\)\s*'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.w_full\(\)',
     None),
    ('progress-bar', '[data-slot="label"]', 'text', 'ProgressBar label text',
     SRC + 'progress.rs',
     r'\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.line_height\(px\(20\.\)\)\s*\.font_weight\(gpui::FontWeight::MEDIUM\)',
     None),
    ('progress-bar', '.progress-bar__output', 'text', 'ProgressBar output text',
     SRC + 'progress.rs',
     r'\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.line_height\(px\(20\.\)\)\s*\.font_weight\(gpui::FontWeight::MEDIUM\)',
     None),
    # A Meter renders a ProgressBar, so it is the same wrapper.
    ('meter', '.meter', 'gap', 'Meter wrapper gap -> ProgressBar', SRC + 'progress.rs',
     r'let mut el = gpui::div\(\)[\s\S]{0,180}?\.flex\(\)\s*\.flex_col\(\)\s*'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.w_full\(\)',
     None),
    ('slider', '.slider', 'gap', 'Slider wrapper gap', SRC + 'slider.rs',
     r'let mut el = gpui::div\(\)\s*\.flex\(\)\s*\.flex_col\(\)\s*'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('slider', '[data-slot="label"]', 'text', 'Slider label text', SRC + 'slider.rs',
     r'`\.slider__output` is `text-sm font-medium tabular-nums`[\s\S]{0,500}?'
     r'\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('slider', '.slider__output', 'text', 'Slider output text', SRC + 'slider.rs',
     r'`\.slider__output` is `text-sm font-medium tabular-nums`[\s\S]{0,500}?'
     r'\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('slider', '.slider__track', 'radius', 'Slider track -> small_radius',
     SRC + 'slider.rs',
     r'let mut track = gpui::div\(\)[\s\S]{0,240}?'
     r'\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('slider', '.slider[data-orientation="horizontal"] .slider__track', 'h',
     'Slider horizontal track height', SRC + 'slider.rs',
     r'let track_cross = px\((\d+(?:\.\d*)?)\.\)', None),
    ('slider', '.slider[data-orientation="vertical"] .slider__track', 'w',
     'Slider vertical track width', SRC + 'slider.rs',
     r'let track_cross = px\((\d+(?:\.\d*)?)\.\)', None),
    ('slider', '.slider__thumb', 'radius', 'Slider thumb -> small_radius',
     SRC + 'slider.rs',
     r'thumb_el = match &self\.thumb[\s\S]{0,800}?'
     r'\.rounded\(crate::util::(small_radius)\(cx\)\)', helper_px),
    ('slider', '.slider[data-orientation="horizontal"] .slider__thumb', 'w',
     'Slider horizontal outer thumb width', SRC + 'slider.rs',
     r'let thumb_along = px\((\d+(?:\.\d*)?)\.\)', None),
    ('slider', '.slider[data-orientation="vertical"] .slider__thumb', 'h',
     'Slider vertical outer thumb height', SRC + 'slider.rs',
     r'let thumb_along = px\((\d+(?:\.\d*)?)\.\)', None),
    ('slider', '.slider__thumb::after', 'radius', 'Slider inner thumb -> key_radius',
     SRC + 'slider.rs',
     r'let inner = gpui::div\(\)[\s\S]{0,180}?'
     r'\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('slider', '.slider[data-orientation="horizontal"] .slider__thumb::after', 'w',
     'Slider horizontal inner thumb width', SRC + 'slider.rs',
     r'inner\.w\(px\((\d+(?:\.\d*)?)\. \* scale\)\)\.h\(px\(16\. \* scale\)\)', None),
    ('slider', '.slider[data-orientation="horizontal"] .slider__thumb::after', 'h',
     'Slider horizontal inner thumb height', SRC + 'slider.rs',
     r'inner\.w\(px\(24\. \* scale\)\)\.h\(px\((\d+(?:\.\d*)?)\. \* scale\)\)', None),
    ('slider', '.slider[data-orientation="vertical"] .slider__thumb::after', 'w',
     'Slider vertical inner thumb width', SRC + 'slider.rs',
     r'inner\.w\(px\((\d+(?:\.\d*)?)\. \* scale\)\)\.h\(px\(24\. \* scale\)\)', None),
    ('slider', '.slider[data-orientation="vertical"] .slider__thumb::after', 'h',
     'Slider vertical inner thumb height', SRC + 'slider.rs',
     r'inner\.w\(px\(16\. \* scale\)\)\.h\(px\((\d+(?:\.\d*)?)\. \* scale\)\)', None),
    # The 12px axis borders are why the fill and thumb percentages resolve
    # against an inset content box: `border-x-[0.75rem]` / `border-y-[0.75rem]`
    # is half the 24px inner thumb, and both orientations share one constant.
    ('slider', '.slider[data-orientation="horizontal"] .slider__track', 'border_x',
     'Slider horizontal track start/end border inset', SRC + 'slider.rs',
     'slider_axis_inset_horizontal', None),
    ('slider', '.slider[data-orientation="vertical"] .slider__track', 'border_y',
     'Slider vertical track top/bottom border inset', SRC + 'slider.rs',
     'slider_axis_inset_vertical', None),
    ('switch', '.switch', 'gap', 'Switch content/description gap', SRC + 'switch.rs',
     r'Description and FieldError are direct siblings of Switch\.Content\.[\s\S]{0,300}?'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('autocomplete', '.autocomplete', 'gap', 'Autocomplete wrapper gap',
     SRC + 'autocomplete.rs',
     r'`\.autocomplete` is `flex flex-col gap-1` -+\s*'
     r'let mut wrapper = gpui::div\(\)\.flex\(\)\.flex_col\(\)'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-range-picker', '.date-range-picker', 'gap', 'DateRangePicker wrapper gap',
     SRC + 'date_picker.rs',
     r'let mut wrapper = gpui::div\(\)\.flex\(\)\.flex_col\(\)'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\.w_full\(\)', None),

    # --- a menu row ----------------------------------------------------------
    ('menu-item', '.menu-item', 'gap', 'Menu item gap', SRC + 'dropdown.rs',
     'let row_gap = self\\.row_gap\\.unwrap_or\\(px\\(([0-9.]+)\\)\\);', None),
    ('menu-item', '.menu-item', 'min_h', 'Menu item min height', SRC + 'dropdown.rs',
     'let row_height = self\\.row_height\\.unwrap_or\\(px\\(([0-9.]+)\\)\\);', None),
    ('menu-item', '.menu-item', 'py', 'Menu item py', SRC + 'dropdown.rs',
     '\\.py\\(self\\.row_padding_y\\.unwrap_or\\(px\\(([0-9.]+)\\)\\)\\)', None),
    ('menu-item', '.menu-item__indicator', 'size', 'Menu item icon', SRC + 'dropdown.rs',
     r'`\.menu-item__indicator` is `size-4`\.\s*\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('list-box-item', '.list-box-item', 'min_h', 'ListBox row min height', SRC + 'list_box.rs',
     r'`\.list-box-item` is `min-h-9`\.\s*'
     r'let row_h = fixed_h\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('list-box-item', '.list-box-item', 'px', 'ListBox row px', SRC + 'list_box.rs',
     r'\.gap\(px\(12\.\)\)\s*'
     r'\.px\(self\.row_padding_x\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)\)', None),

    # --- the three 24/20px icon buttons: close, clear, toast-close ------------
    ('close-button', '.close-button', 'p', 'CloseButton padding', SRC + 'close_button.rs',
     r'\.size\(box_size\)\s*\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('autocomplete', '.autocomplete__clear-button', 'size', 'Autocomplete clear box',
     SRC + 'autocomplete.rs',
     r'and then `size-5`, so 20px[\s\S]{0,200}?\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('autocomplete', '.autocomplete__clear-button', 'p', 'Autocomplete clear padding',
     SRC + 'autocomplete.rs',
     r'and then `size-5`, so 20px[\s\S]{0,260}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('autocomplete', '.autocomplete__clear-button', 'radius',
     'Autocomplete clear radius -> small_radius', SRC + 'autocomplete.rs',
     r'and then `size-5`, so 20px[\s\S]{0,320}?'
     r'\.rounded\((?:crate::)?util::(\w+_radius)\(cx\)\)', helper_px),
    # --- the shared field radius and type size, per sheet ---------------------
    ('input-group', '.input-group', 'radius', 'input-group radius -> field_radius',
     SRC + 'util.rs', r'pub fn (field_radius)', helper_px),
    ('textarea', '.textarea', 'radius', 'textarea radius -> field_radius',
     SRC + 'util.rs', r'pub fn (field_radius)', helper_px),
    ('number-field', '.number-field__group', 'radius', 'number-field radius -> field_radius',
     SRC + 'util.rs', r'pub fn (field_radius)', helper_px),
    ('date-picker', '.date-picker__trigger', 'radius', 'date-picker radius -> field_radius',
     SRC + 'util.rs', r'pub fn (field_radius)', helper_px),
    ('date-range-picker', '.date-range-picker__trigger', 'radius',
     'date-range-picker radius -> field_radius', SRC + 'util.rs',
     r'pub fn (field_radius)', helper_px),
    ('date-picker', '.date-picker__popover', 'radius', 'DatePicker popover radius',
     SRC + 'date_picker.rs',
     r'pinned 8px base makes their `min\(32px, radius \* 2\.5\)` exactly 20px\.[\s\S]{0,50}?'
     r'\.rounded\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-range-picker', '.date-range-picker__popover', 'radius',
     'DateRangePicker popover radius', SRC + 'date_picker.rs',
     r'pinned 8px base makes their `min\(32px, radius \* 2\.5\)` exactly 20px\.[\s\S]{0,50}?'
     r'\.rounded\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-group', '.input-group__input', 'text', 'input-group text -> FIELD_TEXT',
     SRC + 'input_group.rs', r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('number-field', '.number-field__input', 'text', 'number-field text -> FIELD_TEXT',
     SRC + 'number_field.rs',
     r'\.text_size\(crate::util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('combo-box', '.combo-box__value', 'text', 'combo-box value text -> FIELD_TEXT',
     SRC + 'combo_box.rs', r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('color-input-group', '.color-input-group__input', 'text',
     'color-input-group text -> FIELD_TEXT', SRC + 'color_picker.rs',
     r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('date-input-group', '.date-input-group__input', 'text',
     'date-input-group text -> FIELD_TEXT', SRC + 'time_field.rs',
     r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('search-field', '.search-field__group', 'text', 'search-field text -> FIELD_TEXT',
     SRC + 'input.rs',
     'responsive:input_text', None),
    ('search-field', '.search-field__input', 'text', 'search-field input -> FIELD_TEXT',
     SRC + 'input.rs',
     'responsive:input_text', None),
    ('textarea', '.textarea', 'text', 'textarea text -> FIELD_TEXT', SRC + 'input.rs',
     'responsive:input_text', None),
    ('input', '.input', 'px', 'Input padding_x', SRC + 'input.rs',
     r'match self\.in_group \{\s*None => f\.px\(px\((\d+(?:\.\d*)?)\.\)\),\s*'
     r'Some\(\(prefix, suffix\)\)', None),
    ('input-group', '.input-group__suffix', 'px', 'InputGroup addon slot px',
     SRC + 'input_group.rs', INPUT_GROUP_SLOT_PX, None),

    # --- a popover type size, wherever the rows set it ------------------------
    ('popover', '.popover', 'text', 'Popover text', SRC + 'popover.rs',
     r'`\.popover` is `text-sm`\.\s*\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('select', '.select__popover', 'text', 'Select popover row text -> FIELD_TEXT',
     SRC + 'select.rs', r'let row_text_size = self\.row_text_size\.unwrap_or\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('combo-box', '.combo-box__popover', 'text', 'ComboBox popover row text -> FIELD_TEXT',
     SRC + 'combo_box.rs', r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('autocomplete', '.autocomplete__popover', 'text',
     'Autocomplete popover row text -> FIELD_TEXT', SRC + 'autocomplete.rs',
     r'\.text_size\(util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('dropdown', '.dropdown__popover', 'text', 'Dropdown row text', SRC + 'dropdown.rs',
     'let row_text_size = self\\.row_text_size\\.unwrap_or\\(px\\(([0-9.]+)\\)\\);', None),
    ('alert-dialog', '.alert-dialog__body', 'text', 'AlertDialog body text',
     SRC + 'alert_dialog.rs',
     r'\.when\(self\.size == AlertDialogSize::Cover, \|e\| e\.flex_1\(\)\)\s*\n\s*\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('alert-dialog', '.alert-dialog__body', 'leading', 'AlertDialog body leading-[1.43]',
     SRC + 'alert_dialog.rs',
     r'AlertDialogSize::Cover, \|e\| e\.flex_1\(\)\)[\s\S]{0,160}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),

    # --- the odds and ends ----------------------------------------------------
    ('kbd', '.kbd', 'radius', 'Kbd radius -> key_radius', SRC + 'util.rs',
     r'pub fn (key_radius)', helper_px),
    ('avatar', '.avatar--lg', 'radius', 'Avatar Lg -> control_radius', SRC + 'avatar.rs',
     r'\} else \{\s*crate::util::(\w+_radius)\(cx\)', helper_px),
    ('switch', '.switch__control', 'radius', 'Switch track radius Md', SRC + 'switch.rs',
     r'Size::Md => \(px\(40\.\), px\(20\.\), px\(22\.\), px\(16\.\), '
     r'px\((\d+(?:\.\d*)?)\.\)', None),
    ('switch', '.switch__thumb', 'radius', 'Switch thumb radius Md', SRC + 'switch.rs',
     r'Size::Md => \(px\(40\.\), px\(20\.\), px\(22\.\), px\(16\.\), px\(12\.\), '
     r'px\((\d+(?:\.\d*)?)\.\)', None),
    ('radio', '.radio__content', 'text', 'Radio content text', SRC + 'radio_group.rs',
     'radio_md_text', None),
    ('list-box-item', '.list-box-item__indicator', 'size', 'ListBox check size',
     SRC + 'list_box.rs',
     r'`\.list-box-item__indicator` is `size-4`\.\s*\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('toggle-button', '.toggle-button', 'text', 'ToggleButton text Md',
     SRC + 'toggle_button.rs',
     r'let \(text, line\) = match self\.size \{\s*'
     r'Size::Sm \| Size::Md => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button', '.toggle-button--sm', 'text', 'ToggleButton text Sm',
     SRC + 'toggle_button.rs',
     r'let \(text, line\) = match self\.size \{\s*'
     r'Size::Sm \| Size::Md => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button', '.toggle-button--lg', 'text', 'ToggleButton text Lg',
     SRC + 'toggle_button.rs',
     r'let \(text, line\) = match self\.size[\s\S]*?'
     r'Size::Lg => \(px\((\d+(?:\.\d*)?)\.\)', None),
    ('toggle-button-group', '.toggle-button-group__separator', 'radius',
     'ToggleButtonGroup separator -> hairline_radius', SRC + 'toggle_button.rs',
     r'let separator_radius = crate::util::(\w+_radius)\(cx\)', helper_px),
    ('tabs', '.tabs__separator', 'radius', 'Tabs separator -> hairline_radius', SRC + 'tabs.rs',
     r'`\.tabs__separator` is the absolute `w-px h-1/2[\s\S]{0,900}?'
     r'\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('tabs', '.tabs__indicator', 'radius', 'Tabs selected segment -> control_radius',
     SRC + 'tabs.rs',
     r'`\.tabs__indicator` is the absolute `rounded-3xl bg-segment[\s\S]{0,400}?'
     r'\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('pagination', '.pagination__summary', 'gap', 'Pagination summary gap', SRC + 'pagination.rs',
     r'`\.pagination__summary` is `gap-2 text-sm text-muted`\.\s*'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('pagination', '.pagination__summary', 'text', 'Pagination summary text',
     SRC + 'pagination.rs',
     r'\.children\(self\.summary\.map\(\|text\| \{([\s\S]*?)\n            \}\)\)',
     pagination_summary_text),
    ('pagination', '.pagination__link', 'radius', 'Pagination link -> control_radius',
     SRC + 'pagination.rs',
     r'\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('pagination', '.pagination__ellipsis', 'size', 'Pagination ellipsis cell',
     SRC + 'pagination.rs',
     r'`\.pagination__ellipsis` is the same `size-8[\s\S]{0,160}?\.size\((cell)\)',
     lambda _: 32.0),
    ('pagination', '.pagination__ellipsis', 'text', 'Pagination ellipsis text',
     SRC + 'pagination.rs',
     r'`\.pagination__ellipsis` is the same `size-8[\s\S]{0,200}?\.text_size\((cell_text)\)',
     lambda _: 14.0),
    ('calendar', '.calendar__cell-indicator', 'radius', 'Calendar cell indicator radius',
     SRC + 'calendar.rs',
     r'`\.calendar__cell-indicator` is `size-\[3px\]`[\s\S]{0,300}?'
     r'\.rounded\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('range-calendar', '.range-calendar__header', 'px', 'RangeCalendar header px',
     SRC + 'calendar_view.rs', CALENDAR_HEADER_PX, None),
    ('range-calendar', '.range-calendar__cell', 'radius',
     'RangeCalendar cell -> control_radius', SRC + 'range_calendar.rs',
     r'\.rounded\(util::(control_radius)\(cx\)\)', helper_px),

    # --- colour: the swatch shapes, the picker item and its trigger -----------
    ('color-swatch', '.color-swatch--circle', 'radius', 'ColorSwatch circle is edge/2',
     SRC + 'color_picker.rs',
     r'SwatchShape::Circle => px\(f32::from\(edge\) / (\d+)\.\)',
     # The base rule is the `md` swatch, 32px across.
     lambda half: 32.0 / float(half)),
    ('color-swatch', '.color-swatch--square', 'radius', 'ColorSwatch square -> radius_md',
     SRC + 'color_picker.rs',
     r'SwatchShape::Square => cx\.layout\(\)\.radius_(\w+)\(\)', lambda step: RADIUS[step]),
    ('color-swatch-picker', '.color-swatch-picker__item', 'size',
     'Swatch picker item box', SRC + 'color_picker.rs',
     r'let item_edge = self\.size\.swatch_px\(\);', swatch_picker_size),
    ('color-swatch-picker', '.color-swatch-picker__item', 'radius',
     'Swatch picker item -> soft_radius', SRC + 'color_picker.rs',
     r'let item_radius = match self\.shape \{', swatch_picker_radius),
    ('color-swatch-picker', '.color-swatch-picker__item', 'border',
     'Swatch picker item border', SRC + 'color_picker.rs',
     r'let border_width = match self\.size \{', swatch_picker_border),
    ('color-picker', '.color-picker__trigger', 'gap', 'ColorPicker trigger gap',
     SRC + 'color_picker.rs',
     r'`\.color-picker__trigger` is `inline-flex items-center gap-3[\s\S]{0,240}?'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('color-picker', '.color-picker__trigger', 'radius',
     'ColorPicker trigger -> hairline_radius', SRC + 'color_picker.rs',
     r'`\.color-picker__trigger` is `inline-flex items-center gap-3[\s\S]{0,300}?'
     r'\.rounded\(util::(\w+_radius)\(cx\)\)', helper_px),
    ('color-picker', '.color-picker__trigger', 'text', 'ColorPicker trigger text',
     SRC + 'color_picker.rs',
     r'`\.color-picker__trigger` is `inline-flex items-center gap-3[\s\S]{0,340}?'
     r'\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('color-area', '.color-area__thumb', 'radius', 'ColorArea thumb radius',
     SRC + 'color_picker.rs',
     r'`\.color-area__thumb` is `rounded-xl`[\s\S]{0,200}?'
     r'\.rounded\(px\((\d+(?:\.\d*)?)\.\)\)', None),

    # --- date and time --------------------------------------------------------
    ('date-picker', '.date-picker__trigger', 'text',
     'DatePicker trigger text -> embedded DateField FIELD_TEXT', SRC + 'date_picker.rs',
     r'let mut group = gpui::div\(\)(?:(?!;)[\s\S])*?'
     r'\.text_size\(crate::util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('date-range-picker', '.date-range-picker__trigger', 'text',
     'DateRangePicker trigger text -> FIELD_TEXT', SRC + 'date_picker.rs',
     r'let mut field = gpui::div\(\)(?:(?!;)[\s\S])*?'
     r'\.text_size\(crate::util::(FIELD_TEXT)\)', lambda _: 14.0),
    ('date-picker', '.date-picker__trigger-indicator', 'size', 'DatePicker trigger indicator slot',
     SRC + 'date_picker.rs',
     r'\.size\(px\(([\d.]+)\)\)\s*\.child\(trigger_indicator\)', None),
    ('date-range-picker', '.date-range-picker__trigger-indicator', 'size',
     'DateRangePicker trigger glyph', SRC + 'date_picker.rs',
     r'`\.date-range-picker__trigger-indicator` is `size-4`\.\s*'
     r'(?:(?!\.child\(trigger_indicator\))[\s\S])*?'
     r'\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-input-group', '.date-input-group__segment', 'px', 'Date segment px',
     SRC + 'time_field.rs',
     r'`\.date-input-group__segment` is `rounded-md px-0\.5`\.\s*'
     r'\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-input-group', '.date-input-group__segment', 'radius',
     'Date segment -> radius_md', SRC + 'time_field.rs',
     r'`\.date-input-group__segment` is `rounded-md px-0\.5`\.[\s\S]{0,160}?'
     r'\.rounded\(cx\.layout\(\)\.radius_(\w+)\(\)\)', lambda step: RADIUS[step]),
    ('calendar-year-picker', '.calendar-year-picker__year-cell', 'radius',
     'Year cell -> control_radius', SRC + 'calendar.rs',
     r'`h-8 px-2\.5[\s\S]{0,400}?\.rounded\(crate::util::(\w+_radius)\(cx\)\)', helper_px),
    ('calendar-year-picker', '.calendar-year-picker__trigger-indicator', 'text',
     'Year trigger chevron (single down asset, v3 text-xs)', SRC + 'calendar.rs',
     r'\.size\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.path\(icons::CHEVRON_DOWN\)', None),

    # --- what a Disclosure borrows from the Accordion -------------------------
    ('disclosure', '.disclosure__indicator', 'size', 'Disclosure indicator',
     SRC + 'disclosure.rs',
     r'`\.disclosure__indicator` is `ms-auto size-4`[^;{]*?'
     r'\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('disclosure', '.disclosure__body', 'p', 'Disclosure body padding',
     SRC + 'disclosure.rs',
     r'`\.disclosure__body` is `p-2`\.\s*\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),

    # --- the rest -------------------------------------------------------------
    ('switch-group', '.switch-group__items', 'gap', 'SwitchGroup items gap', SRC + 'switch.rs',
     r'impl RenderOnce for SwitchGroup[\s\S]{0,700}?'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.children\(self\.items\)', None),
    ('table', '.table__sortable-column-indicator', 'size', 'Table sort chevron',
     SRC + 'table.rs',
     r'None => \{[\s\S]{0,900}?rotating_indicator_with_duration[\s\S]{0,700}?'
     r'gpui::svg\(\)\s*\.size\(px\((\d+(?:\.\d*)?)\.\)\)\s*'
     r'\.path\(icons::CHEVRON_UP\)', None),
    ('pagination', '.pagination__link', 'text', 'Pagination link -> Size::text_size Md', CORE,
     r'text-base` ladder[\s\S]{0,400}?Size::Md => gpui::px\((\d+(?:\.\d*)?)\)', None),

    ('select', '.select__trigger', 'px', 'Select trigger px', SRC + 'select.rs',
     r'\.min_h\(h\)\s*\.when_some\(field_box\.height, \|el, h\| el\.h\(h\)\)\s*'
     r'\.px\((field_box\.resolved_padding_x\(\))\)', field_box_px),
    ('autocomplete', '.autocomplete__trigger', 'px', 'Autocomplete trigger px',
     SRC + 'autocomplete.rs',
     r'\.min_h\(field_box\.height\.unwrap_or\(height\)\)\s*'
     r'\.when_some\(field_box\.height, \|el, h\| el\.h\(h\)\)\s*'
     r'\.px\((field_box\.resolved_padding_x\(\))\)', field_box_px),
    ('toast', '.toast__indicator', 'p', 'Toast indicator padding', SRC + 'toast.rs',
     r'`\.toast__indicator` — `flex shrink-0 items-center justify-center p-1`'
     r'[\s\S]{0,400}?\.p\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__footer', 'px', 'Table footer px', SRC + 'table.rs',
     r'`\.table__footer` is `flex items-center px-4 py-2\.5`\.[\s\S]{0,200}?'
     r'\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__footer', 'py', 'Table footer py', SRC + 'table.rs',
     r'`\.table__footer` is `flex items-center px-4 py-2\.5`\.[\s\S]{0,240}?'
     r'\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),

    ('table', '.table-root--primary', 'px', 'Table tray px', SRC + 'table.rs',
     r'`\.table-root--primary` is a `bg-surface-secondary px-1 pb-1` tray'
     r'[\s\S]{0,600}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table-root--primary', 'radius', 'Table tray radius', SRC + 'table.rs',
     r'let radius = cx\.layout\(\)\.radius_lg\(\) \* (\d+(?:\.\d*)?);',
     lambda multiplier: min(32.0, RADIUS_BASE * float(multiplier))),

    # --- the four parts this port used to skip -------------------------------
    ('date-range-picker', '.date-range-picker__range-separator', 'px',
     'Range separator px', SRC + 'date_picker.rs',
     r'`\.date-range-picker__range-separator` is `px-1`[\s\S]{0,200}?'
     r'\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('radio', '.radio', 'gap', 'Radio content/description gap', SRC + 'radio_group.rs',
     r'`\.radio` is `flex flex-col gap-1` around its content and the[\s\S]{0,420}?'
     r'\.gap\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('radio', '.radio > [data-slot="description"]', 'ps',
     'Radio description/error indent', SRC + 'radio_group.rs',
     'supporting_text_indent:RadioGroup', None),
    ('range-calendar', '.range-calendar__cell-indicator', 'size',
     'RangeCalendar cell indicator', SRC + 'range_calendar.rs',
     r'`\.range-calendar__cell-indicator` is a `size-\[3px\][\s\S]{0,900}?'
     r'\.size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('range-calendar', '.range-calendar__cell-indicator', 'radius',
     'RangeCalendar cell indicator radius', SRC + 'range_calendar.rs',
     r'`\.range-calendar__cell-indicator` is a `size-\[3px\][\s\S]{0,960}?'
     r'\.rounded\(px\((\d+(?:\.\d*)?)\.\)\)', None),

    ('toast', '.toast__close-button', 'border', 'Toast close button border', SRC + 'toast.rs',
     # The stable hit target owns focus/radius while the child `close_visual`
     # owns the animated painted border. Keep this source window wide enough
     # to span the interaction wiring between those two builders.
     r'with `sm:border border-border sm:bg-overlay`[\s\S]{0,3200}?'
     r'\.border\(cx\.layout\(\)\.(border_width)\)', lambda _: 1.0),

    # --- sheet ----------------------------------------------------------------
    ('sheet', '.sheet__handle', 'py', 'Sheet handle py', SRC + 'sheet.rs',
     r'let mut handle = gpui::div\(\)[\s\S]{0,200}?\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__handle-bar', 'w', 'Sheet handle bar width', SRC + 'sheet.rs',
     r'handle = gpui::div\(\)[\s\S]{0,400}?\.w\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__handle-bar', 'radius', 'Sheet handle bar pill radius', SRC + 'sheet.rs',
     r'handle = gpui::div\(\)[\s\S]{0,450}?\.w\(px\(32\.\)\)\s*\.(rounded_full)\(\)',
     lambda _: RADIUS['full']),
    ('sheet', '.sheet__header', 'gap', 'Sheet header gap', SRC + 'sheet.rs',
     r'if let Some\(title\) = self\.title \{[\s\S]{0,200}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__header', 'px', 'Sheet header px', SRC + 'sheet.rs',
     r'if let Some\(title\) = self\.title \{[\s\S]{0,220}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__header', 'pt', 'Sheet header pt', SRC + 'sheet.rs',
     r'if let Some\(title\) = self\.title \{[\s\S]{0,240}?\.pt\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__heading', 'text', 'Sheet heading text', SRC + 'sheet.rs',
     r'if let Some\(title\) = self\.title \{[\s\S]{0,280}?\.text_size\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__heading', 'leading', 'Sheet heading leading', SRC + 'sheet.rs',
     r'if let Some\(title\) = self\.title \{[\s\S]{0,360}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__body', 'px', 'Sheet body px', SRC + 'sheet.rs',
     r'let mut body = gpui::div\(\)[\s\S]{0,240}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__body', 'py', 'Sheet body py', SRC + 'sheet.rs',
     r'let mut body = gpui::div\(\)[\s\S]{0,280}?\.py\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__footer', 'gap', 'Sheet footer gap', SRC + 'sheet.rs',
     r'let mut footer = gpui::div\(\)[\s\S]{0,240}?\.gap\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__footer', 'px', 'Sheet footer px', SRC + 'sheet.rs',
     r'let mut footer = gpui::div\(\)[\s\S]{0,260}?\.px\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('sheet', '.sheet__footer', 'pt', 'Sheet footer pt', SRC + 'sheet.rs',
     r'let mut footer = gpui::div\(\)[\s\S]{0,280}?\.pt\(px\((\d+(?:\.\d*)?)\.\)\)', None),

    # --- select, autocomplete, color-picker, avatar-group, header -------------
    ('select', '.select__clear-button', 'p', 'Select clear button padding', SRC + 'select.rs',
     r'let mut visual = gpui::div\(\)[\s\S]{0,200}?\.p\(px\((\d+(?:\.\d*)?)\.\s*\*\s*scale\)\)', None),
    ('select', '.select__clear-button', 'size', 'Select clear button size', SRC + 'select.rs',
     r'let mut visual = gpui::div\(\)[\s\S]{0,240}?\.size\(px\((\d+(?:\.\d*)?)\.\s*\*\s*scale\)\)', None),
    ('select', '.select__clear-button', 'radius', 'Select clear button radius', SRC + 'select.rs',
     r'let mut visual = gpui::div\(\)[\s\S]{0,300}?\.rounded\(px\(f32::from\(util::(\w+_radius)\(cx\)\)',
     helper_px),
    ('avatar-group', '.avatar-group--grid', 'gap', 'AvatarGroup grid gap', SRC + 'avatar_group.rs',
     r'\.when\(self\.is_grid,\s*\|el\|\s*el\.flex_wrap\(\)\.gap\(px\((\d+(?:\.\d*)?)\.\)\)\)', None),
    ('autocomplete', '.autocomplete__popover', 'pt', 'Autocomplete popover pt',
     SRC + 'autocomplete.rs',
     r'`\.autocomplete__popover` is `p-0 pt-2`[\s\S]{0,120}?\.pt\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('color-picker', '.color-picker__popover', 'pt', 'ColorPicker popover pt',
     SRC + 'color_picker.rs', r'\.px\(px\(8\.\)\)\s*\.pt\(px\((\d+(?:\.\d*)?)\.\)\)\s*\.pb\(', None),
    ('header', '.header', 'pt', 'Section header pt', SRC + 'list_box.rs',
     r'ListBoxItem::Section\([^)]*\)\s*=>\s*sized\([\s\S]{0,160}?\.pt\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('header', '.header', 'leading', 'Section header leading', SRC + 'list_box.rs',
     r'ListBoxItem::Section\([^)]*\)\s*=>\s*sized\([\s\S]{0,320}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),

    # --- shared surface & overlay container radii -----------------------------
    ('accordion', '.accordion--surface', 'radius', 'Accordion surface -> container_radius',
     SRC + 'accordion.rs', r'None => crate::util::(container_radius)\(cx\),', helper_px),
    ('alert-dialog', '.alert-dialog__dialog', 'radius', 'AlertDialog panel -> container_radius',
     SRC + 'alert_dialog.rs', r'let radius = self\.radius\.unwrap_or_else\(\|\| util::(container_radius)\(cx\)\);',
     helper_px),
    ('modal', '.modal__dialog', 'radius', 'Modal panel -> container_radius',
     SRC + 'modal.rs', r'let panel_radius = radius\.unwrap_or_else\(\|\| crate::util::(container_radius)\(cx\)\);',
     helper_px),
    ('popover', '.popover', 'radius', 'Popover panel -> container_radius',
     SRC + 'popover.rs', r'\.unwrap_or_else\(\|\| crate::util::(container_radius)\(cx\)\);',
     helper_px),
    ('toast', '.toast', 'radius', 'Toast card -> container_radius',
     SRC + 'toast.rs', r'\.unwrap_or_else\(\|\| crate::util::(container_radius)\(cx\)\);',
     helper_px),
    ('dropdown', '.dropdown__popover', 'radius', 'Dropdown panel -> picker_radius',
     SRC + 'dropdown.rs', r'if dropdown_composition \{\s*crate::util::(picker_radius)\(cx\)',
     helper_px),
    ('tooltip', '.tooltip', 'radius', 'Tooltip -> small_radius',
     SRC + 'tooltip.rs', r'\.unwrap_or_else\(\|\| util::(small_radius)\(cx\)\);', helper_px),

    # --- typography line-heights (leading) ------------------------------------
    ('accordion', '.accordion__trigger', 'leading', 'Accordion trigger leading', SRC + 'accordion.rs',
     r'let mut title_col = gpui::div\(\)[\s\S]{0,200}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('alert', '.alert__title', 'leading', 'Alert title leading', SRC + 'alert.rs',
     r'\.line_height\(px\((24)\.\)\)', None),
    ('alert', '.alert__description', 'leading', 'Alert description leading', SRC + 'alert.rs',
     r'\.line_height\(px\((20)\.\)\)', None),
    ('alert-dialog', '.alert-dialog__heading', 'leading', 'AlertDialog heading leading',
     SRC + 'alert_dialog.rs', r'\.text_size\(px\(16\.\)\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('autocomplete', '.autocomplete__trigger', 'leading',
     'Autocomplete trigger leading -> field_value_metrics', SRC + 'autocomplete.rs',
     r'let \(height, text, line_height\) = util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('autocomplete', '.autocomplete__value', 'leading',
     'Autocomplete value leading -> field_value_metrics', SRC + 'autocomplete.rs',
     r'let \(height, text, line_height\) = util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('autocomplete', '.autocomplete__popover', 'leading', 'Autocomplete popover row leading',
     SRC + 'autocomplete.rs',
     r'\.gap\(px\(12\.\)\)\s*\.text_size\(util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('avatar', '.avatar__fallback', 'leading', 'Avatar Md fallback leading', SRC + 'avatar.rs',
     r'let leading = if self\.large \{[\s\S]{0,90}?else \{\s*px\((\d+(?:\.\d*)?)\.\)\s*\};', None),
    ('button', '.button', 'leading', 'Button Md leading', SRC + 'button.rs',
     r'fn button_metrics\([^)]*\)\s*->\s*ButtonMetrics\s*\{[\s\S]{0,220}?Size::Sm\s*\|\s*Size::Md\s*=>\s*\(gpui::px\(14\.\),\s*gpui::px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('button', '.button--lg', 'leading', 'Button Lg leading', SRC + 'button.rs',
     r'fn button_metrics\([^)]*\)\s*->\s*ButtonMetrics\s*\{[\s\S]{0,260}?Size::Lg\s*=>\s*\(gpui::px\(16\.\),\s*gpui::px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('calendar', '.calendar__heading', 'leading', 'Calendar heading leading', SRC + 'calendar.rs',
     r'let label = gpui::div\(\)[\s\S]{0,160}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar', '.calendar__header-cell', 'leading', 'Calendar header cell leading', SRC + 'calendar.rs',
     r'`\.calendar__header-cell` is `text-xs`\.[\s\S]{0,80}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar', '.calendar__cell', 'leading', 'Calendar cell leading', SRC + 'calendar.rs',
     r'\.size\(frame\.cell_size\)[\s\S]{0,200}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar-year-picker', '.calendar-year-picker__trigger-heading', 'leading',
     'Year picker trigger heading leading', SRC + 'calendar.rs',
     r'let label = gpui::div\(\)[\s\S]{0,160}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('calendar-year-picker', '.calendar-year-picker__year-cell', 'leading',
     'Year picker cell leading', SRC + 'calendar.rs',
     r'\.h\(px\(32\.\)\)[\s\S]{0,240}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('checkbox', '.checkbox__content', 'leading', 'Checkbox content leading', SRC + 'checkbox.rs',
     r'\.text_size\(text\)\s*\.line_height\(crate::util::leading_for\(text\)\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)\)',
     None),
    ('color-input-group', '.color-input-group', 'leading', 'ColorInputGroup leading',
     SRC + 'color_picker.rs', r'\.text_size\(util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('color-input-group', '.color-input-group__input', 'leading', 'ColorInputGroup input leading',
     SRC + 'color_picker.rs', r'\.text_size\(util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('color-picker', '.color-picker__trigger', 'leading', 'ColorPicker trigger leading',
     SRC + 'color_picker.rs',
     r'\.gap\(px\(12\.\)\)\s*\.rounded\(util::hairline_radius\(cx\)\)\s*\.text_size\(px\(14\.\)\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('combo-box', '.combo-box__value', 'leading', 'ComboBox value leading', SRC + 'combo_box.rs',
     r'let default_children = div\(\)[\s\S]{0,280}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('combo-box', '.combo-box__popover', 'leading', 'ComboBox popover empty/row leading',
     SRC + 'combo_box.rs', r'\.text_size\(util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-input-group', '.date-input-group', 'leading', 'DateInputGroup leading',
     SRC + 'time_field.rs', r'\.text_size\(util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-input-group', '.date-input-group__input', 'leading', 'DateInputGroup input leading',
     SRC + 'time_field.rs', r'\.text_size\(util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('date-picker', '.date-picker__trigger', 'leading', 'DatePicker trigger leading',
     SRC + 'date_picker.rs', r'\.text_size\(crate::util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('date-range-picker', '.date-range-picker__trigger', 'leading', 'DateRangePicker trigger leading',
     SRC + 'date_picker.rs', r'let mut field = gpui::div\(\)(?:(?!;)[\s\S])*?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('description', '.description', 'leading', 'Description leading', SRC + 'field.rs',
     r'impl RenderOnce for Description[\s\S]{0,280}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('drawer', '.drawer__heading', 'leading', 'Drawer heading leading', SRC + 'drawer.rs',
     r'let mut header = gpui::div\(\)\.flex\(\)\.flex_col\(\)\.gap\(px\(12\.\)\);[\s\S]{0,240}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('dropdown', '.dropdown__popover', 'leading', 'Dropdown menu item leading', SRC + 'dropdown.rs',
     r'\.text_size\(row_text_size\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('empty-state', '.empty-state', 'leading', 'EmptyState leading', SRC + 'tag_group.rs',
     r'`\.empty-state` is `p-2 text-sm text-muted`\.[\s\S]{0,160}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('error-message', '.error-message', 'leading', 'ErrorMessage leading', SRC + 'field.rs',
     r'impl RenderOnce for ErrorMessage[\s\S]{0,240}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('field-error', '.field-error', 'leading', 'FieldError leading', SRC + 'anim.rs',
     r'let panel_id = element_id::scoped\(id, "field-error-panel"\);[\s\S]{0,240}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('fieldset', '.fieldset__legend', 'leading', 'Fieldset legend leading', SRC + 'field.rs',
     r'impl RenderOnce for Fieldset[\s\S]{0,500}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input', '.input', 'leading', 'Input leading -> field_value_metrics', SRC + 'input.rs',
     r'let \(h, text, line_height\) = crate::util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('input-group', '.input-group', 'leading', 'InputGroup leading', SRC + 'input_group.rs',
     r'\.text_size\(util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-group', '.input-group__input', 'leading', 'InputGroup input leading -> field_value_metrics',
     SRC + 'input.rs', r'let \(h, text, line_height\) = crate::util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('input-otp', '.input-otp__slot', 'leading', 'InputOtp slot leading', SRC + 'input_otp.rs',
     r'\.text_size\(text\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('input-otp', '.input-otp__slot-value', 'leading', 'InputOtp slot value leading',
     SRC + 'input_otp.rs', r'\.text_size\(px\(18\.\)\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('number-field', '.number-field__group', 'leading', 'NumberField group leading',
     SRC + 'number_field.rs', r'\.text_size\(crate::util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\);',
     None),
    ('number-field', '.number-field__input', 'leading', 'NumberField input leading',
     SRC + 'number_field.rs', r'\.text_size\(crate::util::FIELD_TEXT\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\);',
     None),
    ('pagination', '.pagination__link', 'leading', 'Pagination link Md leading', SRC + 'pagination.rs',
     r'let cell_leading = match self\.size \{[\s\S]{0,120}?Size::Md\s*=>\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('pagination', '.pagination__ellipsis', 'leading', 'Pagination ellipsis Md leading', SRC + 'pagination.rs',
     r'let cell_leading = match self\.size \{[\s\S]{0,120}?Size::Md\s*=>\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('pagination', '.pagination__summary', 'leading', 'Pagination summary Md leading', SRC + 'pagination.rs',
     r'let cell_leading = match self\.size \{[\s\S]{0,120}?Size::Md\s*=>\s*px\((\d+(?:\.\d*)?)\.\)', None),
    ('popover', '.popover', 'leading', 'Popover body leading', SRC + 'popover.rs',
     r'\.text_size\(px\(14\.\)\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('radio', '.radio__content', 'leading', 'Radio content leading', SRC + 'radio_group.rs',
     r'\.text_size\(label_text\)\s*\.line_height\(crate::util::leading_for\(label_text\)\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)\)',
     None),
    ('range-calendar', '.range-calendar__heading', 'leading', 'RangeCalendar heading leading',
     SRC + 'range_calendar.rs', r'let label = div\(\)[\s\S]{0,220}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('range-calendar', '.range-calendar__header-cell', 'leading', 'RangeCalendar header cell leading',
     SRC + 'range_calendar.rs',
     r'`\.range-calendar__header-cell` is `text-xs`\.[\s\S]{0,80}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('search-field', '.search-field__group', 'leading', 'SearchField delegates to Input field_value_metrics',
     SRC + 'input.rs', r'let \(h, text, line_height\) = crate::util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('search-field', '.search-field__input', 'leading', 'SearchField input delegates to Input field_value_metrics',
     SRC + 'input.rs', r'let \(h, text, line_height\) = crate::util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('select', '.select__trigger', 'leading', 'Select trigger leading -> field_value_metrics',
     SRC + 'select.rs', r'let \(height, size, line_height\) = util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('select', '.select__value', 'leading', 'Select value leading -> field_value_metrics',
     SRC + 'select.rs', r'let \(height, size, line_height\) = util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('select', '.select__popover', 'leading', 'Select popover item leading',
     SRC + 'select.rs', r'\.text_size\(row_text_size\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('switch', '.switch__content', 'leading', 'Switch content leading', SRC + 'switch.rs',
     r'\.gap\(px\(12\.\)\)\s*\.text_size\(px\(14\.\)\)\s*\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__content', 'leading', 'Table content leading', SRC + 'table.rs',
     r'let mut table = gpui::div\([\s\S]{0,240}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__cell', 'leading', 'Table cell leading', SRC + 'table.rs',
     r'let mut table = gpui::div\([\s\S]{0,240}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('table', '.table__column', 'leading', 'Table column header leading', SRC + 'table.rs',
     r'`\.table__column` is[\s\S]{0,160}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('tabs', '.tabs__tab', 'leading', 'Tabs Md leading', SRC + 'tabs.rs',
     r'crate::util::leading_for\(tab_text\)\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)', None),
    ('textarea', '.textarea', 'leading', 'TextArea leading -> field_value_metrics', SRC + 'input.rs',
     r'let \(h, text, line_height\) = crate::util::(field_value_metrics)\(window\);',
     field_value_leading_px),
    ('toast', '.toast__title', 'leading', 'Toast title leading', SRC + 'toast.rs',
     r'`\.toast__title` is `text-sm leading-5 font-medium`\.[\s\S]{0,80}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('toast', '.toast__description', 'leading', 'Toast description leading', SRC + 'toast.rs',
     r'`\.toast__description` is `text-sm text-muted`\.[\s\S]{0,80}?\.line_height\(px\((\d+(?:\.\d*)?)\.\)\)',
     None),
    ('toggle-button', '.toggle-button', 'leading', 'ToggleButton Md leading -> Size::text_size Md',
     CORE, r'text-base` ladder[\s\S]{0,400}?Size::Md\s*=>\s*gpui::px\((\d+(?:\.\d*)?)\)',
     leading_for_px),
    ('toggle-button', '.toggle-button--lg', 'leading', 'ToggleButton Lg leading -> Size::text_size Lg',
     CORE, r'text-base` ladder[\s\S]{0,400}?Size::Lg\s*=>\s*gpui::px\((\d+(?:\.\d*)?)\)',
     leading_for_px),
    ('tooltip', '.tooltip', 'leading', 'Tooltip leading', SRC + 'tooltip.rs',
     r'let line_height = util::leading_for\(spec\.text_size\)\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\);',
     None),
]


for _comp, _module in [('select', 'select.rs'), ('autocomplete', 'autocomplete.rs'), ('combo-box', 'combo_box.rs')]:
    CHECKS.append((_comp, '.' + _comp + '__popover', 'radius', _comp + ' nested popover radius', SRC + _module,
                   r'let (?:radius|container_radius) = self\.radius\.unwrap_or_else\(\|\| util::(picker_radius)\(cx\)\)', helper_px))


THEME_FILES = (
    ('variables.css', 'https://raw.githubusercontent.com/heroui-inc/heroui/v3.2.7'
                      '/packages/styles/themes/default/variables.css'),
    ('shared_theme.css', 'https://raw.githubusercontent.com/heroui-inc/heroui/v3.2.7'
                         '/packages/styles/themes/shared/theme.css'),
)


NESTED_SELECTOR_CHAINS = {
    # `.toolbar` restyles the separator crossing its flow rather than the
    # separator sheet doing it, so both rules only exist nested here.
    ('toolbar', '.toolbar .separator--vertical'): (
        '.toolbar', '.separator--vertical'),
    ('toolbar', '.toolbar .separator--horizontal'): (
        '.toolbar', '.separator--horizontal'),
    # Meter delegates its bar to `ProgressBar`, so these rows compare
    # `meter.css`'s own ladder with the shared implementation: if v3 ever gave
    # the two components different track geometry the delegation would be
    # wrong, and only a meter-side row would say so.
    ('meter', '.meter .meter__track'): ('.meter', '.meter__track'),
    ('meter', '.meter--sm .meter__track'): ('.meter--sm', '.meter__track'),
    ('meter', '.meter--lg .meter__track'): ('.meter--lg', '.meter__track'),
    ('color-slider', '.color-slider__thumb'): (
        '.color-slider', '.color-slider__thumb'),
    ('color-slider',
     '.color-slider[data-orientation="horizontal"] .color-slider__track'): (
        '.color-slider', '&[data-orientation="horizontal"]',
        '.color-slider__track'),
    ('progress-bar', '.progress-bar__track'): (
        '.progress-bar', '.progress-bar__track'),
    ('progress-bar', '.progress-bar--sm .progress-bar__track'): (
        '.progress-bar--sm', '.progress-bar__track'),
    ('progress-bar', '.progress-bar--lg .progress-bar__track'): (
        '.progress-bar--lg', '.progress-bar__track'),
    ('progress-bar', '[data-slot="label"]'): (
        '.progress-bar', '[data-slot="label"]'),
    ('progress-bar', '.progress-bar__output'): (
        '.progress-bar', '.progress-bar__output'),
    ('progress-circle', '.progress-circle__track'): (
        '.progress-circle', '.progress-circle__track'),
    ('progress-circle', '.progress-circle--sm .progress-circle__track'): (
        '.progress-circle--sm', '.progress-circle__track'),
    ('progress-circle', '.progress-circle--lg .progress-circle__track'): (
        '.progress-circle--lg', '.progress-circle__track'),
    ('progress-circle', '.progress-circle__track-circle'): (
        '.progress-circle', '.progress-circle__track-circle'),
    ('avatar', '.avatar--lg .avatar__fallback'): (
        '.avatar--lg', '.avatar__fallback'),
    ('avatar', '.avatar--sm .avatar__fallback'): (
        '.avatar--sm', '.avatar__fallback'),
    ('tabs', '.tabs__list[data-orientation="vertical"]'): (
        '.tabs__list', '&[data-orientation="vertical"]'),
    ('tabs', '.tabs__list[data-orientation="vertical"] .tabs__tab'): (
        '.tabs__list', '&[data-orientation="vertical"]', '.tabs__tab'),
    ('tabs', '.tabs__panel[data-orientation="horizontal"]'): (
        '.tabs__panel', '&[data-orientation="horizontal"]'),
    ('tabs', '.tabs__panel[data-orientation="vertical"]'): (
        '.tabs__panel', '&[data-orientation="vertical"]'),
    ('checkbox', '.checkbox > [data-slot="description"]'): (
        '.checkbox',
        '& > [data-slot="description"],\n  & > [data-slot="field-error"]',
    ),
    ('radio', '.radio > [data-slot="description"]'): (
        '.radio',
        '& > [data-slot="description"],\n  & > [data-slot="field-error"]',
    ),
    ('slider', '[data-slot="label"]'): ('.slider', '[data-slot="label"]'),
    ('slider', '.slider__output'): ('.slider', '.slider__output'),
    ('slider', '.slider__track'): ('.slider', '.slider__track'),
    ('slider', '.slider__thumb'): ('.slider', '.slider__thumb'),
    ('slider', '.slider__fill'): ('.slider', '.slider__fill'),
    ('slider', '.slider__thumb::after'): ('.slider', '.slider__thumb', '&::after'),
    ('slider', '.slider[data-orientation="horizontal"] .slider__track'): (
        '.slider', '&[data-orientation="horizontal"]', '.slider__track'),
    ('slider', '.slider[data-orientation="vertical"] .slider__track'): (
        '.slider', '&[data-orientation="vertical"]', '.slider__track'),
    ('slider', '.slider[data-orientation="horizontal"] .slider__thumb'): (
        '.slider', '&[data-orientation="horizontal"]', '.slider__thumb|last'),
    ('slider', '.slider[data-orientation="vertical"] .slider__thumb'): (
        '.slider', '&[data-orientation="vertical"]', '.slider__thumb|last'),
    ('slider', '.slider[data-orientation="horizontal"] .slider__thumb::after'): (
        '.slider', '&[data-orientation="horizontal"]', '.slider__thumb|last', '&::after'),
    ('slider', '.slider[data-orientation="vertical"] .slider__thumb::after'): (
        '.slider', '&[data-orientation="vertical"]', '.slider__thumb|last', '&::after'),
    # A press scale lives on the pressed state rule, and the range track's
    # rounding on the selected one; both are nested under their part.
    ('calendar', '.calendar__nav-button[data-pressed]'): (
        '.calendar__nav-button', '&:active,\n  &[data-pressed="true"]'),
    ('range-calendar', '.range-calendar__nav-button[data-pressed]'): (
        '.range-calendar__nav-button', '&:active,\n  &[data-pressed="true"]'),
    ('range-calendar',
     '.range-calendar__cell[data-selected="true"]:not([data-outside-month="true"])'): (
        '.range-calendar__cell',
        '&[data-selected="true"]:not([data-outside-month="true"])'),
    # The standalone cap-rounding rule is the second rule with this selector;
    # the first only raises z and recolours the button.
    ('range-calendar',
     '.range-calendar__cell[data-selection-start="true"]:not([data-outside-month="true"])'): (
        '.range-calendar__cell',
        '&[data-selection-start="true"]:not([data-outside-month="true"])|last'),
    ('range-calendar',
     '.range-calendar__cell[data-selected="true"]:is(td:first-child > *, [aria-disabled] + td > *)'): (
        '.range-calendar__cell',
        '&[data-selected="true"]:is(td:first-child > *, [aria-disabled] + td > *)'),
    # The day-glyph button is nested inside the cell; its `text-foreground`
    # base is what the range interior's text keeps.
    ('range-calendar', '.range-calendar__cell-button'): (
        '.range-calendar__cell', '.range-calendar__cell-button'),
}


def fetch():
    os.makedirs(CACHE, exist_ok=True)
    for name, url in THEME_FILES:
        subprocess.run(['curl', '-sL', '--max-time', '30', '-o',
                        os.path.join(CACHE, name), url], check=False)
    names = sorted({c for c, *_ in CHECKS} | {c for c, *_ in FILLS})
    for name in names:
        subprocess.run(['curl', '-sL', '--max-time', '30', '-o',
                        os.path.join(CACHE, name + '.css'), COMPONENTS % name],
                       check=False)
    print('fetched %d stylesheets into %s' % (len(names), CACHE))


_WIDTH_VARS = None


def width_vars():
    """`--*-width` declarations, from the theme sheets, first (light) wins."""
    global _WIDTH_VARS
    if _WIDTH_VARS is None:
        _WIDTH_VARS = {}
        for name, _ in THEME_FILES:
            path = os.path.join(CACHE, name)
            if not os.path.exists(path):
                continue
            text = read_path(path, errors='replace')
            for m in re.finditer(r'(--[\w-]*width[\w-]*):\s*([^;]+);', text):
                _WIDTH_VARS.setdefault(m.group(1), m.group(2).strip())
    return _WIDTH_VARS


def resolve_width(expr):
    """`var(--border-width-field)` -> 0.0.

    A field's border is the reason this exists. Every field sheet applies
    Tailwind's bare `border` -- 1px -- and then overrides the width with
    `var(--border-width-field)`, which chains through `--field-border-width: 0px`
    to nothing at all. Reading the utility alone claims a 1px border on ten
    components that draw none, and v3's field states are rings for exactly that
    reason.
    """
    for _ in range(8):
        expr = expr.strip()
        m = re.fullmatch(r'(\d+(?:\.\d*)?)px', expr)
        if m:
            return float(m.group(1))
        if expr == '0':
            return 0.0
        m = re.fullmatch(r'var\((--[\w-]+)\s*(?:,\s*(.*))?\)', expr, re.S)
        if not m:
            return None
        value = width_vars().get(m.group(1))
        if value is None:
            value = m.group(2)
        if value is None:
            return None
        expr = value
    return None


def _blank_comments(chunk):
    """Replace comment text with spaces while preserving source positions."""
    return ''.join(ch if ch in '\r\n' else ' ' for ch in chunk)


def _quoted_end(source, index):
    """Return the end of a quoted string, or None when it is unterminated."""
    quote = source[index]
    cursor = index + 1
    while cursor < len(source):
        if source[cursor] == '\\':
            cursor += 2
        elif source[cursor] == quote:
            return cursor + 1
        else:
            cursor += 1
    return None


def _raw_string_end(source, index):
    """Return the end of a Rust raw string beginning at `index`, if any."""
    if source.startswith('br', index):
        raw = index + 1
    elif source.startswith('r', index):
        raw = index
    else:
        return None
    if index and (source[index - 1].isalnum() or source[index - 1] == '_'):
        return None
    cursor = raw + 1
    while cursor < len(source) and source[cursor] == '#':
        cursor += 1
    if cursor >= len(source) or source[cursor] != '"':
        return None
    close = '"' + '#' * (cursor - raw - 1)
    end = source.find(close, cursor + 1)
    return end + len(close) if end >= 0 else None


def _char_literal_end(source, index):
    match = re.match(r"'(?:\\.|[^\\'])'", source[index:])
    return index + match.end() if match else None


def _literal_end(source, index):
    return _quoted_end(source, index) if source[index] == '"' \
        else _char_literal_end(source, index)


@functools.lru_cache(maxsize=None)
def mask_literals(source):
    """Return same-length source with normal and raw literals blanked."""
    out = list(source)
    cursor = 0
    n = len(source)
    while cursor < n:
        raw_end = _raw_string_end(source, cursor)
        if raw_end is not None:
            out[cursor:raw_end] = _blank_comments(source[cursor:raw_end])
            cursor = raw_end
            continue
        if source[cursor] == '"':
            end = _quoted_end(source, cursor)
            if end is None:
                raise ValueError('unterminated string literal')
            out[cursor:end] = _blank_comments(source[cursor:end])
            cursor = end
            continue
        char_end = _char_literal_end(source, cursor) if source[cursor] == "'" else None
        if char_end is not None:
            out[cursor:char_end] = _blank_comments(source[cursor:char_end])
            cursor = char_end
            continue
        cursor += 1
    return ''.join(out)


@functools.lru_cache(maxsize=None)
def mask_comments(source):
    """Return same-length source with Rust/CSS comments structurally blanked.

    Rust block comments nest. Quoted and raw string contents are skipped so a
    comment marker in a literal cannot hide a real declaration after it.
    """
    out = list(source)
    cursor = 0
    n = len(source)
    while cursor < n:
        raw_end = _raw_string_end(source, cursor)
        if raw_end is not None:
            cursor = raw_end
            continue
        if source[cursor] == '"':
            end = _quoted_end(source, cursor)
            if end is None:
                raise ValueError('unterminated string literal')
            cursor = end
            continue
        char_end = _char_literal_end(source, cursor) if source[cursor] == "'" else None
        if char_end is not None:
            cursor = char_end
            continue
        if source.startswith('//', cursor):
            end = source.find('\n', cursor)
            end = n if end < 0 else end
            out[cursor:end] = _blank_comments(source[cursor:end])
            cursor = end
            continue
        if source.startswith('/*', cursor):
            depth = 1
            end = cursor + 2
            while end < n and depth:
                if source.startswith('/*', end):
                    depth += 1
                    end += 2
                elif source.startswith('*/', end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
            if depth:
                raise ValueError('unterminated block comment')
            out[cursor:end] = _blank_comments(source[cursor:end])
            cursor = end
            continue
        cursor += 1
    return ''.join(out)


def _balanced_delimiter_end(source, opening, opening_char, closing_char, limit=None):
    """Return the index after the delimiter matching `opening`, or None."""
    limit = len(source) if limit is None else min(limit, len(source))
    depth = 1
    cursor = opening + 1
    while cursor < limit:
        raw_end = _raw_string_end(source, cursor)
        if raw_end is not None:
            cursor = raw_end
            continue
        if source[cursor] in '"\'':
            end = _literal_end(source, cursor)
            if end is not None:
                cursor = end
                continue
        if source[cursor] == opening_char:
            depth += 1
        elif source[cursor] == closing_char:
            depth -= 1
            if depth == 0:
                return cursor + 1
        cursor += 1
    return None


def _balanced_block_end(source, opening, limit=None):
    return _balanced_delimiter_end(source, opening, '{', '}', limit)


def rule_body(css, selector):
    """The body of exactly one rule, e.g. `.button` or `.button--lg`.

    v3 uses CSS nesting, so a rule's braces also hold its parts:
    `.radio { @apply gap-1; &__description { @apply text-xs; } }`. Everything
    from the first nested `{` onward belongs to a part, not to this rule --
    reading past it made a radio's *label* measure 12px, which is its
    description's size.
    """
    body = rule_block(css, selector)
    return _direct_css_body(body) if body is not None else None


def _direct_css_body(body):
    """Keep declarations in a rule while removing nested child blocks."""
    parts = []
    segment = 0
    cursor = 0
    while cursor < len(body):
        raw_end = _raw_string_end(body, cursor)
        if raw_end is not None:
            cursor = raw_end
            continue
        if body[cursor] in '"\'':
            end = _literal_end(body, cursor)
            if end is not None:
                cursor = end
                continue
        if body[cursor] == '{':
            child_end = _balanced_block_end(body, cursor)
            if child_end is None:
                return None
            parts.append(body[segment:cursor])
            cursor = child_end
            segment = cursor
            continue
        cursor += 1
    parts.append(body[segment:])
    return ''.join(parts)


def rule_block(css, selector):
    """Return one balanced CSS rule body, including nested rules."""
    css = mask_comments(css)
    match = re.search(r'^' + re.escape(selector) + r'\s*\{', css, re.M)
    if not match:
        return None
    end = _balanced_block_end(css, match.end() - 1)
    return css[match.end():end - 1] if end is not None else None


def nested_rule_body(css, parent, selector):
    """Return a nested selector body, or None when the selector disappeared."""
    parent_body = rule_block(css, parent)
    if parent_body is None:
        return None
    match = re.search(r'(^|\n)\s*' + re.escape(selector) + r'\s*\{', parent_body)
    if not match:
        return None
    start = match.end()
    end = _balanced_block_end(parent_body, match.end() - 1)
    return parent_body[start:end - 1] if end is not None else None


def nested_rule_chain(css, selectors):
    """Resolve a selector through each level of v3's nested CSS."""
    body = rule_block(css, selectors[0])
    if body is None:
        return None
    for selector in selectors[1:]:
        use_last = selector.endswith('|last')
        selector = selector.removesuffix('|last')
        matches = list(re.finditer(r'(^|\n)\s*' + re.escape(selector) + r'\s*\{', body))
        if not matches:
            return None
        match = matches[-1] if use_last else matches[0]
        start = match.end()
        end = _balanced_block_end(body, match.end() - 1)
        if end is None:
            return None
        body = body[start:end - 1]
    return body


def _split_css_selectors(header):
    """Split a CSS selector list without splitting commas in functions."""
    selectors = []
    start = 0
    parens = brackets = 0
    quote = None
    escaped = False
    for index, char in enumerate(header):
        if quote:
            if escaped:
                escaped = False
            elif char == '\\':
                escaped = True
            elif char == quote:
                quote = None
            continue
        if char in '\"\'':
            quote = char
        elif char == '(':
            parens += 1
        elif char == ')':
            parens = max(0, parens - 1)
        elif char == '[':
            brackets += 1
        elif char == ']':
            brackets = max(0, brackets - 1)
        elif char == ',' and not parens and not brackets:
            selectors.append(header[start:index])
            start = index + 1
    selectors.append(header[start:])
    return [re.sub(r'\s+', ' ', selector).strip()
            for selector in selectors if selector.strip()]


def _combine_css_selectors(parents, children):
    if not parents:
        return children
    combined = []
    for parent in parents:
        for child in children:
            combined.append(child.replace('&', parent)
                           if '&' in child else parent + ' ' + child)
    return combined


def coverage_rule_bodies(css, roots_only=False):
    """Return each nested CSS rule as `(effective selector, direct body)`.

    A parent body contributes only declarations before/after child rules, so a
    nested reset cannot overwrite a parent metric. Effective selectors are
    expanded through `&` and descendant nesting; each physical rule is visited
    once. `roots_only` retains the direct stylesheet-rule inventory used by the
    summary coverage denominator.
    """
    css = mask_comments(css)
    rules = []

    def direct_body(opening, closing):
        return _direct_css_body(css[opening + 1:closing])

    def visit(start, closing, parents):
        statement = start
        cursor = start
        while cursor < closing:
            raw_end = _raw_string_end(css, cursor)
            if raw_end is not None:
                cursor = raw_end
                continue
            if css[cursor] in '"\'':
                end = _literal_end(css, cursor)
                if end is not None:
                    cursor = end
                    continue
            if css[cursor] == ';':
                statement = cursor + 1
            elif css[cursor] == '{':
                child_end = _balanced_block_end(css, cursor, closing)
                if child_end is None:
                    return
                header = css[statement:cursor].strip()
                if header.startswith('@'):
                    child_parents = parents
                else:
                    children = _split_css_selectors(header)
                    child_parents = _combine_css_selectors(parents, children)
                    body = direct_body(cursor, child_end - 1)
                    if body is not None and (not roots_only or not parents):
                        emitted = child_parents[-1:] if roots_only else child_parents
                        rules.extend((selector, body) for selector in emitted)
                visit(cursor + 1, child_end - 1, child_parents)
                cursor = child_end
                statement = cursor
                continue
            cursor += 1

    visit(0, len(css), [])
    return rules


def utilities(body):
    """Every `@apply` utility in one rule body, keyed by breakpoint."""
    out = {}
    for m in re.finditer(r'@apply ([^;]+);', body):
        for tok in m.group(1).split():
            bp = ''
            # An arbitrary utility carries its own colon --
            # `[border-width:var(--border-width-field)]` -- so only split on one
            # that is outside the brackets.
            if ':' in tok and not tok.startswith('['):
                head, _, rest = tok.partition(':')
                if head not in BREAKPOINTS:
                    continue  # a state variant (hover:, data-[...]:), not a size
                bp, tok = head, rest
            out.setdefault(tok, set()).add(bp)
    return out


def leading_step(body):
    """The `--tw-leading` value an explicit `leading-<step>` in this rule sets.

    Compiled Tailwind 4 emits `--tw-leading: var(--leading-<step>)` for a
    `leading-<step>` utility, and emits every `text-*` utility's line height
    as `var(--tw-leading, <its pair>)` -- so the step a base rule sets
    survives a size rule's restated `text-*` on the same element, and only a
    rule with no such ancestor falls back to the text-* pair. A unitless
    `leading-[f]` is not a step; `measure` resolves it against the text size.
    """
    for tok in utilities(body):
        m = re.fullmatch(r'leading-(\d+(?:\.\d*)?)', tok)
        if m:
            return float(m.group(1)) * SPACING
    return None


def measure(body, inherited_leading=None):
    """One rule's metrics, preferring the largest breakpoint's value.

    `inherited_leading` carries a base rule's `--tw-leading` into a size
    modifier rule (see `leading_step`); `None` means the rule stands alone.
    """
    found = {}
    text_leads = []
    fraction_leads = []

    def offer(metric, value, bp):
        rank = BREAKPOINTS.index(bp) if bp in BREAKPOINTS else 0
        if metric not in found or rank >= found[metric][1]:
            found[metric] = (value, rank)

    def px(tok):
        m = re.fullmatch(r'(\d+(?:\.\d*)?)', tok)
        if m:
            return float(m.group(1)) * SPACING
        m = re.fullmatch(r'\[(\d+(?:\.\d*)?)px\]', tok)
        return float(m.group(1)) if m else None

    # The switch declares `height: 1.25rem` rather than `h-5`, so a rem
    # declaration counts as the same metric. rem is root-relative (16px), not
    # font-relative -- v3's own comments guess otherwise.
    # `.textarea`'s 38px floor is a plain declaration, not a `min-h-*` step,
    # because Tailwind's spacing scale has no 9.5. Same metric either way.
    m = re.search(r'(?<![\w-])min-height:\s*(\d+(?:\.\d*)?)px', body)
    if m:
        offer('min_h', float(m.group(1)), '')

    for prop, metric in (('height', 'h'), ('width', 'w')):
        m = re.search(
            prop + r':\s*calc\(([\d.]+)rem\s*\+\s*([\d.]+)rem\)',
            body,
        )
        if m:
            offer(metric, (float(m.group(1)) + float(m.group(2))) * 16.0, '')
        m = re.search(prop + r':\s*([\d.]+)rem', body)
        if m:
            offer(metric, float(m.group(1)) * 16.0, '')

    capped_radius = re.search(
        r'border-radius:\s*min\(\s*([\d.]+)px\s*,\s*'
        r'calc\(var\(--radius\)\s*\*\s*([\d.]+)\)\s*\)',
        body,
    )
    if capped_radius:
        offer(
            'radius',
            min(float(capped_radius.group(1)), 8.0 * float(capped_radius.group(2))),
            '',
        )
    else:
        # The same cap, spelled with v3's named radius steps:
        # `min(32px, var(--radius-3xl))`.
        capped_radius_var = re.search(
            r'border-radius:\s*min\(\s*([\d.]+)px\s*,\s*'
            r'var\(--radius-([a-z0-9]+)\)\s*\)',
            body,
        )
        step = RADIUS.get(capped_radius_var.group(2)) if capped_radius_var else None
        if step is not None:
            offer(
                'radius',
                min(float(capped_radius_var.group(1)), step),
                '',
            )
        else:
            radius = re.search(
                r'border-radius:\s*calc\(var\(--radius\)\s*\*\s*([\d.]+)\)',
                body,
            )
            if radius:
                offer('radius', 8.0 * float(radius.group(1)), '')

    # v3.2.7 moves Avatar's per-size shape into a custom property.
    avatar_radius = re.search(r'--avatar-radius:\s*calc\(var\(--radius\)\s*\*\s*([\d.]+)\)', body)
    if avatar_radius:
        offer('radius', RADIUS_BASE * float(avatar_radius.group(1)), '')
    nested_radius = re.search(r'border-radius:\s*min\(([\d.]+)px,\s*calc\(var\(--radius-([a-z0-9]+)\)\s*\+\s*var\(--spacing\)\s*\*\s*([\d.]+)\)\)', body)
    if nested_radius and nested_radius.group(2) in RADIUS:
        offer('radius', min(float(nested_radius.group(1)), RADIUS[nested_radius.group(2)] + SPACING * float(nested_radius.group(3))), '')
    viewport_min = re.search(r'min-width:\s*min\(calc\(var\(--spacing\)\s*\*\s*([\d.]+)\),\s*100%,\s*calc\(100svw - 2rem\)\)', body)
    if viewport_min:
        offer('min_w', SPACING * float(viewport_min.group(1)), '')

    # A border width is sometimes a utility (`border-2`) and sometimes plain CSS
    # -- the colour-area thumb is `border: 3px solid white`, which no `@apply`
    # can spell. Both are the same metric; Tailwind's border scale is in pixels,
    # not spacing steps, so `border-2` is 2px rather than 8.

    for tok, bps in utilities(body).items():
        for bp in bps:
            for prefix, metric in (('h-', 'h'), ('w-', 'w'), ('px-', 'px'),
                                   ('py-', 'py'), ('gap-', 'gap'), ('p-', 'p'),
                                   ('size-', 'size'), ('min-w-', 'min_w'),
                                   ('gap-x-', 'gap_x'), ('gap-y-', 'gap_y'),
                                   ('mt-', 'mt'), ('ms-', 'ms'), ('min-h-', 'min_h'),
                                   ('ps-', 'ps'), ('leading-', 'leading'),
                                   ('max-w-', 'max_w'),
                                   ('pt-', 'pt'), ('space-y-', 'gap')):
                if tok.startswith(prefix):
                    v = px(tok[len(prefix):])
                    if v is not None:
                        offer(metric, v, bp)
            # A fractional track size (`h-1/2`) is a percentage of the
            # parent, not a spacing step, so it cannot share the pixel
            # `h`/`w` metric -- a rule is free to declare both. `.toolbar`'s
            # separator rules are the only place v3 sizes a part this way,
            # and the port spells them with `gpui::relative`.
            m = re.fullmatch(r'([hw])-(\d+)/(\d+)', tok)
            if m:
                offer(f'{m.group(1)}_pct',
                      float(m.group(2)) / float(m.group(3)) * 100.0, bp)
            # A unitless arbitrary leading (`leading-[1.34]`) is a
            # multiplier of the rule's own text size, not a spacing
            # step; it resolves once the text size is known.
            m = re.fullmatch(r'leading-\[(\d+(?:\.\d*)?)\]', tok)
            if m:
                fraction_leads.append((float(m.group(1)), bp))
            if tok.startswith('text-') and tok[5:] in TEXT:
                offer('text', TEXT[tok[5:]], bp)
                if tok[5:] in TEXT_LEADING:
                    text_leads.append((TEXT_LEADING[tok[5:]], bp))
            m = re.fullmatch(r'border-(\d+(?:\.\d*)?)', tok)
            if m:
                offer('border', float(m.group(1)), bp)
            elif tok == 'border':
                offer('border', 1.0, bp)
            else:
                m = re.fullmatch(r'\[border-width:(.+)\]', tok)
                if m:
                    v = resolve_width(m.group(1))
                    if v is not None:
                        offer('border', v, bp)
            m = re.fullmatch(r'border-([xy])-\[(\d+(?:\.\d*)?)(rem|px)\]', tok)
            if m:
                offer('border_' + m.group(1),
                      float(m.group(2)) * (16.0 if m.group(3) == 'rem' else 1.0), bp)
            if tok.startswith('rounded-') and tok[8:] in RADIUS:
                offer('radius', RADIUS[tok[8:]], bp)
            # Tailwind's logical corners spell a two-corner radius
            # `rounded-ss-3xl` / `rounded-es-3xl`; the plain `rounded-` check
            # above only reads the all-corner form. Same border-radius metric,
            # on the pair of corners the range caps and row edges round.
            m = re.fullmatch(r'rounded-(?:ss|se|es|ee)-([\w-]+)', tok)
            if m and m.group(1) in RADIUS:
                offer('radius', RADIUS[m.group(1)], bp)
            elif tok == 'rounded':
                offer('radius', RADIUS['lg'], bp)

    # A `text-*` utility sets a default line height only where the rule
    # declares no explicit `leading-*` of its own -- the explicit utility wins
    # in the cascade, so `.typography--body` keeps leading-7 over text-base's
    # paired 24. In compiled Tailwind 4 that win happens through the
    # `--tw-leading` custom property: `leading-<step>` sets it, and every
    # `text-*` utility declares `line-height: var(--tw-leading, <its pair>)`.
    # A size rule that restates `text-*` on an element whose base rule sets
    # `leading-5` therefore keeps the base 20px line, passed in as
    # `inherited_leading`, instead of falling back to the pair.
    if 'leading' not in found:
        if inherited_leading is not None:
            offer('leading', inherited_leading, '')
        else:
            for value, bp in text_leads:
                offer('leading', value, bp)

    # A unitless `leading-[f]` resolves against the rule's own text size --
    # `.badge` is `text-xs leading-[1.34]`, a 16.08px line -- and the explicit
    # utility wins over the `text-*` pairing above, which offer()'s replace
    # keeps straight. An arbitrary `text-[10px]` the TEXT scale does not carry
    # is read here for the multiplication only; the `text` rows stay on the
    # named sizes.
    if fraction_leads:
        text_px = found.get('text', (None, 0))[0]
        if text_px is None:
            m = re.search(r'text-\[(\d+(?:\.\d*)?)px\]', body)
            text_px = float(m.group(1)) if m else 16.0
        for fraction, bp in fraction_leads:
            offer('leading', fraction * text_px, bp)

    # `size-*` and `h-*`/`w-*` set the same properties, so a rule that applies
    # both keeps whichever comes last: `.autocomplete__clear-button` is
    # `h-6 w-6 ... ` and then `size-5`, which makes it 20px, not 24. Reading all
    # three claims a box that is two sizes at once.
    if 'size' in found and ('h' in found or 'w' in found):
        size_at = max((m.start() for m in re.finditer(r'size-\d', body)), default=-1)
        hw_at = max((m.start() for m in re.finditer(r'[hw]-\d', body)), default=-1)
        if size_at > hw_at:
            found.pop('h', None)
            found.pop('w', None)
        else:
            found.pop('size', None)

    # `.modal__body` is `-m-[3px] my-0 overflow-visible p-[3px]`: three pixels of
    # padding cancelled by three of negative margin, so a focus ring on the last
    # control inside it is not clipped. Net padding is zero, and reading the
    # `p-[3px]` alone claims an inset the dialog does not have.
    m = re.search(r'-m-\[(\d+(?:\.\d*)?)px\]', body)
    if m and found.get('p', (None,))[0] == float(m.group(1)):
        offer('p', 0.0, '')

    # A press scale is plain CSS on a state rule -- `transform: scale(0.95)`
    # on a nav button, the modern `scale: 0.9` on a range cell -- never an
    # `@apply` utility, so the utilities loop cannot see it. Offered as a
    # percentage, so the half-pixel comparison tolerance reads as one point
    # of scale instead of waving through a 0.01 difference.
    m = re.search(r'transform:\s*scale\(([\d.]+)\)', body)
    if m:
        offer('scale', float(m.group(1)) * 100.0, '')
    m = re.search(r'(?<![\w-])scale:\s*([\d.]+)', body)
    if m:
        offer('scale', float(m.group(1)) * 100.0, '')

    # A border width is sometimes a utility and sometimes a declaration, and the
    # declaration is what a field uses to override the utility -- so it is read
    # last, and at the same rank, which is what lets it win.
    m = re.search(r'border(?:-width)?:\s*([^;]+);', body)
    if m:
        v = resolve_width(m.group(1).split()[0] if 'var(' not in m.group(1)
                          else m.group(1))
        if v is not None:
            offer('border', v, '')
    return {k: v for k, (v, _) in found.items()}


def range_calendar_grid_width(path):
    """Read the default panel width through its cell divisor and row count."""
    try:
        source = mask_literals(mask_comments(strip_cfg_test(
            read_path(path))))
        calendar = mask_literals(mask_comments(strip_cfg_test(
            read_path(os.path.join(os.path.dirname(path), 'calendar.rs')))))
    except OSError:
        return None
    if not re.search(r'let column_width = if [^;]*?}\s*else\s*{\s*'
                     r'crate::calendar::CALENDAR_WIDTH\s*};', source):
        return None
    if not re.search(r'\.flex_1\(\)\s*\.min_w_0\(\)\s*\.h\(frame\.cell_size\)', source):
        return None
    width = re.search(r'CALENDAR_WIDTH: gpui::Pixels = px\(([\d.]+)\)', calendar)
    divisor = re.search(r'cell_size: column_width / ([\d.]+)', source)
    columns = re.search(r'for column in 0\.\.(\d+)', source)
    if not (width and divisor and columns) or float(divisor.group(1)) == 0:
        return None
    return float(width.group(1)) / float(divisor.group(1)) * int(columns.group(1))


def responsive_metric(source, name, shared):
    """Resolve desktop defaults only through a matching consumer and shared helper."""
    src = mask_literals(strip_cfg_test(source))
    if name in ('modal_padding', 'alert_padding'):
        binding = 'crate::modal::' if name == 'alert_padding' else ''
        if ('let (inset, placement) = ' + binding + 'dialog_layout(viewport.width, self.placement);' not in src
                or '.p(inset)' not in src):
            return None
        bodies = list(rust_blocks_after(shared, 'fn dialog_layout('))
        if len(bodies) != 1 or 'let narrow = width < px(640.);' not in bodies[0]:
            return None
        match = re.search(r'px\(if narrow \{ 16\. \} else \{ ([\d.]+) \}\)', bodies[0])
        return float(match[1]) if match else None
    uses = {
        'input_height': ('let (h, text, line_height) = crate::util::field_value_metrics(window);', '.h(h)'),
        'input_text': ('let (h, text, line_height) = crate::util::field_value_metrics(window);', '.text_size(text)'),
        'select_height': ('let (height, size, line_height) = util::field_value_metrics(window);',
                          'let h = field_box.height.unwrap_or(height);', '.min_h(h)'),
        'select_text': ('let (height, size, line_height) = util::field_value_metrics(window);',
                        'let text = self.trigger_text_size.unwrap_or(size);', '.text_size(text)'),
        'value_text': ('.trigger_text_size', '.unwrap_or_else(|| util::field_value_metrics(window).1)',),
    }
    pos = 0
    for token in uses[name]:
        at = src.find(token, pos)
        if at < 0:
            return None
        pos = at + len(token)
    bodies = list(rust_blocks_after(shared, 'fn field_value_metrics('))
    if len(bodies) != 1 or not re.search(
            r'if window\.viewport_size\(\)\.width < gpui::px\(640\.\) \{[^{}]*\} else \{\s*'
            r'\(FIELD_HEIGHT, FIELD_TEXT, gpui::px\(20\.\)\)', bodies[0]):
        return None
    constant = 'FIELD_HEIGHT' if name.endswith('_height') else 'FIELD_TEXT'
    values = re.findall(r'pub const ' + constant + r': Pixels = gpui::px\(([\d.]+)\);',
                        mask_literals(mask_comments(shared)))
    return float(values[0]) if len(values) == 1 else None


def our_value(path, pattern, transform):
    if pattern.startswith('responsive:'):
        name = pattern.split(':')[1]
        shared = 'modal.rs' if name.endswith('_padding') else 'util.rs'
        return responsive_metric(read_path(path), name, read_path(SRC + shared))
    if pattern == 'range_calendar_grid_width':
        return range_calendar_grid_width(path)
    if pattern.startswith('tag_leading_'):
        return tag_leading(path, pattern.removeprefix('tag_leading_'))
    if pattern == 'alert_indicator_padding':
        return alert_indicator_padding(path)
    if pattern == 'avatar_fallback_text_md':
        return avatar_fallback_text(path, False)
    if pattern == 'avatar_fallback_text_sm':
        return avatar_fallback_text(path, 'sm')
    if pattern == 'avatar_fallback_text_lg':
        return avatar_fallback_text(path, True)
    if pattern == 'slider_axis_inset_horizontal':
        return slider_axis_inset(path, False)
    if pattern == 'slider_axis_inset_vertical':
        return slider_axis_inset(path, True)
    if pattern == 'checkbox_control_radius':
        return checkbox_control_radius(path)
    if pattern == 'checkbox_checkmark_canvas':
        return checkbox_checkmark_canvas(path)
    if pattern == 'input_grouped_padding':
        return input_grouped_padding_from(read_path(path))
    if pattern.startswith('supporting_text_indent:'):
        return supporting_text_indent_from(read_path(path), pattern.split(':')[1])
    if pattern.startswith('checkbox_md_'):
        index = {'control': 0, 'indicator': 1, 'text': 2}[pattern.removeprefix('checkbox_md_')]
        metrics = checkbox_md_metrics(read_path(path))
        return metrics[index] if metrics else None
    if pattern.startswith('radio_md_'):
        index = {'control': 0, 'indicator': 1, 'text': 2, 'gap': 3}[pattern.removeprefix('radio_md_')]
        metrics = radio_md_metrics(read_path(path))
        return metrics[index] if metrics else None
    if pattern.startswith('tabs_md_'):
        index = {'height': 0, 'px': 1, 'text': 2}[pattern.removeprefix('tabs_md_')]
        metrics = tabs_md_metrics(read_path(path))
        return metrics[index] if metrics else None
    try:
        src = read_path(path)
    except OSError:
        return None
    if pattern.startswith('field_wrapper_gap:'):
        _, owner, binding = pattern.split(':')
        return field_wrapper_gap_from(src, owner, binding)
    m = re.search(pattern, src)
    if not m:
        return None
    group = m.group(1) if m.groups() else None
    if transform:
        return transform(group)
    return float(group) if group is not None else None


def rust_blocks_after(source, marker):
    """Yield balanced Rust blocks whose opening statement contains marker."""
    source = mask_literals(mask_comments(source))
    for match in re.finditer(re.escape(marker), source):
        opening = source.find('{', match.end())
        if opening < 0:
            continue
        end = _balanced_block_end(source, opening)
        if end is not None:
            yield source[opening + 1:end - 1]


def contextual_metric_from(source, binding, method):
    """Read the composition fallback actually consumed by the painted part."""
    source = mask_literals(mask_comments(source))
    if not re.search(r'\.' + method + r'\(' + binding + r'\)', source):
        return None
    expression = (r'let ' + binding + r'\s*=\s*self\.' + binding +
                  r'\s*\.unwrap_or\(if dropdown_composition\s*\{\s*px\(([0-9.]+)\)')
    match = re.search(expression, source)
    return float(match.group(1)) if match else None


def contextual_our_value(path, selector):
    try:
        source = read_path(path)
    except OSError:
        return None
    if selector.endswith('[data-slot="dropdown-menu"]'):
        return contextual_metric_from(source, 'panel_padding', 'p')
    if selector.endswith('[data-slot="menu-item"]'):
        return contextual_metric_from(source, 'row_padding_x', 'px')
    return None


def _brace_depth_at(source, start, index):
    depth = 0
    cursor = start
    while cursor < index:
        if source[cursor] == '{':
            depth += 1
        elif source[cursor] == '}':
            depth -= 1
        cursor += 1
    return depth


def slider_axis_inset_from(source, vertical):
    """Read the inset only from the matching Slider content branch."""
    source = mask_literals(mask_comments(source))
    branch = re.search(r'\bcontent\s*=\s*if\s+vertical\s*\{', source)
    if not branch:
        return None
    function = None
    for match in re.finditer(r'\bfn\s+[A-Za-z_][A-Za-z0-9_]*[^\{]*\{', source):
        opening = match.end() - 1
        end = _balanced_block_end(source, opening)
        if end is not None and opening < branch.start() < end:
            if function is None or opening > function[0]:
                function = (opening, end)
    if function is None:
        return None
    declaration = None
    function_start, function_end = function
    branch_depth = _brace_depth_at(source, function_start + 1, branch.start())
    for match in re.finditer(
            r'\blet\s+axis_inset\s*=\s*px\((\d+(?:\.\d*)?)\.\)\s*;',
            source[function_start + 1:branch.start()]):
        absolute = function_start + 1 + match.start()
        if _brace_depth_at(source, function_start + 1, absolute) == branch_depth:
            declaration = match
    if declaration is None:
        return None
    vertical_open = source.find('{', branch.start())
    vertical_end = _balanced_block_end(source, vertical_open)
    if vertical_end is None:
        return None
    else_match = re.match(r'\s*else\s*\{', source[vertical_end:])
    if not else_match:
        return None
    else_open = vertical_end + else_match.end() - 1
    else_end = _balanced_block_end(source, else_open, function_end)
    if else_end is None:
        return None
    body = source[vertical_open + 1:vertical_end - 1] if vertical else \
        source[else_open + 1:else_end - 1]
    required = ('top', 'bottom') if vertical else ('left', 'right')
    if not all(re.search(r'\.' + name + r'\(\s*axis_inset\s*\)', body)
               for name in required):
        return None
    return float(declaration.group(1))


def slider_axis_inset(path, vertical):
    """File adapter: read a Slider orientation's content-box inset."""
    try:
        source = read_path(path)
    except OSError:
        return None
    return slider_axis_inset_from(source, vertical)


def skip_ws_and_comments(source, index):
    """Advance past whitespace and Rust comments."""
    while index < len(source):
        if source[index].isspace():
            index += 1
            continue
        if source.startswith('//', index):
            end = source.find('\n', index)
            index = len(source) if end < 0 else end + 1
            continue
        if source.startswith('/*', index):
            end = source.find('*/', index + 2)
            if end < 0:
                return len(source)
            index = end + 2
            continue
        break
    return index


def builder_chain_methods(source, index):
    """Yield chain-level `.name(args)` calls starting after `div()`."""
    ident = re.compile(r'\.([A-Za-z_][A-Za-z0-9_]*)\(')
    while True:
        index = skip_ws_and_comments(source, index)
        match = ident.match(source, index)
        if not match:
            return
        args_start = match.end()
        end = _balanced_delimiter_end(source, args_start - 1, '(', ')')
        if end is None:
            return
        yield match.group(1), source[args_start:end - 1]
        index = end


def field_wrapper_gap_from(source, owner, binding):
    source = strip_cfg_test(source)
    renders = list(rust_blocks_after(source, 'impl RenderOnce for ' + owner + ' '))
    if len(renders) != 1:
        return None
    body = renders[0]
    declarations = list(re.finditer(
        r'\blet\s+mut\s+' + re.escape(binding) + r'\s*=\s*(?:gpui::)?div\(\)', body))
    if len(declarations) != 1:
        return None
    gap = None
    for name, args in builder_chain_methods(body, declarations[0].end()):
        if name in ('gap', 'gap_y'):
            value = re.fullmatch(r'\s*px\((\d+(?:\.\d*)?)\)\s*', args)
            gap = float(value.group(1)) if value else None
    return gap


def indicator_padding_from(source):
    """Read Alert indicator padding from its owning builder chain."""
    source = mask_comments(source)
    candidate_source = mask_literals(source)
    padding_args = re.compile(r'\A\s*px\((\d+(?:\.\d*)?)\.\)\s*\Z')
    selector_args = re.compile(
        r'\A\s*\|\|\s*"alert-indicator"\s*\.to_owned\(\)\s*\Z')
    for opening in re.finditer(r'(?<![A-Za-z0-9_])(?:gpui::)?div\(\)',
                               candidate_source):
        padding = None
        owns_indicator = False
        for name, args in builder_chain_methods(source, opening.end()):
            if name == 'debug_selector' and selector_args.fullmatch(args):
                owns_indicator = True
            if name == 'p':
                match = padding_args.fullmatch(args)
                if match:
                    padding = float(match.group(1))
        if owns_indicator:
            return padding
    return None


def alert_indicator_padding(path):
    """File adapter: read the indicator padding out of alert.rs."""
    try:
        source = read_path(path)
    except OSError:
        return None
    return indicator_padding_from(source)


def checkbox_control_radius_from(source):
    """Read the checkbox control radius from its final wiring.

    The control rounds through a local binding shared by the animated
    background layer and the `.rounded(...)` clip. All three parts must be
    present, each on its own structural boundary:

    - the `let control_radius = if self.is_round {..}` binding, whose round
      arm halves the box -- documented shape semantics, which an instance
      radius must not replace -- and whose brace-matched plain arm resolves
      the `util` helper *behind* the instance radius, closed by the
      statement's `;`;
    - the `let mut boxel = gpui::div()` builder chain, owned by its
      `element_id::scoped(&self.id, "control")` id;
    - a `.rounded(control_radius)` method on that same chain, so a foreign
      `.rounded(control_radius)` elsewhere in the file cannot stand in.

    The helper is resolved by reading `util`, so a retuned scale cannot go
    stale here.
    """
    src = strip_cfg_test(source)
    header = re.search(r'\blet control_radius = if self\.is_round \{', src)
    if not header:
        return None
    round_end = _balanced_block_end(src, header.end() - 1)
    if round_end is None:
        return None
    if 'box_px / 2.0' not in src[header.end():round_end - 1]:
        return None
    else_head = re.compile(r'\s*else \{').match(src, round_end)
    if not else_head:
        return None
    else_end = _balanced_block_end(src, else_head.end() - 1)
    if else_end is None:
        return None
    # Comments are blanked and whitespace collapsed, so the resolved
    # expression can wrap without the reader following it into prose.
    plain = re.sub(r'\s+', ' ', mask_comments(src[else_head.end():else_end - 1]))
    helper = re.fullmatch(
        r'\s*self\.radius\s*\.unwrap_or_else\(\|\|\s*crate::util::(\w+_radius)\(cx\)\)\s*',
        plain) or re.fullmatch(r'\s*crate::util::(\w+_radius)\(cx\)\s*', plain)
    if not helper or not re.compile(r'\s*;').match(src, else_end):
        return None
    declarations = list(re.finditer(r'\blet mut boxel = (?:gpui::)?div\(\)', src))
    if len(declarations) != 1:
        return None
    owns_control = False
    rounds_binding = False
    for name, args in builder_chain_methods(src, declarations[0].end()):
        owns_control |= name == 'id' and \
            args.strip() == 'element_id::scoped(&self.id, "control")'
        rounds_binding |= name == 'rounded' and args.strip() == 'control_radius'
    if not (owns_control and rounds_binding):
        return None
    return helper_px(helper.group(1))


def checkbox_control_radius(path):
    """File adapter: read the checkbox control radius out of checkbox.rs."""
    try:
        source = read_path(path)
    except OSError:
        return None
    return checkbox_control_radius_from(source)


_CANVAS_CALL = re.compile(
    r'\A\s*&self\.id,\s*check_stroke,\s*reduce_motion,\s*'
    r'px\((\d+(?:\.\d*)?)\.\)\s*,\s*accent_foreground,?\s*\Z')

# The canvas may instead be the indicator box minus the documented inset:
# `icon_px - px(2.)` keeps v3's `size-2.5`-in-`size-3` proportion at every
# size step. The inset is captured and subtracted from the Md indicator.
_CANVAS_INSET = re.compile(
    r'\A\s*&self\.id,\s*check_stroke,\s*reduce_motion,\s*'
    r'icon_px\s*-\s*px\((\d+(?:\.\d*)?)\.\)\s*,\s*accent_foreground,?\s*\Z')


def checkbox_checkmark_canvas_from(source):
    """Read the checkmark canvas size from the `check_layer` call.

    v3 sizes the checkmark slot (`size-2.5`) inside the `size-3` indicator,
    so ours is the `size:` argument of `check_layer`, not `icon_px` itself.
    The wrapper is found structurally: the one `div()` chain that carries
    `.size(icon_px)` must hand exactly one `child` to `check_layer`, whose
    arguments are the checkmark tween wiring ending in the canvas literal.
    """
    src = strip_cfg_test(source)
    if 'fn mark_metrics(' in src:
        bodies = list(rust_blocks_after(src, 'fn mark_metrics('))
        metrics = checkbox_md_metrics(src)
        if len(bodies) != 1 or not metrics:
            return None
        match = re.fullmatch(
            r'\s*let \(edge, indicator, _\) = self\.size\.metrics\(\);\s*'
            r'let edge = self\.control_size\.unwrap_or\(edge\);\s*'
            r'let mark = self\.checkmark_size\.unwrap_or\(indicator - px\(([\d.]+)\)\)\.min\(edge\);\s*'
            r'\(edge, indicator\.min\(edge\), mark\)\s*', bodies[0])
        code = mask_literals(mask_comments(src))
        if not match or 'let (box_px, icon_px, mark) = self.mark_metrics();' not in code or not re.search(
                r'\.size\(icon_px\.max\(mark\)\)\s*\.flex\(\)\s*\.items_center\(\)\s*\.justify_center\(\)\s*'
                r'\.child\(check_layer\(\s*&self\.id,\s*check_stroke,\s*reduce_motion,\s*mark,\s*accent_foreground,\s*\)\)', code):
            return None
        return min(metrics[0], metrics[1] - float(match[1]))
    wrapper = None
    for opening in re.finditer(r'(?<![A-Za-z0-9_])(?:gpui::)?div\(\)', src):
        chain = list(builder_chain_methods(src, opening.end()))
        if not any(name == 'size' and args.strip() == 'icon_px'
                   for name, args in chain):
            continue
        if wrapper is not None:
            return None
        wrapper = chain
    if wrapper is None:
        return None
    children = [args.strip() for name, args in wrapper if name == 'child']
    if len(children) != 1 or not children[0].startswith('check_layer(') \
            or not children[0].endswith(')'):
        return None
    call = _CANVAS_CALL.fullmatch(
        children[0][len('check_layer('):-1])
    if call:
        return float(call.group(1))
    inset = _CANVAS_INSET.fullmatch(
        children[0][len('check_layer('):-1])
    if not inset:
        return None
    metrics = checkbox_md_metrics(src)
    return metrics[1] - float(inset.group(1)) if metrics else None


def checkbox_checkmark_canvas(path):
    """File adapter: read the checkmark canvas size out of checkbox.rs."""
    try:
        source = read_path(path)
    except OSError:
        return None
    return checkbox_checkmark_canvas_from(source)


@functools.lru_cache(maxsize=None)
def strip_cfg_test(source):
    """Remove balanced `#[cfg(test)]` modules without truncating production."""
    source = mask_comments(source)
    searchable = mask_literals(source)
    while True:
        match = re.search(r'(?m)^[ \t]*#\[cfg\(test\)\]', searchable)
        if not match:
            return source
        opening = searchable.find('{', match.end())
        end = _balanced_block_end(source, opening) if opening >= 0 else None
        if end is None:
            raise ValueError('unterminated cfg(test) block')
        source = source[:match.start()] + source[end:]
        searchable = searchable[:match.start()] + searchable[end:]


_AVATAR_FONT_ASSIGN = re.compile(
    r'(?<![A-Za-z0-9_])let\s+font\s*=\s*if\s+self\.large\s*'
    r'\{\s*px\((\d+(?:\.\d*)?)\.\)\s*\}\s*'
    r'(?:else\s+if\s+self\.small\s*\{\s*px\((\d+(?:\.\d*)?)\.\)\s*\}\s*)?'
    r'else\s*\{\s*px\((\d+(?:\.\d*)?)\.\)\s*\}')


def tag_leading(path, size):
    """Read the size metric only while the production tag builder applies it."""
    try:
        source = mask_literals(strip_cfg_test(read_path(path)))
    except OSError:
        return None
    renders = list(rust_blocks_after(source, 'impl RenderOnce for TagGroup'))
    metrics = list(rust_blocks_after(source, 'fn metrics('))
    if len(renders) != 1 or len(metrics) != 1:
        return None
    binding = r'let\s+\(pad_x,\s*pad_y,\s*text_size,\s*leading\)\s*=\s*Self::metrics\(self.size\)'
    chip = re.search(r'let mut chip = div\(\)(.*?);', renders[0], re.S)
    if not re.search(binding, renders[0]) or not chip or not re.search(r'\.line_height\(leading\)', chip.group(1)):
        return None
    value = re.search(r'Size::' + re.escape(size) + r'\s*=>\s*\(\s*(?:px\([0-9.]+\),\s*){3}px\(([0-9.]+)\)', metrics[0])
    return float(value.group(1)) if value else None


def avatar_fallback_text_from(source, large):
    """Read Avatar fallback text from the production RenderOnce binding."""
    source = mask_literals(strip_cfg_test(source))
    match = re.search(r'\bimpl\s+RenderOnce\s+for\s+Avatar\b[^\{]*\{', source)
    if not match:
        return None
    end = _balanced_block_end(source, match.end() - 1)
    if end is None:
        return None
    body = source[match.end():end - 1]
    match = _AVATAR_FONT_ASSIGN.search(body)
    if not match:
        return None
    # `large` is True (Lg), False (Md) or 'sm'. An Sm step the source does
    # not spell is unreadable, never silently the Md value.
    value = match.group(1 if large is True else 2 if large == 'sm' else 3)
    return float(value) if value is not None else None


def avatar_fallback_text(path, large):
    """File adapter: read Avatar fallback text size out of avatar.rs."""
    try:
        source = read_path(path)
    except OSError:
        return None
    return avatar_fallback_text_from(source, large)


# Every check above is a number, and a control can match all of them and still
# be invisible: the radio measured 16px at radius 8 while painting a background
# v3 never uses, so an unselected option disappeared into the panel behind it.
#
# These compare the *fill token* instead. Each entry names the v3 rule and the
# token it fills with, plus the theme token our source must read for it -- both
# sides are checked, so a rule that stops declaring the token reports stale
# rather than passing.
FILLS = [
    # (css file, css rule, token in that rule, our file, our token expression)
    ('radio', '.radio__control', 'bg-field',
     SRC + 'radio_group.rs', 'colors.field.background'),
    ('radio-group', '.radio-group--secondary .radio__control', 'var(--default)',
     SRC + 'radio_group.rs', 'colors.default.color'),
    # The control reads its variant fill through `cx.colors()` at two sites
    # (the tween target and the resting `.bg(...)`); the needle is the match
    # arm itself, so both owner and argument stay in the evidence.
    ('checkbox', '.checkbox__control', 'bg-field',
     SRC + 'checkbox.rs',
     'herogpui_core::FieldVariant::Primary => cx.colors().field.background'),
    ('checkbox', '.checkbox--secondary .checkbox__control', 'var(--default)',
     SRC + 'checkbox.rs',
     'herogpui_core::FieldVariant::Secondary => cx.colors().default.color'),
    ('input', '.input--secondary', 'var(--default)',
     SRC + 'util.rs', 'FieldVariant::Secondary => colors.default.color'),
    ('input', '.input', 'bg-field',
     SRC + 'util.rs', 'FieldVariant::Primary => colors.field.background'),
    ('textarea', '.textarea', 'bg-field',
     SRC + 'util.rs', 'FieldVariant::Primary => colors.field.background'),
    # The track's fill is a custom property declared on the root, not a
    # `bg-*` utility on the control.
    ('switch', '.switch', 'var(--default)',
     SRC + 'switch.rs', 'colors.default.color'),
    ('switch', '.switch__thumb', 'bg-white',
     SRC + 'switch.rs', 'herogpui_theme::white()'),
    ('slider', '.slider__track', 'bg-default',
     SRC + 'slider.rs', 'default.color'),
    ('slider', '.slider__fill', 'bg-accent',
     SRC + 'slider.rs', 'sem.color'),
    ('slider', '.slider__thumb', 'bg-accent',
     SRC + 'slider.rs', 'sem.color'),
    ('slider', '.slider__thumb::after', 'bg-accent-foreground',
     SRC + 'slider.rs', 'sem.foreground'),
    ('progress-bar', '.progress-bar__track', 'bg-default',
     SRC + 'progress.rs', 'let progress_track_color = colors.default.color'),
    ('progress-bar', '.progress-bar--default', 'var(--default-foreground)',
     SRC + 'progress.rs', 'let progress_fill_color = if self.color == Color::Default'),
    ('progress-circle', '.progress-circle__track-circle',
     'var(--progress-circle-track-stroke)', SRC + 'progress.rs',
     'colors.default.color'),
    ('progress-circle', '.progress-circle--default',
     'var(--default-foreground)', SRC + 'progress.rs',
     'colors.default.foreground'),
    ('input-otp', '.input-otp__slot', 'bg-field',
     SRC + 'input_otp.rs', 'colors.field.background'),
    ('tabs', '.tabs__list-container', 'bg-default',
     SRC + 'tabs.rs', 'colors.default.color'),
    # The one fill v3 dilutes. A skeleton is meant to read as a tint of
    # whatever it sits on, so the `/70` is part of the token rather than a
    # detail: painted solid it came out the full tertiary fill, three points
    # darker than v3 on the light page.
    ('skeleton', '.skeleton', 'bg-surface-tertiary/70',
     SRC + 'skeleton.rs', 'colors.surface_tertiary.alpha(0.7)'),
    # Every floating panel is `bg-overlay`, which is a distinct token from
    # `--surface` -- a panel painted with the surface colour is the right shade
    # in light mode and the wrong one in dark.
    ('select', '.select__popover', 'bg-overlay', SRC + 'select.rs',
     'colors.overlay.background'),
    ('dropdown', '.dropdown__popover', 'bg-overlay', SRC + 'dropdown.rs',
     'colors.overlay.background'),
    ('popover', '.popover', 'bg-overlay', SRC + 'popover.rs',
     'colors.overlay.background'),
    ('tooltip', '.tooltip', 'bg-overlay', SRC + 'tooltip.rs',
     'colors.overlay.background'),
    ('modal', '.modal__dialog', 'bg-overlay', SRC + 'modal.rs',
     'colors.overlay.background'),
    ('drawer', '.drawer__dialog', 'bg-overlay', SRC + 'drawer.rs',
     'colors.overlay.background'),
    # The one floating surface v3 paints with `--surface` rather than
    # `--overlay`. Ours had it the other way round.
    ('toast', '.toast', 'bg-surface', SRC + 'toast.rs',
     'colors.surface.background'),
    # The attached toolbar is the other `--surface` fill: a rounded strip
    # hugging its controls, not a floating panel.
    ('toolbar', '.toolbar--attached', 'bg-surface', SRC + 'toolbar.rs',
     'colors.surface.background'),
    ('alert-dialog', '.alert-dialog__dialog', 'bg-overlay',
     SRC + 'alert_dialog.rs', 'colors.overlay.background'),
    ('autocomplete', '.autocomplete__popover', 'bg-overlay',
     SRC + 'autocomplete.rs', 'colors.overlay.background'),
    ('combo-box', '.combo-box__popover', 'bg-overlay', SRC + 'combo_box.rs',
     'colors.overlay.background'),
    ('date-picker', '.date-picker__popover', 'bg-overlay',
     SRC + 'date_picker.rs', 'colors.overlay.background'),
    ('color-picker', '.color-picker__popover', 'bg-overlay',
     SRC + 'color_picker.rs', 'colors.overlay.background'),
    # Card and Surface share v3's prominence ladder; each fill names its own
    # semantic background, and `transparent` paints nothing (covered by the
    # card/surface style contracts, not a fill).
    ('card', '.card--default', 'bg-surface',
     SRC + 'card.rs', 'colors.surface.background'),
    ('card', '.card--secondary', 'bg-surface-secondary',
     SRC + 'card.rs', 'colors.surface_secondary'),
    ('card', '.card--tertiary', 'bg-surface-tertiary',
     SRC + 'card.rs', 'colors.surface_tertiary'),
    ('surface', '.surface--default', 'bg-surface',
     SRC + 'surface.rs', 'colors.surface.background'),
    ('surface', '.surface--secondary', 'bg-surface-secondary',
     SRC + 'surface.rs', 'colors.surface_secondary'),
    ('surface', '.surface--tertiary', 'bg-surface-tertiary',
     SRC + 'surface.rs', 'colors.surface_tertiary'),
    # The key chip and the inline code chip both fill with `--default`; Kbd's
    # light variant clears it, which the non-numeric contract below guards.
    ('kbd', '.kbd', 'bg-default', SRC + 'kbd.rs', 'colors.default.color'),
    ('typography', '.typography--code', 'bg-default', SRC + 'typography.rs',
     'colors.default.color'),
    # The indicator hangs at `bottom-1` -- 4px above the cell's lower edge,
    # not the 2px a first read of the 3px dot suggests. Both sides are
    # checked: the token in v3's rule and the `.bottom(px(4.))` call in ours.
    ('calendar', '.calendar__cell-indicator', 'bottom-1',
     SRC + 'calendar.rs', '.bottom(px(4.))'),
    ('range-calendar', '.range-calendar__cell-indicator', 'bottom-1',
     SRC + 'range_calendar.rs', '.bottom(px(4.))'),
    # The selected outer cell -- caps included -- paints the soft track fill,
    # and the interior day glyph keeps the button's base `text-foreground`:
    # the port paints no text colour on the interior branch, which its
    # comment states, while a cap's button recolours to
    # `text-accent-foreground`.
    ('range-calendar',
     '.range-calendar__cell[data-selected="true"]:not([data-outside-month="true"])',
     'bg-accent-soft', SRC + 'range_calendar.rs',
     '\n            track = track.bg(accent.soft());'),
    ('range-calendar', '.range-calendar__cell-button', 'text-foreground',
     SRC + 'range_calendar.rs',
     'stays transparent with the base foreground text'),
]


def check_fills():
    """Each control's fill token, in v3's CSS and in ours."""
    rows, bad, stale = [], 0, 0
    for comp, selector, token, path, expr in FILLS:
        css_path = os.path.join(CACHE, comp + '.css')
        body = None
        if os.path.exists(css_path):
            css = read_path(css_path, errors='replace')
            chain = NESTED_SELECTOR_CHAINS.get((comp, selector))
            body = nested_rule_chain(css, chain) if chain else rule_body(css, selector)
        if body is None or token not in body:
            rows.append(('?', selector, token, 'not declared in v3 CSS'))
            stale += 1
            continue
        try:
            src = read_path(path)
        except OSError:
            src = ''
        if expr in src:
            rows.append((' ', selector, token, expr))
        else:
            rows.append(('!', selector, token, 'ours does not read ' + expr))
            bad += 1
    print()
    print('  %-40s %-16s %s' % ('v3 rule', 'v3 fill', 'ours'))
    for mark, selector, token, note in rows:
        print('%s %-40s %-16s %s' % (mark, selector, token, note))
    print('fills compared   : %d' % len(rows))
    print('fills stale      : %d  (v3 no longer declares it -- re-read the rule)'
          % stale)
    print('WRONG FILLS      : %d' % bad)
    return bad, stale


def check_toggle_button_style_contract():
    """Non-numeric ToggleButton CSS tokens that metric checks cannot cover."""
    path = SRC + 'toggle_button.rs'
    src = read_path(path, errors='replace')
    parts = src.split('impl RenderOnce for ToggleButton {', 1)
    render = parts[1].split('// ToggleButtonGroup', 1)[0] if len(parts) == 2 else ''
    checks = [
        ('no border', '.border_1()' not in render),
        ('font-medium', '.font_weight(gpui::FontWeight::MEDIUM)' in render),
        ('default fill', '.bg(colors.default.color)' in render),
        # The hover-fade refactor splits the selected fill in two: the fade's
        # idle color for a selected toggle is `sem.soft()`, and the selected
        # branch keeps `sem.soft()` as its no-fade fallback ahead of the
        # soft-foreground text. Both declarations must be present.
        ('selected soft fill', bool(re.search(
            r'let idle = if is_selected \{\s*sem\.soft\(\)\s*\}', render)) and
         bool(re.search(
            r'e\.bg\(sem\.soft\(\)\)\s*\}\s*else\s*\{\s*e\s*\}\s*;\s*'
            r'e\.text_color\(sem\.soft_foreground\(colors\.foreground\)\)',
            render))),
        ('selected hover', 'colors.accent.soft_hover()' in render),
        ('default hover', 'colors.default.hover()' in render),
        # The press colour is v3's `:active` fill, the colour `:hover` paints.
        # Observed, not read: the pattern over the fade call's shape broke on
        # a parameter-struct refactor. The test renders every variant and
        # asserts the fade's pressed endpoint equals its hover endpoint
        # (including a `hover_bg` override), so the audit only verifies it
        # still exists.
        ('pressed fill', not test_evidence_problems(TestEvidence(
            'src/toggle_button.rs', ['the_pressed_fill_is_the_hover_endpoint']))),
        ('group focus offset', 'ring_if_focused(' in render and '!is_grouped,' in render),
    ]
    print()
    print('toggle button non-numeric styling:')
    for name, ok in checks:
        print('%s %-24s %s' % (' ' if ok else '!', name, 'ok' if ok else 'missing'))
    bad = sum(not ok for _, ok in checks)
    print('TOGGLE STYLE BAD : %d' % bad)
    return bad


def check_pagination_style_contract():
    """Desktop size variants and non-numeric Pagination link styling."""
    css_path = os.path.join(CACHE, 'pagination.css')
    src_path = SRC + 'pagination.rs'
    if not os.path.exists(css_path):
        print('pagination styling: no stylesheet')
        return 1
    css = read_path(css_path, errors='replace')
    src = read_path(src_path, errors='replace')

    base_link = rule_body(css, '.pagination__link') or ''
    sm = re.search(r'\.pagination--sm\s*\{(.*?)(?=\n\.pagination--md)', css, re.S)
    lg = re.search(r'\.pagination--lg\s*\{(.*)\Z', css, re.S)
    blocks = {
        'Sm': sm.group(1) if sm else '',
        'Md': base_link,
        'Lg': lg.group(1) if lg else '',
    }

    def utility_px(body, utility):
        match = re.search(r'(?<![\w:-])' + utility + r'-(\d+(?:\.\d+)?)', body)
        return float(match.group(1)) * 4.0 if match else None

    wants_cell = {
        size: utility_px(body, 'md:size') for size, body in blocks.items()
    }
    wants_padding = {
        'Sm': utility_px(blocks['Sm'], 'px'),
        'Md': utility_px(rule_body(css, '.pagination__link--nav') or '', 'px'),
        'Lg': utility_px(blocks['Lg'], 'px'),
    }

    def rust_size_map(name):
        match = re.search(r'let %s = match self\.size \{(.*?)\n\s*\};' % name, src, re.S)
        body = match.group(1) if match else ''
        values = {}
        for size in ('Sm', 'Md', 'Lg'):
            value = re.search(r'Size::%s\s*=>\s*px\(([\d.]+)\.\)' % size, body)
            values[size] = float(value.group(1)) if value else None
        return values

    got_cell = rust_size_map('cell')
    got_padding = rust_size_map('nav_padding')
    checks = []
    for size in ('Sm', 'Md', 'Lg'):
        checks.append((
            '%s cell' % size,
            wants_cell[size] is not None and wants_cell[size] == got_cell[size],
            wants_cell[size],
            got_cell[size],
        ))
        checks.append((
            '%s nav px' % size,
            wants_padding[size] is not None and wants_padding[size] == got_padding[size],
            wants_padding[size],
            got_padding[size],
        ))
    checks.extend([
        ('no link border', '.border_1()' not in src),
        ('active default fill', '.bg(colors.default.color)' in src),
        ('default hover',
         'let control_hover_bg = self.hover_bg.unwrap_or(colors.default.hover());' in src),
        ('hover feeds pressed',
         'let pressed_bg = control_hover_bg;' in src),
    ])

    print()
    print('pagination variant styling:')
    for row in checks:
        name, ok = row[:2]
        detail = 'ok' if len(row) == 2 else 'v3=%s ours=%s' % (row[2], row[3])
        print('%s %-24s %s' % (' ' if ok else '!', name, detail))
    bad = sum(not row[1] for row in checks)
    print('PAGINATION STYLE BAD : %d' % bad)
    return bad


def tabs_token_binding(src):
    """Whether the Tabs render binds the hover opacity from the layout token.

    The three hover closures alone would still pass if the binding became a
    literal or was shadowed, so the reader masks comments/literals and
    requires the layout assignment with no competing binding.
    """
    masked = mask_comments(mask_literals(src))
    assignments = re.findall(r'let tabs_hover_opacity\s*=\s*([^;]+);', masked)
    return bool(assignments) and all(
        assignment.strip() == 'layout.tabs_hover_opacity'
        for assignment in assignments
    )


def tabs_hover_sites(src):
    """The tab hover closures that dim through the `tabs_hover_opacity` token.

    v3 hardcodes `opacity-70`; this port names it on `LayoutTheme`, so the
    reader follows the token, not the old literal.
    """
    return re.findall(
        r'\.hover\(move \|(\w+)\| \1\.opacity\(tabs_hover_opacity\)\)',
        mask_comments(mask_literals(src)))


def tabs_token_default(layout_src):
    """The `tabs_hover_opacity` default literal from `LayoutTheme::common`."""
    layout_src = mask_comments(mask_literals(layout_src))
    common = re.search(r'fn common\(\) -> Self \{(.*?)\n    \}', layout_src, re.S)
    body = common.group(1) if common else ''
    match = re.search(r'tabs_hover_opacity:\s*([\d.]+)\s*,', body)
    return float(match.group(1)) if match else None


def check_tabs_style_contract():
    """Non-numeric Tabs hover and overflow-chevron styling."""
    css_path = os.path.join(CACHE, 'tabs.css')
    src_path = SRC + 'tabs.rs'
    if not os.path.exists(css_path):
        print('tabs styling: no stylesheet')
        return 1
    css = read_path(css_path, errors='replace')
    src = read_path(src_path, errors='replace')
    tab = re.search(r'/\* Individual tab \*/\s*\.tabs__tab\s*\{(.*?)(?=\n/\* Tab separator)',
                    css, re.S)
    arrows = re.search(
        r'> \.tabs__list-container__scroll-prev,\s*'
        r'> \.tabs__list-container__scroll-next\s*\{(.*?)(?=\n\s*/\* Chevron position)',
        css,
        re.S,
    )
    tab_css = tab.group(1) if tab else ''
    arrow_css = arrows.group(1) if arrows else ''
    arrow_parts = src.split('let mut arrow =', 1)
    if len(arrow_parts) != 2:
        arrow_parts = src.split('let arrow =', 1)
    arrow_src = arrow_parts[1].split('let container_radius', 1)[0] if len(arrow_parts) == 2 else ''
    layout_src = read_path(LAYOUT, errors='replace')
    hover_default = tabs_token_default(layout_src)
    masked = mask_comments(mask_literals(src))
    hover_fade_count = masked.count('crate::anim::hover_fade(')
    primary_tab_hover = hover_fade_count >= 2 and 'tab_overlay' in masked
    secondary_tab_hover = hover_fade_count >= 2 and 'tab_overlay' in masked
    binding = tabs_token_binding(src)
    checks = [
        ('tab hover opacity', 'opacity-70' in tab_css and primary_tab_hover
         and secondary_tab_hover and binding and hover_default == 0.7),
        ('shared scroll shadow',
         'crate::scroll_shadow::ScrollShadow::new' in masked
         and '.size(px(64.))' in masked
         and '.hide_scroll_bar(true)' in masked
         and '.scroll_handle(scroll.clone())' in masked
         and '.fill_axis(true)' in masked),
        ('chevron transparent fill', bool(arrow_src) and
         'bg-transparent' in arrow_css and '.alpha(0.0)' in arrow_src),
        ('chevron hover opacity', 'opacity-70' in arrow_css and binding and
         'crate::anim::hover_fade(' in arrow_src
         and hover_default == 0.7),
    ]
    print()
    print('tabs non-numeric styling:')
    for name, ok in checks:
        print('%s %-24s %s' % (' ' if ok else '!', name, 'ok' if ok else 'missing'))
    bad = sum(not ok for _, ok in checks)
    print('TABS STYLE BAD : %d' % bad)
    return bad


def check_toolbar_style_contract():
    """Non-numeric Toolbar attached chrome that metric checks cannot cover."""
    path = SRC + 'toolbar.rs'
    src = read_path(path, errors='replace')
    parts = src.split('if self.is_attached {', 1)
    attached = parts[1].split('el = el.track_focus', 1)[0] if len(parts) == 2 else ''
    # Dark mode's `shadow-overlay` is an inset 1px hairline, which
    # `overlay_hairline` draws as a border (see token_audit.py): the one border
    # an attached toolbar may carry, and only when the theme sets it.
    hairline = re.compile(
        r'\.when_some\(cx\.layout\(\)\.overlay_hairline,\s*\|el, hairline\|\s*\{\s*'
        r'el\.border\(cx\.layout\(\)\.border_width\)\.border_color\(hairline\)\s*\}\)')
    checks = [
        # `.toolbar--attached` applies `shadow-overlay`; the overlay shadow is
        # what separates a floating surface in light mode.
        ('attached overlay shadow',
         bool(attached) and '.shadow(overlay_shadow)' in attached),
        # v3 gives a floating panel no border, and this toolbar drew one.
        ('no attached border',
         '.border_1()' not in src
         and '.border_color' not in hairline.sub('', attached)),
        ('dark overlay hairline', bool(attached) and bool(hairline.search(attached))),
        # `.toolbar--vertical` is `grid-flow-row items-start justify-start`: a
        # column whose controls hug the start edge, while the base `.toolbar`
        # rule's centered cross axis stays with the horizontal toolbar.
        ('vertical start alignment',
         'Orientation::Vertical => el.flex_col().items_start().justify_start()' in src
         and 'Orientation::Horizontal => el.flex_row().items_center()' in src),
    ]
    print()
    print('toolbar non-numeric styling:')
    for name, ok in checks:
        print('%s %-24s %s' % (' ' if ok else '!', name, 'ok' if ok else 'missing'))
    bad = sum(not ok for _, ok in checks)
    print('TOOLBAR STYLE BAD : %d' % bad)
    return bad


def check_card_style_contract():
    """Non-numeric Card root and transparent-variant styling."""
    css_path = os.path.join(CACHE, 'card.css')
    src_path = SRC + 'card.rs'
    if not os.path.exists(css_path):
        print('card styling: no stylesheet')
        return 1
    css = read_path(css_path, errors='replace')
    src = read_path(src_path, errors='replace')
    root = rule_body(css, '.card') or ''
    transparent = rule_body(css, '.card--transparent') or ''
    render = src.split('impl RenderOnce for Card {', 1)
    render = render[1].split('/// Card header section', 1)[0] if len(render) == 2 else ''
    checks = [
        # `.card` is `overflow-visible`; the port must not clip its parts.
        ('root stays overflow visible',
         'overflow-visible' in root and '.overflow_hidden' not in src),
        # `card--transparent` is `border-none bg-transparent shadow-none`: the
        # variant branch adds nothing and the shadow gate skips it.
        ('transparent paints no fill',
         'bg-transparent' in transparent
         and 'CardVariant::Transparent => el,' in render),
        ('transparent has no border',
         'border-none' in transparent
         and '.border(' not in src and '.border_1()' not in src),
        ('transparent carries no shadow',
         'shadow-none' in transparent
         and render.count('self.variant != CardVariant::Transparent') == 1),
        ('other variants read the surface shadow',
         'shadow-surface' in root
         and '.shadow(layout.surface_shadow.clone())' in render),
    ]
    print()
    print('card non-numeric styling:')
    for name, ok in checks:
        print('%s %-32s %s' % (' ' if ok else '!', name, 'ok' if ok else 'missing'))
    bad = sum(not ok for _, ok in checks)
    print('CARD STYLE BAD : %d' % bad)
    return bad


def check_surface_style_contract():
    """Non-numeric Surface root, zero defaults and transparent variant."""
    css_path = os.path.join(CACHE, 'surface.css')
    src_path = SRC + 'surface.rs'
    if not os.path.exists(css_path):
        print('surface styling: no stylesheet')
        return 1
    css = read_path(css_path, errors='replace')
    src = read_path(src_path, errors='replace')
    root = rule_body(css, '.surface') or ''
    transparent = rule_body(css, '.surface--transparent') or ''
    constructor = src.split('impl Surface {', 1)
    constructor = (
        constructor[1].split('impl Default for Surface', 1)[0]
        if len(constructor) == 2 else ''
    )
    checks = [
        # `.surface` is only `relative text-foreground`: no padding, gap,
        # radius or border utility is declared on the root.
        ('strict root (relative text-foreground)',
         'relative' in root and 'text-foreground' in root
         and not re.search(r'[gp]-\d|rounded|border', root)),
        ('zero default padding', 'padding: px(0.)' in constructor),
        ('zero default gap', 'gap: px(0.)' in constructor),
        # `surface--transparent` is only `bg-transparent`; the old port drew a
        # border and a radius here, and the docs examples' outline comes from
        # their own className.
        ('transparent paints nothing',
         'bg-transparent' in transparent
         and 'SurfaceVariant::Transparent => el' in src
         and '.border(' not in src and '.border_1()' not in src
         and '.rounded' not in src),
    ]
    print()
    print('surface non-numeric styling:')
    for name, ok in checks:
        print('%s %-32s %s' % (' ' if ok else '!', name, 'ok' if ok else 'missing'))
    bad = sum(not ok for _, ok in checks)
    print('SURFACE STYLE BAD : %d' % bad)
    return bad


def check_kbd_typography_style_contract():
    """Non-numeric Kbd and Typography styling the metric rows cannot read.

    Kbd's old port invented a mono family, a border and a field shadow v3's
    `.kbd` never declares, and the light variant is distinguished *only* by
    clearing the background. Typography's honest paint limitations
    (`tracking-tight`, `text-justify`) and the code chip must stay exactly
    that -- a fallback, not a silently dropped style.
    """
    kbd_css = rule_body(io.open(os.path.join(CACHE, 'kbd.css'), encoding='utf-8',
                                errors='replace').read(), '.kbd') or ''
    kbd_src = read_path(SRC + 'kbd.rs', errors='replace')
    kbd_render = kbd_src.split('impl RenderOnce for Kbd {', 1)
    kbd_render = kbd_render[1] if len(kbd_render) == 2 else ''
    typo_css = io.open(os.path.join(CACHE, 'typography.css'), encoding='utf-8',
                       errors='replace').read()
    typo_src = read_path(SRC + 'typography.rs', errors='replace')
    checks = [
        ('kbd base has no border', 'border' not in kbd_css
         and '.border(' not in kbd_render and '.border_' not in kbd_render),
        ('kbd base has no shadow', 'shadow' not in kbd_css
         and '.shadow(' not in kbd_render),
        ('kbd has no mono family', 'font_family' not in kbd_render
         and 'MONO_FONT' not in kbd_src),
        ('kbd medium muted text', '.font_weight(gpui::FontWeight::MEDIUM)' in kbd_render
         and '.text_color(colors.muted)' in kbd_render),
        ('kbd nowrap', '.whitespace_nowrap()' in kbd_render),
        ('kbd light clears the fill only',
         'KbdVariant::Light => el.bg(gpui::transparent_black())' in kbd_render),
        ('v3 kbd word-spacing (port limitation)', 'word-spacing' in kbd_css),
        ('typography default/muted colors',
         'TextColor::Default => colors.foreground' in typo_src
         and 'TextColor::Muted => colors.muted' in typo_src),
        ('typography justify falls back to start',
         'TextAlign::Start | TextAlign::Justify => el.text_left()' in typo_src),
        ('typography headings semibold',
         'Self::H1 | Self::H2 | Self::H3 | Self::H4 | Self::H5 | Self::H6'
         ' => FontWeight::Semibold' in typo_src),
        ('typography code is mono', 'font_family(MONO_FONT)' in typo_src),
        ('typography truncate wired', 'el = el.truncate()' in typo_src),
        ('typography prose foreground', 'text_color(cx.colors().foreground)' in typo_src),
        ('v3 heading tracking-tight (port limitation)',
         'tracking-tight' in (rule_body(typo_css, '.typography--h1') or '')),
    ]
    print()
    print('kbd/typography non-numeric styling:')
    for name, ok in checks:
        print('%s %-38s %s' % (' ' if ok else '!', name, 'ok' if ok else 'missing'))
    bad = sum(not ok for _, ok in checks)
    print('KBD/TYPO STYLE BAD : %d' % bad)
    return bad


def check_color_picker_style_contract():
    """ColorPicker's asymmetric padding must survive its zoom refinement."""
    css = io.open(os.path.join(CACHE, 'color-picker.css'),
                  encoding='utf-8', errors='replace').read()
    src = read_path(SRC + 'color_picker.rs')
    checks = [
        ('base asymmetric padding', 'px-2 pt-2 pb-3' in css and
         '.px(px(8.))' in src and '.pt(px(8.))' in src and '.pb(px(12.))' in src),
        ('animated asymmetric padding', 'padding_x: Some(px(8.))' in src and
         'padding_top: Some(px(8.))' in src and 'padding_bottom: Some(px(12.))' in src),
    ]
    print()
    print('color picker non-numeric styling:')
    for name, ok in checks:
        print('%s %-28s %s' % (' ' if ok else '!', name, 'ok' if ok else 'missing'))
    bad = sum(not ok for _, ok in checks)
    print('COLOR PICKER STYLE BAD : %d' % bad)
    return bad


def coverage():
    """Every metric v3 declares, and whether `CHECKS` compares it.

    `CHECKS` is hand-written -- each row has to name where in the Rust the
    metric lives -- so the audit can only be as complete as the list, and
    nothing said how complete that was. This reads the sheets instead: every
    rule, every measurable utility in it, resolved through the same scales. What
    it reports is the audit's own coverage, which is the honest denominator.
    """
    checked = {(c, sel, metric) for c, sel, metric, *_ in CHECKS}
    rows = []
    # A declared *zero* is a reset, not a metric: `min-h-0`, `mt-0`, `p-0` and
    # `rounded-none` say "no minimum", "no margin", "no padding", which is what
    # an element that never sets them already does. Counting them as unchecked
    # geometry would put 38 rows on the list that no code can satisfy or fail.
    resets = 0
    for name in sorted(os.listdir(CACHE)):
        if not name.endswith('.css') or name in ('variables.css', 'utilities.css',
                                                  'shared_theme.css'):
            continue
        comp = name[:-4]
        css = io.open(os.path.join(CACHE, name), encoding='utf-8', errors='replace').read()
        # The denominator is the same direct class-rule inventory used by the
        # original audit. The structural reader supplies those root bodies,
        # while nested parts are covered by their explicit CHECKS rows; keeping
        # the scopes separate prevents every internal descendant from becoming
        # a new, unowned coverage claim.
        simple_selector = re.compile(
            r'^\.[a-z0-9_-]+(?:__[a-z0-9-]+)?(?:--[a-z0-9-]+)?$')
        root_rules = coverage_rule_bodies(css, roots_only=True)
        first_bodies = {}
        for selector, body in root_rules:
            first_bodies.setdefault(selector, body)
        for selector, _body in root_rules:
            if not simple_selector.fullmatch(selector):
                continue
            body = first_bodies[selector]
            for metric, value in sorted(measure(body).items()):
                if value == 0.0 and (comp, selector, metric) not in checked:
                    resets += 1
                    continue
                rows.append((comp, selector, metric, value,
                             (comp, selector, metric) in checked))
    excused = [r for r in rows if not r[4] and (r[0], r[1], r[2]) in COVERED_ELSEWHERE]
    todo = [r for r in rows
            if not r[4] and (r[0], r[1], r[2]) not in COVERED_ELSEWHERE]
    if '--all' in sys.argv:
        for comp, selector, metric, value, ok in rows:
            reason = COVERED_ELSEWHERE.get((comp, selector, metric))
            mark = ' ' if ok else ('~' if reason else '!')
            print('%s %-22s %-24s %-7s %-6g %s'
                  % (mark, comp, selector, metric, value, reason or ''))
    else:
        by_comp = {}
        for comp, sel, metric, _v, ok in rows:
            have, total = by_comp.get(comp, (0, 0))
            done = ok or (comp, sel, metric) in COVERED_ELSEWHERE
            by_comp[comp] = (have + (1 if done else 0), total + 1)
        print('  %-24s %s' % ('sheet', 'checked / declared'))
        for comp in sorted(by_comp, key=lambda c: by_comp[c][1] - by_comp[c][0], reverse=True):
            have, total = by_comp[comp]
            mark = ' ' if have == total else '!'
            print('%s %-24s %d / %d' % (mark, comp, have, total))
    print()
    print('metrics v3 declares : %d' % len(rows))
    print('compared by CHECKS  : %d' % (len(rows) - len(todo) - len(excused)))
    print('declared resets     : %d  (a `-0` utility is not a metric)' % resets)
    print('covered elsewhere   : %d  (%s)'
          % (len(excused), ', '.join(sorted({r for r in COVERED_ELSEWHERE.values()}))))
    print('UNCHECKED           : %d  (--all lists them)' % len(todo))
    if not rows:
        sys.stderr.write('design_audit: parsed 0 CSS metrics from %s\n' % CACHE)
        return 2
    return 0


def self_test():
    """Exercise the structural readers with positive and red fixtures."""
    failures = []

    def expect(condition, message):
        if not condition:
            failures.append(message)

    shared = read_path(SRC + 'util.rs')
    select = read_path(SRC + 'select.rs')
    expect(responsive_metric(select, 'select_height', shared) == 36., 'desktop select height')
    expect(responsive_metric(select.replace('.min_h(h)', '.min_h(height)'), 'select_height', shared) is None,
           'a disconnected select height must be unreadable')
    expect(responsive_metric(select, 'select_text', shared.replace('FIELD_HEIGHT, FIELD_TEXT', 'FIELD_HEIGHT, other')) is None,
           'a disconnected desktop text token must be unreadable')
    checkbox = read_path(SRC + 'checkbox.rs')
    expect(checkbox_checkmark_canvas_from(checkbox.replace('indicator - px(2.)', 'indicator - px(3.)')) == 9.,
           'checkmark inset must resolve through the actual metric')
    expect(checkbox_checkmark_canvas_from(checkbox.replace('icon_px.max(mark)', 'icon_px')) is None,
           'an unrecognised checkmark wrapper must be unreadable')

    picker = ('impl ColorSwatchPicker {\n' + ' ' * 700 +
              'pub fn other() -> Self { Self {\nsize: SizeXl::Sm,\n} }\n'
              'pub fn new() -> Self { Self {\nsize: SizeXl::Md,\nshape: SwatchShape::Circle,\n} }\n}')
    expect(swatch_picker_default_from(picker, 'size') == 'Md', 'read the constructor after long sibling methods')
    expect(swatch_picker_default_from(picker.replace('size: SizeXl::Md,', ''), 'size') is None,
           'a sibling cannot supply a missing picker default')
    expect(swatch_picker_default_from(picker.replace('SwatchShape::Circle', 'other'), 'shape') is None,
           'a computed picker default must remain unreadable')
    nested = picker.replace('size: SizeXl::Md,', 'child: Item {\nsize: SizeXl::Md,\n},')
    expect(swatch_picker_default_from(nested, 'size') is None, 'a child cannot supply the picker size')

    # Named radius expressions and viewport floors introduced by v3.2.7.
    expect(measure('--avatar-radius: calc(var(--radius) * 2);').get('radius') == 16., 'avatar custom radius')
    expect('radius' not in measure('--other-radius: calc(var(--radius) * 2);'), 'unrelated variable cannot satisfy avatar radius')
    expect(measure('border-radius: min(32px, calc(var(--radius-2xl) + var(--spacing) * 1.5));').get('radius') == 22., 'nested picker radius')
    expect('radius' not in measure('border-radius: min(32px, calc(var(--unknown-2xl) + var(--spacing) * 1.5));'), 'unknown radius must remain unreadable')
    expect(measure('min-width: min(calc(var(--spacing) * 55), 100%, calc(100svw - 2rem));').get('min_w') == 220., 'viewport minimum')
    expect(measure('@apply gap-x-1.5 sm:gap-y-0;').get('gap_x') == 6., 'horizontal toast gap')

    header = read_path(SRC + 'calendar_view.rs')
    expect(re.search(CALENDAR_HEADER_PX, header) is not None, 'shared calendar panel inset')
    expect(re.search(CALENDAR_HEADER_PX, header.replace('.px(px(', '.py(px(') + '\nother.px(px(2.));') is None,
           'a vertical inset and unrelated padding cannot satisfy the calendar header')

    dropdown_min = next(row[5] for row in CHECKS if row[3] == 'Dropdown menu min width')
    dropdown_source = read_path(SRC + 'dropdown.rs')
    expect(re.search(dropdown_min, dropdown_source) is not None, 'dropdown minimum must follow its actual builder')
    expect(re.search(dropdown_min, dropdown_source.replace('.min_w(self.panel_min_width', '.max_w(self.panel_min_width')) is None, 'a disconnected dropdown minimum must fail')

    def indicator(source):
        return 'alert = alert.child(\n' + source + ');\n'

    drifted = indicator(
        '    // `.alert__indicator` is a `p-1` box\n'
        '    gpui::div().flex().items_center().justify_center()\n'
        '        .flex_shrink_0().p(px(4.))\n'
        '        .debug_selector(|| "alert-indicator".to_owned())\n'
        '        .child(indicator_glyph),\n'
    )
    pre_fix = re.compile(
        r'`\.alert__indicator` is a `p-1` box[\s\S]{0,160}?'
        r'\.p\(px\((\d+(?:\.\d*)?)\.\)\)')
    expect(pre_fix.search(drifted) is not None,
           'the drifted fixture must reproduce the old window match')
    expect(indicator_padding_from(drifted) == 4.0,
           'a moved padding call must remain readable')

    selector_first = indicator(
        '    gpui::div().debug_selector(|| "alert-indicator".to_owned())\n'
        '        .p(px(4.)).child(indicator_glyph),\n')
    unprefixed = indicator(
        '    div().p(px(4.))\n'
        '        .debug_selector(|| "alert-indicator".to_owned())\n'
        '        .child(indicator_glyph),\n')
    missing = indicator(
        '    gpui::div()\n'
        '        .debug_selector(|| "alert-indicator".to_owned())\n'
        '        .child(indicator_glyph),\n')
    commented = indicator(
        '    // gpui::div().p(px(4.))\n'
        '    gpui::div()\n'
        '        .debug_selector(|| "alert-indicator".to_owned())\n'
        '        .child(indicator_glyph),\n')
    block_commented = indicator(
        '    /* outer comment\n'
        '       /* nested comment */\n'
        '       gpui::div().p(px(4.))\n'
        '           .debug_selector(|| "alert-indicator".to_owned())\n'
        '    */\n'
        '    gpui::div()\n'
        '        .debug_selector(|| "alert-indicator".to_owned())\n'
        '        .child(indicator_glyph),\n')
    nested = indicator(
        '    gpui::div()\n'
        '        .debug_selector(|| "alert-indicator".to_owned())\n'
        '        .child(gpui::div().p(px(8.))),\n')
    parent = indicator(
        '    gpui::div().p(px(8.))\n'
        '        .child(gpui::div()\n'
        '            .debug_selector(|| "alert-indicator".to_owned())\n'
        '            .child(indicator_glyph)),\n')
    marker_in_parent = indicator(
        '    gpui::div()\n'
        '        .debug_selector(|| { "alert-indicator".to_owned() })\n'
        '        .p(px(8.)).child(indicator_glyph),\n')
    other_chain = (
        'let other = gpui::div().p(px(8.));\n' +
        indicator(
            '    gpui::div()\n'
            '        .debug_selector(|| "alert-indicator".to_owned())\n'
            '        .child(indicator_glyph),\n'))
    literal_indicator = (
        'let docs = r#"gpui::div().p(px(9.))'
        '.debug_selector(|| "alert-indicator".to_owned())"#;\n')
    for name, fixture, expected in (
            ('selector first', selector_first, 4.0),
            ('unprefixed div', unprefixed, 4.0),
            ('drifted', drifted, 4.0)):
        expect(indicator_padding_from(fixture) == expected,
               '%s indicator chain must be readable' % name)
    for name, fixture in (
            ('missing', missing), ('commented', commented),
            ('block comment', block_commented), ('nested', nested),
            ('parent', parent), ('marker in parent closure', marker_in_parent),
            ('other chain', other_chain), ('literal', literal_indicator)):
        expect(indicator_padding_from(fixture) is None,
               '%s indicator fixture must stay unreadable' % name)
    contextual_block = (
        '/* if dropdown_composition {\n'
        '       panel = panel.p(px(99.));\n'
        '   } */\n')
    expect(list(rust_blocks_after(contextual_block, 'if dropdown_composition')) == [],
           'a block-commented contextual builder must stay unreadable')

    metric_fixture = ('let panel_padding = self.panel_padding.unwrap_or('
                      'if dropdown_composition { px(6.) } else { px(4.) });'
                      'panel = panel.p(panel_padding);')
    expect(contextual_metric_from(metric_fixture, 'panel_padding', 'p') == 6.,
           'contextual padding must read the consumed fallback')
    expect(contextual_metric_from(metric_fixture.replace('px(6.)', 'px(9.)'),
                                  'panel_padding', 'p') == 9.,
           'contextual padding must expose metric drift')
    expect(contextual_metric_from(metric_fixture.replace('.p(panel_padding)', '.p(px(6.))'),
                                  'panel_padding', 'p') is None,
           'an unused binding must stay unreadable')
    expect(contextual_metric_from('/*' + metric_fixture + '*/', 'panel_padding', 'p') is None,
           'commented contextual metrics must stay unreadable')

    nested_css = (
        '.slider {\n'
        '  @apply p-1;\n'
        '  &[data-orientation="horizontal"] {\n'
        '    .slider__track {\n'
        '      @apply border-x-[0.75rem] border-x-transparent;\n'
        '      .nested { @apply p-0; }\n'
        '    }\n'
        '  }\n'
        '}\n')
    rules = coverage_rule_bodies(nested_css)
    track = [measure(body) for selector, body in rules
             if selector == '.slider[data-orientation="horizontal"] .slider__track']
    parent_metrics = [measure(body) for selector, body in rules
                      if selector == '.slider']
    expect(measure(rule_body(nested_css, '.slider') or '').get('border_x') is None,
           'rule_body must isolate direct parent declarations')
    expect(len(track) == 1 and track[0].get('border_x') == 12.0,
           'nested slider border must be counted exactly once')
    expect(len(parent_metrics) == 1 and parent_metrics[0].get('p') == SPACING,
           'nested reset must not leak into the parent rule')

    axis_source = (
        'fn render() {\n'
        '    let axis_inset = px(12.);\n'
        '    content = if vertical {\n'
        '        content.top(axis_inset).bottom(axis_inset)\n'
        '    } else {\n'
        '        content.left(axis_inset).right(axis_inset)\n'
        '    };\n'
        '}\n')
    old_axis = re.compile(r'let axis_inset = px\((\d+(?:\.\d*)?)\.\)')
    expect(old_axis.search(axis_source.replace('.left(axis_inset)', '')) is not None,
           'the old global axis match must reproduce its false positive')
    expect(slider_axis_inset_from(axis_source, False) == 12.0,
           'horizontal axis consumption must be readable')
    expect(slider_axis_inset_from(axis_source, True) == 12.0,
           'vertical axis consumption must be readable')
    for use in ('.left(axis_inset)', '.right(axis_inset)'):
        expect(slider_axis_inset_from(axis_source.replace(use, ''), False) is None,
               'removing %s must fail the horizontal axis row' % use)
    for use in ('.top(axis_inset)', '.bottom(axis_inset)'):
        expect(slider_axis_inset_from(axis_source.replace(use, ''), True) is None,
               'removing %s must fail the vertical axis row' % use)
    cross_scope_axis = (
        'fn other() { let axis_inset = px(99.); }\n' +
        'fn render() {\n'
        '    content = if vertical { content.top(axis_inset).bottom(axis_inset) }'
        ' else { content.left(axis_inset).right(axis_inset) };\n'
        '}\n')
    expect(slider_axis_inset_from(cross_scope_axis, False) is None and
           slider_axis_inset_from(cross_scope_axis, True) is None,
           'an axis declaration from another function must not satisfy a row')

    source_with_literals = (
        'let normal = "// /* fake */";\n'
        'let raw = br#"// /* fake */"#;\n'
        '// real line comment\n'
        '/* outer /* nested */ real block */\n'
        'let value = 1;\n')
    comments_masked = mask_comments(source_with_literals)
    literals_masked = mask_literals(comments_masked)
    expect(len(comments_masked) == len(source_with_literals) and
           len(literals_masked) == len(source_with_literals),
           'comment and literal masks must preserve source length')
    expect('"// /* fake */"' in comments_masked and
           'br#"// /* fake */"#' in comments_masked,
           'comment masking must leave normal and raw literal contents alone')
    expect('let value = 1;' in comments_masked and
           'real line comment' not in comments_masked and
           'real block' not in comments_masked,
           'line and nested block comments must be blanked')
    expect('fake' not in literals_masked,
           'normal and byte raw literals must be blanked by the literal mask')

    production = (
        'impl RenderOnce for Avatar {\n'
        '    fn render() {\n'
        '        let font = if self.large { px(16.) } else { px(14.) };\n'
        '    }\n'
        '}\n')
    cfg_first = (
        '#[cfg(test)]\n'
        'mod tests {\n'
        '    let font = if self.large { px(98.) } else { px(97.) };\n'
        '}\n' + production)
    cfg_only = '#[cfg(test)]\nmod tests { let font = if self.large { px(98.) } else { px(97.) }; }\n'
    commented_font = (
        'impl RenderOnce for Avatar {\n'
        '    fn render() {\n'
        '        // let font = if self.large { px(98.) } else { px(97.) };\n'
        '    }\n}\n')
    block_commented_font = (
        'impl RenderOnce for Avatar {\n'
        '    fn render() {\n'
        '        /* outer /* nested */ let font = if self.large { px(98.) } else { px(97.) }; */\n'
        '    }\n}\n')
    parent_font = (
        'impl RenderOnce for Avatar {\n'
        '    fn render() {\n'
        '        let other = if self.large { px(98.) } else { px(97.) };\n'
        '    }\n}\n')
    literal_font = (
        'impl RenderOnce for Avatar {\n'
        '    fn render() {\n'
        '        let docs = r#"let font = if self.large { px(98.) } else { px(97.) };"#;\n'
        '    }\n}\n')
    stepped = production.replace('} else {', '} else if self.small { px(12.) } else {', 1)
    expect(avatar_fallback_text_from(stepped, 'sm') == 12.0 and
           avatar_fallback_text_from(stepped, False) == TEXT['sm'],
           'an Sm fallback step must be read separately from Md')
    expect(avatar_fallback_text_from(production, 'sm') is None,
           'a missing Sm step must be unreadable, not the Md value')
    expect(avatar_fallback_text_from(production, False) == TEXT['sm'] and
           avatar_fallback_text_from(production, True) == TEXT['base'],
           'production Avatar font assignment must be readable')
    expect(avatar_fallback_text_from(cfg_first, False) == TEXT['sm'],
           'production after cfg(test) must remain readable')
    expect(avatar_fallback_text_from(cfg_only, False) is None,
           'cfg(test)-only assignment must stay unreadable')
    for name, fixture in (
            ('commented', commented_font), ('block comment', block_commented_font),
            ('other binding', parent_font), ('literal', literal_font)):
        expect(avatar_fallback_text_from(fixture, False) is None,
               '%s Avatar assignment must stay unreadable' % name)

    for owner, binding in [('ColorField', 'root'), ('DateField', 'el'), ('TimeField', 'root')]:
        def field_fixture(chain, target=owner):
            return ('impl RenderOnce for ' + target + ' { fn render() { '
                    'let mut ' + binding + ' = div()' + chain + '; } }')

        inline = '.flex().flex_col().gap(px(4.))'
        multiline = '.flex()\n .flex_col()\n .gap(px(4.))\n .when(self.full_width, |root| root.w_full())'
        for chain in [inline, multiline]:
            expect(field_wrapper_gap_from(field_fixture(chain), owner, binding) == 4.,
                   owner + ' wrapper gap must survive rustfmt line breaks')
        expect(field_wrapper_gap_from(field_fixture(inline.replace('4.', '8.')), owner, binding) == 8.,
               owner + ' incorrect wrapper gap must remain a mismatch')
        for chain, expected in [
                (inline + '.gap_y(px(8.))', 8.),
                (inline + '.gap_y(px(8.)).gap(px(4.))', 4.),
                (inline + '.gap_x(px(8.))', 4.)]:
            expect(field_wrapper_gap_from(field_fixture(chain), owner, binding) == expected,
                   owner + ' vertical gap must honor the last applicable setter')
        for fixture in [
                field_fixture('.flex().child(div().gap(px(4.)))'),
                field_fixture('.flex() /* .gap(px(4.)) */'),
                field_fixture('.flex(); let other = div().gap(px(4.))'),
                field_fixture(inline, 'OtherField'),
                '#[cfg(test)] mod tests { ' + field_fixture(inline) + ' }',
                'let docs = r#"' + field_fixture(inline) + '"#;']:
            expect(field_wrapper_gap_from(fixture, owner, binding) is None,
                   owner + ' must reject missing, nested, commented, or foreign gaps')

    # The checkbox control rounds through a local binding shared by the
    # animated background layer and the clip, so the reader must find the
    # `is_round` branch, the plain branch's `util` helper, and the apply site
    # on the id'd control chain, and take the helper's value from `util`.
    def control_radius_fixture(else_arm, apply='.rounded(control_radius)',
                               owner_id='.id(element_id::scoped(&self.id, "control"))'):
        return ('let control_radius = if self.is_round {\n'
                '    // `rounded-full` on the control: the fill matches it.\n'
                '    box_px / 2.0\n'
                '} else {\n'
                '    ' + else_arm + '\n'
                '};\n'
                'let mut boxel = gpui::div()\n'
                '    ' + owner_id + '\n'
                '    .flex()\n'
                '    ' + apply + ';\n')

    expect(checkbox_control_radius_from(
               control_radius_fixture('crate::util::mark_radius(cx)')) == 6.0,
           'the checkbox control radius must follow the plain branch to its util helper')
    expect(checkbox_control_radius_from(
               control_radius_fixture('crate::util::key_radius(cx)'))
           == helper_px('key_radius') == 8.0,
           'a retuned checkbox helper must be read from util, not assumed')
    # The plain branch resolves the helper *behind* the instance radius, and
    # the wrapped, commented spelling rustfmt leaves must still read.
    expect(checkbox_control_radius_from(
               control_radius_fixture(
                   '// An instance radius replaces the helper\'s value.\n'
                   '    self.radius\n'
                   '        .unwrap_or_else(|| crate::util::mark_radius(cx))')) == 6.0,
           'the checkbox control radius must follow the override to its helper')
    for fixture in [
            control_radius_fixture(
                'self.radius.unwrap_or_else(|| crate::util::mark_radius(cx))'
            ).replace('box_px / 2.0', 'px(6.)'),
            control_radius_fixture('self.radius.unwrap_or(box_px / 2.0)')]:
        expect(checkbox_control_radius_from(fixture) is None,
               'the checkbox control radius must reject an override that '
               'displaces the documented circle and one that never resolves')
    for fixture in [
            control_radius_fixture('px(6.)'),
            control_radius_fixture('crate::util::mark_radius(cx)',
                                   apply='.rounded(box_px / 2.0)'),
            control_radius_fixture('crate::util::mark_radius(cx)',
                                   apply='.rounded(crate::util::mark_radius(cx))'),
            control_radius_fixture('crate::util::mark_radius(cx)',
                                   apply='// .rounded(control_radius)'),
            control_radius_fixture('crate::util::mark_radius(cx)', owner_id='.flex()'),
            control_radius_fixture('crate::util::mark_radius(cx)',
                                   apply='.rounded(box_px)')
            + '\nfn unrelated() {\n'
            '    let other = gpui::div().rounded(control_radius);\n'
            '}\n']:
        expect(checkbox_control_radius_from(fixture) is None,
               'the checkbox control radius must reject a missing helper or '
               'apply site, a commented-out one, a foreign chain, and an '
               'unrelated .rounded(control_radius) after the control')

    # v3 sizes the checkmark slot itself, so ours is the `size:` argument of
    # `check_layer` inside the `.size(icon_px)` mark box, not the box itself.
    canvas_fixture = ('gpui::div()\n'
                      '    .size(icon_px)\n'
                      '    .flex()\n'
                      '    .child(check_layer(\n'
                      '        &self.id,\n'
                      '        check_stroke,\n'
                      '        reduce_motion,\n'
                      '        px(10.),\n'
                      '        accent_foreground,\n'
                      '    )),\n')
    expect(checkbox_checkmark_canvas_from(canvas_fixture) == 10.0,
           'the checkmark canvas must read the size argument of check_layer')
    expect(checkbox_checkmark_canvas_from(canvas_fixture.replace('px(10.)', 'px(12.)')) == 12.0,
           'a retuned checkmark canvas must be read, not assumed')
    def metrics_fixture(owner, values):
        return ('impl ' + owner + ' {\n'
                '    fn metrics(self) -> (' + ', '.join(['Pixels'] * len(values)) + ') {\n'
                '        match self {\n'
                '            Self::Md => (' + ', '.join('px(%s)' % v for v in values) + '),\n'
                '        }\n'
                '    }\n'
                '}\n')

    inset_fixture = (metrics_fixture('CheckboxSize', ['16.', '12.', '14.'])
                     + canvas_fixture.replace('px(10.)', 'icon_px - px(2.)'))
    expect(checkbox_checkmark_canvas_from(inset_fixture) == 10.0,
           'the checkmark canvas may be the indicator minus the documented inset')
    expect(checkbox_checkmark_canvas_from(inset_fixture.replace('px(2.)', 'px(3.)')) == 9.0,
           'a retuned checkmark inset must be read, not assumed')
    expect(checkbox_checkmark_canvas_from(
        canvas_fixture.replace('px(10.)', 'icon_px - px(2.)')) is None,
        'an inset-form canvas without the Md metrics must stay unreadable')
    for fixture in [
            canvas_fixture.replace('.size(icon_px)', '.size(box_px)'),
            canvas_fixture.replace('px(10.)', 'icon_px'),
            canvas_fixture.replace('px(10.)', '// px(10.)'),
            canvas_fixture.replace('.child(check_layer(', '.child(fill_layer(')]:
        expect(checkbox_checkmark_canvas_from(fixture) is None,
               'the checkmark canvas must reject a foreign wrapper or layer, a '
               'missing literal, and a commented-out one')

    # The Tabs hover dim moved from a hardcoded 0.7 to the
    # `tabs_hover_opacity` token, so the reader must follow the token and
    # reject both the old literal and a different token.
    token_src = (
        'let tabs_hover_opacity = layout.tabs_hover_opacity;\n'
        'tab = tab.hover(move |s| s.opacity(tabs_hover_opacity));\n'
        'tab = tab.hover(move |tab| tab.opacity(tabs_hover_opacity));\n'
    )
    expect(len(tabs_hover_sites(token_src)) == 2,
           'both token-driven tab hover closures must read the token')
    expect(tabs_token_binding(token_src),
           'the tab hover closures must be fed by the layout-token binding')
    expect(not tabs_token_binding(token_src.replace('layout.tabs_hover_opacity', '0.4')),
           'a literal binding must not satisfy the Tabs reader')
    expect(not tabs_token_binding(
        '// let tabs_hover_opacity = layout.tabs_hover_opacity;\n'
        'let tabs_hover_opacity = 0.4;\n'),
        'a commented binding beside a literal must not satisfy the Tabs reader')
    expect('tab.hover(move |s| s.opacity(tabs_hover_opacity))' in token_src
           and 'tab.hover(move |tab| tab.opacity(tabs_hover_opacity))' in token_src,
           'both tab hover branches must be present')
    chevron_only = token_src.replace(
        'tab.hover(move |tab| tab.opacity(tabs_hover_opacity))',
        'arrow.hover(move |arrow| arrow.opacity(tabs_hover_opacity))')
    expect('tab.hover(move |tab| tab.opacity(tabs_hover_opacity))' not in chevron_only,
           'a chevron must not stand in for the secondary tab branch')
    expect(tabs_hover_sites('tab = tab.hover(|s| s.opacity(0.7));\n') == [],
           'the old literal 0.7 closure must not satisfy the token reader')
    expect(tabs_hover_sites('tab = tab.hover(move |s| s.opacity(other_token));\n') == [],
           'a different opacity token must not satisfy the token reader')
    expect(tabs_token_default('pub tabs_hover_opacity: f32,') is None,
           'a token declaration with no default must stay unreadable')
    expect(tabs_token_default(
        'fn common() -> Self {\n        tabs_hover_opacity: 0.7,\n    }') == 0.7,
        'the token default literal must be readable from the common defaults')
    expect(tabs_token_default(
        'fn common() -> Self {\n        tabs_hover_opacity: other,\n    }') is None,
        'a non-numeric token default must stay unreadable')

    # The field family resolves height/padding through `FieldBox`, so the
    # reader follows the resolver body: a changed fallback must be read, and
    # a missing/commented/foreign one must stay unreadable rather than pass on
    # an unrelated constant.
    resolver = (
        'impl FieldBox {\n'
        '    pub(crate) fn resolved_height(&self) -> Pixels {\n'
        '        self.height.unwrap_or(FIELD_HEIGHT)\n'
        '    }\n'
        '}\n'
        'FIELD_HEIGHT: Pixels = gpui::px(36.);\n'
    )
    expect(field_box_px_from(resolver, 'resolved_height') == 36.0,
           'the FieldBox height fallback must follow FIELD_HEIGHT')
    expect(field_box_px_from(
        resolver.replace('unwrap_or(FIELD_HEIGHT)', 'unwrap_or(px(99.))'),
        'resolved_height') == 99.0,
        'a changed resolver literal must be followed, not masked by the constant')
    expect(field_box_px_from(
        resolver.replace('self.height.unwrap_or(FIELD_HEIGHT)',
                         'self.height.unwrap_or(FIELD_HEIGHT) + px(10.)'),
        'resolved_height') is None,
        'an arithmetic tail on the resolver must stay unreadable')
    expect(field_box_px_from(
        resolver.replace('self.height.unwrap_or(FIELD_HEIGHT)',
                         '// self.height.unwrap_or(FIELD_HEIGHT)'),
        'resolved_height') is None,
        'a commented-out resolver fallback must stay unreadable')
    padding = (
        'impl FieldBox {\n'
        '    pub(crate) fn resolved_padding_x(&self) -> Pixels {\n'
        '        self.padding_x.unwrap_or(gpui::px(12.))\n'
        '    }\n'
        '}\n'
    )
    expect(field_box_px_from(padding, 'resolved_padding_x') == 12.0,
           'the FieldBox padding fallback must read its own px literal')
    expect(field_box_px_from(
        padding.replace('unwrap_or(gpui::px(12.))', 'unwrap_or(FIELD_HEIGHT)'),
        'resolved_padding_x') is None,
        'a padding fallback pointing at a foreign constant must stay unreadable')
    expect(field_box_px_from(
        padding.replace('impl FieldBox', 'impl Other'),
        'resolved_padding_x') is None,
        'a resolver on a foreign owner must stay unreadable')
    expect(field_box_px_from('', 'resolved_something_else') is None,
           'an unknown FieldBox resolver must stay unreadable')
    for owner, reader, values in [
            ('TabsSize', tabs_md_metrics, ['32.', '16.', '14.']),
            ('RadioSize', radio_md_metrics, ['16.', '6.', '14.', '12.']),
            ('CheckboxSize', checkbox_md_metrics, ['16.', '12.', '14.'])]:
        fixture = metrics_fixture(owner, values)
        expect(reader(fixture) == tuple(map(float, values)),
               owner + ': the owning Md metrics must be readable')
        retuned = fixture.replace('px(' + values[0] + ')', 'px(99.5)')
        expect(reader(retuned) == (99.5, *map(float, values[1:])),
               owner + ': changed fractional metrics must be read, not assumed')
        for broken in [
                '',
                fixture.replace('Self::Md', 'Self::Sm'),
                fixture.replace('impl ' + owner, 'impl Other'),
                fixture.replace('fn metrics(self)', 'fn unrelated(self)'),
                '#[cfg(test)]\nmod tests {\n' + fixture + '}\n',
                '/* ' + fixture + ' */',
                fixture.replace('match self {', 'let unused = match self {')
                       .replace('        }\n', '        };\n        other()\n'),
                fixture.replace('Self::Md', 'Self::Sm') + '\nimpl Other {\n'
                       + 'fn metrics(self) { match self { Self::Md => (px(16.), px(12.), px(14.)), } }\n}\n']:
            expect(reader(broken) is None,
                   owner + ': missing, foreign, test-only or unused metrics must not pass')

    for owner, size_owner, values, binding, indent in [
            ('Checkbox', 'CheckboxSize', ['16.', '12.', '14.'],
             'let (box_px, icon_px, text) = self.size.metrics();', 'box_px + px(12.)'),
            ('RadioGroup', 'RadioSize', ['16.', '6.', '14.', '12.'],
             'let (circle, dot, text, gap) = self.size.metrics();', 'circle + gap')]:
        fixture = (metrics_fixture(size_owner, values)
                   + 'impl RenderOnce for ' + owner + ' {\n'
                   + 'fn render(self) {\n' + binding + '\n'
                   + 'div().pl(' + indent + ').child(crate::field::Description::new(text));\n'
                   + 'div().pl(' + indent + ').child(crate::field::ErrorMessage::new(error));\n'
                   + '}\n}\n')
        expect(supporting_text_indent_from(fixture, owner) == 28.,
               owner + ': both supporting-text branches must follow the Md control')
        expect(supporting_text_indent_from(fixture.replace('px(16.)', 'px(15.)'), owner) == 27.,
               owner + ': changed control width must affect the measured indent')
        for broken in [
                fixture.replace('impl RenderOnce for ' + owner, 'impl RenderOnce for Other'),
                fixture.replace(binding, ''),
                fixture.replace('self.size.metrics()', 'other.metrics()'),
                fixture.replace('.pl(' + indent + ')', '.pl(px(28.))', 1),
                fixture.replace('ErrorMessage::new', 'Other::new'),
                '#[cfg(test)]\nmod tests {\n' + fixture + '}\n']:
            expect(supporting_text_indent_from(broken, owner) is None,
                   owner + ': missing ownership, metric binding or either indent must fail')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| util::(\w+_radius)\(cx\)\);',
        'let radius = self\n'
        '            .radius\n'
        '            .unwrap_or_else(|| util::control_radius(cx));'
    ).group(1) == 'control_radius',
        'the button radius reader must follow the hoisted override to its helper')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| util::(\w+_radius)\(cx\)\);',
        '.map(|e| group_radius(e, self.group_edge, radius))'
    ) is None,
        'the button radius reader must reject a derived site with no resolution')
    expect(float(re.search(
        r'let panel_padding_x = self\.t\.padding\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);',
        'let panel_padding_x = self.t.padding.unwrap_or(px(16.));'
    ).group(1)) == 16.,
        'the toast padding_x reader must read the resolved default')
    expect(re.search(
        r'let panel_padding_x = self\.t\.padding\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);',
        '.px(panel_padding_x)\n            .py(panel_padding_y)'
    ) is None,
        'the toast padding reader must reject the old inline chain')
    expect(float(re.search(
        r'let panel_padding_y = self\.padding\.unwrap_or\(px\(16\.\)\);'
        r'\s*let panel_padding_x = self\.padding\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);',
        'let panel_padding_y = self.padding.unwrap_or(px(16.));\n'
        '        let panel_padding_x = self.padding.unwrap_or(px(16.));'
    ).group(1)) == 16.,
        'the popover padding reader must pin v3 on y and read x')
    expect(re.search(
        r'let panel_padding_y = self\.padding\.unwrap_or\(px\(16\.\)\);'
        r'\s*let panel_padding_x = self\.padding\.unwrap_or\(px\((\d+(?:\.\d*)?)\)\);',
        'let panel_padding_y = self.padding.unwrap_or(px(12.));\n'
        '        let panel_padding_x = self.padding.unwrap_or(px(14.));'
    ) is None,
        'the popover padding reader must reject non-v3 defaults')
    expect(re.search(
        r'radius_override\.unwrap_or_else\(\|\| (field_radius)\(cx\)\)',
        'let radius = radius_override.unwrap_or_else(|| field_radius(cx));'
    ).group(1) == 'field_radius',
        'the field chrome radius reader must follow the resolved fallback')
    expect(re.search(
        r'radius_override\.unwrap_or_else\(\|\| (field_radius)\(cx\)\)',
        'let mut el = el.rounded(field_radius(cx))'
    ) is None,
        'the field chrome radius reader must reject the old inline rounding')
    expect(re.search(
        r'never narrows below 80px[\s\S]{0,120}?VERTICAL_TAB_MIN_WIDTH: gpui::Pixels = px\((\d+(?:\.\d*)?)\.\)',
        '/// a vertical tab never narrows below 80px, so a\n'
        'const VERTICAL_TAB_MIN_WIDTH: gpui::Pixels = px(80.);'
    ).group(1) == '80',
        'the tabs minimum-width reader must read the documented constant')
    expect(re.search(
        r'never narrows below 80px[\s\S]{0,120}?VERTICAL_TAB_MIN_WIDTH: gpui::Pixels = px\((\d+(?:\.\d*)?)\.\)',
        'const VERTICAL_TAB_MIN_WIDTH: gpui::Pixels = px(80.);'
    ) is None,
        'the tabs minimum-width reader must reject an undocumented constant')
    expect(re.search(
        r'let radius = self\.radius\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
        'let radius = self.radius.unwrap_or_else(|| crate::util::soft_radius(cx));'
    ).group(1) == 'soft_radius',
        'the chip radius reader must follow the override to its helper')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        'let radius = self\n'
        '            .radius\n'
        '            .unwrap_or_else(|| crate::util::control_radius(cx));'
    ).group(1) == 'control_radius',
        'the toggle button radius reader must follow the override to its helper')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        'let radius = crate::util::control_radius(cx);'
    ) is None,
        'the toggle button radius reader must reject the un-overridden helper literal')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        'let radius = self\n'
        '            .radius\n'
        '            .unwrap_or_else(|| crate::util::container_radius(cx));'
    ).group(1) == 'container_radius',
        'the alert radius reader must follow the override to its helper')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        '.rounded(crate::util::control_radius(cx))'
    ) is None,
        'the alert radius reader must reject the un-overridden helper literal')
    expect(re.search(
        r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
        '.rounded(\n'
        '                self.radius\n'
        '                    .unwrap_or_else(|| crate::util::hairline_radius(cx)),\n'
        '            )'
    ).group(1) == 'hairline_radius',
        'the skeleton radius reader must follow the override to its helper')
    expect(re.search(
        r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
        '.rounded(crate::util::hairline_radius(cx))'
    ) is None,
        'the skeleton radius reader must reject the un-overridden helper literal')

    # The hoisted spelling: Skeleton and Link resolve the radius into a local
    # so the shimmer band and the focus ring share it, and round to the
    # binding. The row regex reads the binding out of `.rounded(..)`;
    # `bound_radius_px` follows the single `let` step to the helper. Both ends
    # are pinned here, positively and negatively.
    binding = r'\.rounded\((\w+_radius)\)'
    expect(re.search(binding, '.rounded(base_radius)').group(1) == 'base_radius',
           'the hoisted radius row must read the binding out of `.rounded(..)`')
    expect(re.search(binding, '.rounded(px(4.))') is None,
           'the hoisted radius row must not read a literal as a binding')

    def follow(source, name='base_radius'):
        """`bound_radius_px` against an in-memory fixture."""
        saved = globals()['read_path']

        def patched(path, *args, **kwargs):
            # Only the fixture is substituted: `helper_px` still resolves the
            # helper name against the repository's real `util.rs`.
            if path == 'fixture.rs':
                return source
            return saved(path, *args, **kwargs)

        globals()['read_path'] = patched
        try:
            return bound_radius_px('fixture.rs')(name)
        finally:
            globals()['read_path'] = saved

    match_form = ('let base_radius = match self.radius {\n'
                  '    Some(radius) => radius,\n'
                  '    None => crate::util::hairline_radius(cx),\n'
                  '};\n')
    unwrap_form = ('let link_radius = self.radius'
                   '.unwrap_or_else(|| crate::util::small_radius(cx));\n')
    expect(follow(match_form) == helper_px('hairline_radius'),
           'the hoisted radius reader must follow the `match self.radius` form')
    expect(follow(unwrap_form, 'link_radius') == helper_px('small_radius'),
           'the hoisted radius reader must follow the `unwrap_or_else` form')
    expect(helper_px('hairline_radius') != helper_px('small_radius'),
           'the two hoisted fixtures must resolve to different pixel values, '
           'or neither positive proves the helper name was read')
    # Known negatives: the step stays one deep, the override must survive it,
    # and an ambiguous binding is unreadable rather than a guess.
    expect(follow('let base_radius = crate::util::hairline_radius(cx);\n') is None,
           'a hoisted binding that drops the `radius` override must stay '
           'unreadable')
    expect(follow('let base_radius = other_radius;\n'
                  'let other_radius = self.radius'
                  '.unwrap_or_else(|| crate::util::small_radius(cx));\n') is None,
           'the hoisted radius reader must not follow a second binding step')
    expect(follow(match_form + match_form) is None,
           'a twice-declared radius binding must stay unreadable')
    expect(follow(match_form, 'missing_radius') is None,
           'an absent radius binding must stay unreadable')
    expect(follow('let base_radius = match self.radius {\n'
                  '    Some(radius) => crate::util::hairline_radius(cx),\n'
                  '    None => radius,\n'
                  '};\n') is None,
           'a `match self.radius` whose arms are swapped must stay unreadable')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        'let radius = self.radius.unwrap_or_else(|| crate::util::field_radius(cx));'
    ).group(1) == 'field_radius',
        'the input radius reader must follow the override to its helper')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        '.rounded(crate::util::field_radius(cx))'
    ) is None,
        'the input radius reader must reject the un-overridden helper literal')
    # The close button's press geometry multiplies the hoisted binding, so the
    # reader has to stay anchored on it and reject a bare helper read.
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        'let radius = self.radius.unwrap_or_else(|| crate::util::small_radius(cx));'
    ).group(1) == 'small_radius',
        'the close-button radius reader must follow the override to its helper')
    expect(re.search(
        r'let radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);',
        'let radius = crate::util::small_radius(cx);'
    ) is None,
        'the close-button radius reader must reject the un-overridden helper literal')
    # The link root resolves its own corner through the override.
    expect(re.search(
        r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
        '.rounded(\n'
        '                self.radius\n'
        '                    .unwrap_or_else(|| crate::util::small_radius(cx)),\n'
        '            )'
    ).group(1) == 'small_radius',
        'the link radius reader must follow the override to its helper')
    expect(re.search(
        r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\)',
        '.rounded(crate::util::small_radius(cx))'
    ) is None,
        'the link radius reader must reject the un-overridden helper literal')
    # The inline code chip's radius and its padding read the same resolved
    # call, so both rows must reject the un-overridden helper literal.
    code_chip = ('if self.kind.is_mono() {\n'
                 '            el = el\n'
                 '                .font_family(MONO_FONT)\n'
                 '                .bg(colors.default.color)\n'
                 '                .rounded(self.radius.unwrap_or_else(|| crate::util::mark_radius(cx)))\n'
                 '                .px(px(6.))\n'
                 '                .py(px(2.));\n'
                 '        }\n')
    expect(re.search(
        r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(mark_radius)\(cx\)\)',
        code_chip).group(1) == 'mark_radius',
        'the code-chip radius reader must follow the override to its helper')
    expect(re.search(
        r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(mark_radius)\(cx\)'
        r'\)\)\s*\.px\(px\((\d+(?:\.\d*)?)\.\)\)',
        code_chip).group(2) == '6',
        'the code-chip px reader must read the padding beside the resolved radius')
    for pattern in [
            r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(mark_radius)\(cx\)\)',
            r'\.rounded\(\s*self\.radius\s*\.unwrap_or_else\(\|\| crate::util::(mark_radius)\(cx\)'
            r'\)\)\s*\.px\(px\((\d+(?:\.\d*)?)\.\)\)']:
        expect(re.search(pattern, code_chip.replace('self.radius.', '.')) is None,
               'the code-chip readers must reject the un-overridden helper literal')
    # The radio control resolves once, and the control chain -- not the dot's
    # own mark -- has to be the site that paints the binding.
    radio_control = ('let control_radius = self.radius.unwrap_or_else(|| crate::util::key_radius(cx));\n'
                     '\n'
                     '        for (i, option) in self.options.into_iter().enumerate() {\n'
                     '            let mut circle_el = gpui::div()\n'
                     '                .size(circle)\n'
                     '                .rounded(control_radius)\n')
    expect(re.search(
        r'let control_radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);'
        r'[\s\S]{0,2600}?\.size\(circle\)\s+\.rounded\(control_radius\)',
        radio_control).group(1) == 'key_radius',
        'the radio control radius reader must follow the override to its helper')
    expect(re.search(
        r'let control_radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);'
        r'[\s\S]{0,2600}?\.size\(circle\)\s+\.rounded\(control_radius\)',
        radio_control.replace('.rounded(control_radius)',
                              '.rounded(crate::util::key_radius(cx))')) is None,
        'the radio control radius reader must reject the un-overridden helper literal')
    expect(re.search(
        r'let control_radius = self\s*\.radius\s*\.unwrap_or_else\(\|\| crate::util::(\w+_radius)\(cx\)\);'
        r'[\s\S]{0,2600}?\.size\(circle\)\s+\.rounded\(control_radius\)',
        radio_control.replace('self.radius.unwrap_or_else(|| crate::util::key_radius(cx));',
                              'crate::util::key_radius(cx);')) is None,
        'the radio control radius reader must reject a bare helper resolution')
    breadcrumbs = 'let text_size = self.text_size.unwrap_or(px(14.));\n'
    expect(re.search(
        r'let text_size = self\.text_size\.unwrap_or\(px\((\d+(?:\.\d*)?)\.\)\)',
        breadcrumbs).group(1) == '14',
        'the breadcrumb link size must be readable through the override')
    expect(re.search(
        r'let text_size = px\(', breadcrumbs) is None,
        'the old breadcrumb literal must not satisfy the reader')
    grouped = 'let padding_x = self.group_padding_x.unwrap_or(px(12.));\n'
    expect(input_grouped_padding_from(grouped) == 12.0,
           'the grouped exposed-edge padding must be readable')
    expect(input_grouped_padding_from(grouped.replace('12.', '99.')) == 99.0,
           'a changed grouped fallback must be followed, so the metric check '
           'sees the drift')

    tag_pattern = next(row[5] for row in CHECKS if row[3] == 'Tag remove button')
    tag_visual = 'let mut remove_visual = div().size(px(12.));'
    tag_target = 'let mut close = div().size(px(24.));'
    expect(re.search(tag_pattern, tag_target + tag_visual).group(1) == '12',
           'Tag size must read the visual, not the expanded hit target')
    expect(re.search(tag_pattern, tag_visual.replace('12.', '24.')).group(1) == '24',
           'Tag visual size drift must remain visible to the metric comparison')
    expect(re.search(tag_pattern, tag_target) is None,
           'a missing Tag visual must not be satisfied by the hit target')

    tab_radius_pattern = next(row[5] for row in CHECKS if row[3] == 'Tabs tab -> util::_radius')
    tab_radius = '.map(|tab| self.align.apply(tab)).rounded(crate::util::control_radius(cx))'
    expect(re.search(tab_radius_pattern, tab_radius).group(1) == 'control_radius',
           'Tabs radius must remain readable for configurable alignment')
    expect(re.search(tab_radius_pattern, tab_radius.replace('control_radius', 'soft_radius')).group(1) == 'soft_radius',
           'Tabs radius drift must remain visible to the metric comparison')
    expect(re.search(tab_radius_pattern, '.rounded(crate::util::control_radius(cx))') is None,
           'a foreign radius must not satisfy the tab radius reader')

    tip_p_pat = next(row[5] for row in CHECKS if row[3] == 'Tooltip padding')
    tip_t_pat = next(row[5] for row in CHECKS if row[3] == 'Tooltip text')
    tip_fixture = (
        'fn build_tooltip_surface(spec: Spec) {\n'
        '    // `.tooltip` is `p-2` all round.\n'
        '    div().p(spec.padding).text_size(spec.text_size)\n'
        '}\n'
        'impl Render for SeparateTooltipView {\n'
        '    fn render() { build_tooltip_surface(Spec { padding: self.padding, text_size: self.text_size }) }\n'
        '}\n'
        'let tip_padding = theme_padding.unwrap_or(px(8.));\n'
        'let tip_text_size = theme_text_size.unwrap_or(px(12.));\n'
        'build_tooltip_surface(Spec { padding: tip_padding, text_size: tip_text_size });\n'
        'if using_external_presenter { return; }\n'
        'if phase != util::OverlayPhase::Closed {\n'
        '    build_tooltip_surface(Spec { padding: tip_padding, text_size: tip_text_size });\n'
        '}\n'
    )
    expect(re.search(tip_p_pat, tip_fixture).group(1) == '8.',
           'Tooltip padding reader must follow shared surface to fallback default')
    expect(re.search(tip_t_pat, tip_fixture).group(1) == '12.',
           'Tooltip text reader must follow shared surface to fallback default')
    expect(re.search(tip_p_pat, tip_fixture.replace('px(8.)', 'px(99.)')).group(1) == '99.',
           'Tooltip padding drift must remain visible to metric comparison')
    expect(re.search(tip_t_pat, tip_fixture.replace('px(12.)', 'px(99.)')).group(1) == '99.',
           'Tooltip text size drift must remain visible to metric comparison')
    for broken in [
        tip_fixture.replace('.p(spec.padding)', '.p(px(0.))'),
        tip_fixture.replace('padding: self.padding', 'padding: px(0.)'),
        tip_fixture.replace('padding: tip_padding', 'padding: px(0.)', 1),
        tip_fixture.rsplit('padding: tip_padding', 1)[0] + 'padding: px(0.)' + tip_fixture.rsplit('padding: tip_padding', 1)[1],
    ]:
        expect(re.search(tip_p_pat, broken) is None,
               'Tooltip padding reader must fail if any branch stops forwarding spec.padding')
    for broken in [
        tip_fixture.replace('.text_size(spec.text_size)', '.text_size(px(99.))'),
        tip_fixture.replace('text_size: self.text_size', 'text_size: px(99.)'),
        tip_fixture.replace('text_size: tip_text_size', 'text_size: px(99.)', 1),
        tip_fixture.rsplit('text_size: tip_text_size', 1)[0] + 'text_size: px(99.)' + tip_fixture.rsplit('text_size: tip_text_size', 1)[1],
    ]:
        expect(re.search(tip_t_pat, broken) is None,
               'Tooltip text reader must fail if any branch stops forwarding spec.text_size')

    pop_p_pat = next(row[5] for row in CHECKS if row[3] == 'Popover padding')
    pop_fixture = (
        'let panel_padding_y = self.padding.or(theme_padding).unwrap_or(px(16.));\n'
        'let panel_padding_x = self.padding.or(theme_padding).unwrap_or(px(16.));\n'
        'div().px(panel_padding_x)\n.py(panel_padding_y)\n'
    )
    expect(re.search(pop_p_pat, pop_fixture).group(1) == '16.',
           'Popover padding reader must verify panel_padding application')
    expect(re.search(pop_p_pat, pop_fixture.replace('.px(panel_padding_x)', '.px(px(0.))')) is None,
           'Popover padding reader must fail if .px(panel_padding_x) is dropped')
    expect(re.search(pop_p_pat, pop_fixture.replace('.py(panel_padding_y)', '.py(px(0.))')) is None,
           'Popover padding reader must fail if .py(panel_padding_y) is dropped')

    expect(not test_evidence_problems(TestEvidence(
        'src/toggle_button.rs', ['the_pressed_fill_is_the_hover_endpoint'])),
        'the toggle pressed-fill test evidence must resolve in the repository')
    expect(test_evidence_problems(TestEvidence(
        'src/toggle_button.rs', ['the_pressed_fill_test_that_was_deleted'])),
        'the toggle pressed-fill evidence must fail when the test is gone')

    if failures:
        for failure in failures:
            print('! self-test: ' + failure)
        return 1
    print('self-test PASS: nested CSS coverage stays isolated; horizontal and '
          'vertical slider insets read their branches; the Alert indicator '
          'padding reads from its owning builder chain and stays unreadable '
          'when the call is missing, commented, nested, or in another chain; '
          'Avatar fallback text reads the production let font assignment and '
          'ignores cfg(test), comments, parent, and nested matches; field wrapper '
          'gaps follow their owning render, binding, and vertical-gap overrides; '
          'the checkbox control radius follows the is_round/plain wiring to its '
          'apply site, reads the helper from util behind the instance radius, '
          'and rejects an override that displaces the documented circle; the '
          'close-button, link, code-chip and radio control radius readers '
          'follow the override to their helper and reject a bare helper read, '
          'and the checkmark canvas '
          'reads the check_layer size argument off the icon box; the Tabs hover '
          'dim follows the tabs_hover_opacity token and rejects the old 0.7 '
          'literal and a foreign token; field height and padding readers follow '
          'changed resolver literals while rejecting arithmetic tails, '
          'commented-out bodies and foreign owners')
    return 0


def main():
    if '--self-test' in sys.argv[1:]:
        return self_test()
    if '--fetch' in sys.argv:
        fetch()
        return
    if not unpack():
        print('no cache: run `python .shots/design_audit.py --fetch` first')
        sys.exit(2)
    if '--coverage' in sys.argv:
        sys.exit(coverage())

    rows, mismatched, unreadable = [], 0, 0
    for comp, selector, metric, label, path, pattern, transform in CHECKS:
        css_path = os.path.join(CACHE, comp + '.css')
        want = None
        if os.path.exists(css_path):
            css = read_path(css_path, errors='replace')
            chain = NESTED_SELECTOR_CHAINS.get((comp, selector))
            if chain:
                body = nested_rule_chain(css, chain)
            elif selector.startswith('.dropdown__popover '):
                child = selector.removeprefix('.dropdown__popover ')
                body = nested_rule_body(css, '.dropdown__popover', child)
            else:
                body = rule_body(css, selector)
            if body is None:
                # A rule nested inside another one is indented, so the
                # start-of-line match above misses it. `.checkbox-group` puts
                # its option spacing in `[data-slot="checkbox"]` and
                # `.radio-group` puts its horizontal gap in an
                # `&[data-orientation=...]` block; both are only reachable here.
                m = re.search(r'^\s+' + re.escape(selector) + r'\s*\{(.*?)' + chr(10)
                              + r'\s+\}', css, re.S | re.M)
                if m:
                    body = m.group(1)
            if body is None and '__' in selector:
                # A part is nested inside its parent, written either as
                # `&__dialog {` or spelled out as `.popover__dialog {`.
                part = selector.split('__')[1]
                for form in (r'&__' + re.escape(part), re.escape(selector)):
                    m = re.search(form + r'\s*\{(.*?)\n  \}', css, re.S)
                    if m:
                        body = m.group(1)
                        break
            # A size modifier inherits whatever it does not restate.
            if body is not None:
                measured_body = body.split('{', 1)[0] if chain else body
                want = measure(measured_body).get(metric)
                # A size rule that restates `text-*` still consumes the base
                # rule's `--tw-leading` (see `leading_step`): the base's
                # explicit `leading-<step>` wins over the text-* pair, while
                # any leading the size rule declares itself stands.
                if metric == 'leading' and '--' in selector \
                        and leading_step(measured_body) is None:
                    base = rule_body(css, selector.split('--')[0])
                    if base:
                        inherited = leading_step(base)
                        if inherited is not None:
                            want = measure(measured_body, inherited).get(metric)
                if want is None and '--' in selector:
                    base = rule_body(css, selector.split('--')[0])
                    if base:
                        want = measure(base).get(metric)
                if want is None and (comp, selector, metric) in ABSENT_IS_ZERO:
                    want = 0.0
        if selector.startswith('.dropdown__popover '):
            got = contextual_our_value(path, selector)
        else:
            got = our_value(path, pattern, transform)
        if want is None or got is None:
            unreadable += 1
            rows.append(('?', selector, metric, want, got, label))
            continue
        ok = abs(want - got) < 0.51
        if not ok:
            mismatched += 1
        rows.append((' ' if ok else '!', selector, metric, want, got, label))

    print('  %-22s %-7s %6s %6s  %s' % ('v3 rule', 'metric', 'v3', 'ours', 'ours defined by'))
    for mark, selector, metric, want, got, label in rows:
        print('%s %-22s %-7s %6s %6s  %s' % (
            mark, selector, metric,
            'n/a' if want is None else '%g' % want,
            'n/a' if got is None else '%g' % got, label))
    print()
    print('metrics compared : %d' % len(rows))
    print('unreadable       : %d  (a pattern stopped matching -- fix it)' % unreadable)
    print('MISMATCHED       : %d' % mismatched)
    wrong_fills, stale_fills = check_fills()
    toggle_bad = check_toggle_button_style_contract()
    pagination_bad = check_pagination_style_contract()
    tabs_bad = check_tabs_style_contract()
    color_picker_bad = check_color_picker_style_contract()
    toolbar_bad = check_toolbar_style_contract()
    card_bad = check_card_style_contract()
    surface_bad = check_surface_style_contract()
    kbd_typo_bad = check_kbd_typography_style_contract()
    return int(bool(
        mismatched or unreadable or wrong_fills or stale_fills or toggle_bad or pagination_bad
        or tabs_bad or color_picker_bad or toolbar_bad or card_bad or surface_bad
        or kbd_typo_bad
    ))


if __name__ == '__main__':
    sys.exit(main())
