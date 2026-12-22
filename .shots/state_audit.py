"""Diff v3's *state* styling against the code that draws it.

Every v3 component stylesheet reaches for the same handful of state utilities:

    .button { &:focus-visible { @apply status-focused; } }
    .input  { &[data-focused="true"] { @apply status-focused-field; } }

which is a mechanical list of "this component styles that state", per component,
straight from the CSS. `design_audit.py` measures the *resting* look -- heights,
radii, fills -- and says nothing about these; that is how a port with no focus
ring anywhere passed every other audit.

Each `status-*` maps to the code that implements it. Two of them need more than
a symbol's presence:

- `status-focused-field` is drawn by `apply_field_chrome`, but only if the caller
  hands it a real focus flag. A literal `false` there is the bug this audit is
  for -- eight fields shipped that way -- so it is a forbidden pattern, not a
  missing one.
- `status-focused` is the ring, and a component draws it through
  `ring_if_focused` / `with_focus_ring`.

The stylesheets are not the only list. Each component page also states its states
in prose, under `### Interactive States`:

    * **Hover**: `:hover` or `[data-hovered="true"]`
    * **Active/Pressed**: `:active` or `[data-pressed="true"]` (includes scale)

which covers what the CSS utilities do not -- selected, open, dragging, today,
outside-month, frontmost -- so the second pass reads those 36 state names across
46 pages and asks the same question of each.
"""
import io
import os
import re
import sys

sys.stdout.reconfigure(encoding='utf-8', errors='replace')

from bundle import CSS_CACHE as CSS, css_cache

if not css_cache():
    raise SystemExit("state_audit: pinned stylesheet archive is missing")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from component_source import list_modules, module_exists, read_module, read_path
from bundle import resolve as _resolve_bundle

# The pinned v3.2.7 bundle. See .shots/bundle.py: reading upstream live would
# measure this port against whatever HeroUI shipped most recently.
BUNDLE = _resolve_bundle()
SRC = 'crates/herogpui-components/src/'

# Which module implements each stylesheet. A component split across files in v3
# (`menu-item.css` is the Dropdown's row, `search-field.css` is a field in
# `input.rs`) lands on the module that draws it.
MODULE = {
    'accordion': 'accordion.rs',
    'alert-dialog': 'alert_dialog.rs',
    'autocomplete': 'autocomplete.rs',
    'button': 'button.rs',
    # `calendar_view.rs` computes the grid; `calendar.rs` draws the cells.
    'calendar': 'calendar.rs',
    'calendar-year-picker': 'calendar.rs',
    'checkbox': 'checkbox.rs',
    'close-button': 'close_button.rs',
    'color-area': 'color_picker.rs',
    'color-input-group': 'color_picker.rs',
    'color-picker': 'color_picker.rs',
    'color-slider': 'color_picker.rs',
    'color-swatch-picker': 'color_picker.rs',
    'combo-box': 'combo_box.rs',
    'date-input-group': 'date_picker.rs',
    'date-picker': 'date_picker.rs',
    'date-range-picker': 'date_picker.rs',
    'disclosure': 'disclosure.rs',
    'drawer': 'drawer.rs',
    'sheet': 'sheet.rs',
    'dropdown': 'dropdown.rs',
    'input': 'input.rs',
    'input-group': 'input_group.rs',
    'input-otp': 'input_otp.rs',
    'label': 'field.rs',
    'link': 'link.rs',
    'list-box-item': 'list_box.rs',
    'menu-item': 'dropdown.rs',
    'meter': 'meter.rs',
    'modal': 'modal.rs',
    'number-field': 'number_field.rs',
    'pagination': 'pagination.rs',
    'popover': 'popover.rs',
    'progress-bar': 'progress.rs',
    'progress-circle': 'progress.rs',
    'radio': 'radio_group.rs',
    'range-calendar': 'range_calendar.rs',
    'search-field': 'input.rs',
    'select': 'select.rs',
    'slider': 'slider.rs',
    'switch': 'switch.rs',
    'table': 'table.rs',
    'tabs': 'tabs.rs',
    'tag': 'tag_group.rs',
    'textarea': 'textarea.rs',
    'toggle-button': 'toggle_button.rs',
    'tooltip': 'tooltip.rs',
}

# Where a state is drawn by something other than its usual symbol.
EVIDENCE_OVERRIDE = {
    # Five of v3's sheets map to `color_picker.rs`, so a module-wide search
    # cannot tell which of its controls rings. Each names its own handle.
    ('color-area', 'status-focused'):
        r'let thumb_visual = util::with_focus_ring(?:_overlay)?\([\s\S]{0,500}?\bis_focus_visible\b',
    ('color-slider', 'status-focused'):
        r'let (?:mut )?thumb(?:_visual)? = util::with_focus_ring(?:_overlay)?\([\s\S]{0,1400}?\n\s*is_focus_visible,',
    ('color-picker', 'status-focused'): r'ring(?:_overlay)?_if_focused\(\s*trigger,',
    ('color-swatch-picker', 'status-focused'): r'swatch_focus',
    # The OTP draws its own flush ring on the active slot, so there is no
    # `apply_field_chrome` to find.
    ('input-otp', 'status-focused-field'): r'with_focus_ring',
}

# The code that implements each state.
EVIDENCE = {
    'status-focused': r'ring_if_focused|ring_overlay_if_focused|with_focus_ring|focus_ring_shadows|focus_ring_overlay|util::focusable',
    'status-focused-field': r'apply_field_chrome|field_ring_carrier|with_field_ring_overlay|focus_ring_shadows\(false',
    'status-disabled': r'disabled_opacity',
    'status-pending': r'is_pending',
    'status-invalid-field': r'is_invalid|validity',
}

# Where a state is drawn by a *different* module than the sheet's own: an
# overlay's `status-disabled` belongs to the close button inside it, and a
# picker's popover rows are the list's.
ELSEWHERE = {
    ('sheet', 'status-disabled'): 'close_button.rs',
    ('sheet', 'status-focused'): 'close_button.rs',
    ('modal', 'status-disabled'): 'close_button.rs',
    ('alert-dialog', 'status-disabled'): 'close_button.rs',
    ('drawer', 'status-disabled'): 'close_button.rs',
    ('popover', 'status-disabled'): 'close_button.rs',
    ('menu-item', 'status-disabled'): 'dropdown.rs',
    # Modal's Active prose is scoped to its composed close control. The
    # stylesheet state audit needs the same delegation or it searches the
    # panel module, which intentionally has no press listener of its own.
    ('modal', 'active'): 'close_button.rs',
    # A `TextArea` *is* an `Input` with a taller box, and a `Disclosure` is a
    # one-item `Accordion`: the state is drawn where the element is.
    ('textarea', 'status-disabled'): 'input.rs',
    ('disclosure', 'status-disabled'): 'accordion.rs',
    # `calendar_view.rs` is the grid; the component that takes `isDisabled` and
    # dims is `Calendar`.
    ('calendar', 'status-disabled'): 'calendar.rs',
    # What takes the focus inside a ComboBox is the `Input` it composes, and its
    # chrome is what rings. (An Autocomplete's trigger is its own element and
    # rings itself -- `.autocomplete__trigger:focus-visible` is `status-focused`,
    # the offset ring, not a field's flush one.)
    ('combo-box', 'status-focused-field'): 'input.rs',
    # A `TextArea` composes an `Input` with a taller box, so the ring is the
    # field's own.
    ('textarea', 'status-focused-field'): 'input.rs',
    # A `Disclosure` is a one-item `Accordion`, which is what draws its trigger.
    ('disclosure', 'status-focused'): 'accordion.rs',
}

# `apply_field_chrome(.., is_invalid, false, cx)` draws no ring at all, and
# eight fields shipped that way. So the check below demands at least one
# ringing call in the module whose focus argument is something other than the
# literal `false` -- a module with both kinds (a field *and* a trigger that
# rings for itself) passes, and one with only `false` does not.
# A real focus expression: the caller's `focused`/`focus_within` variable or a
# direct `focus_handle.is_focused(window)` query. A literal `false` -- the bug
# this audit exists for -- is none of these.
_FOCUS_ARG = re.compile(
    r'\A(?:[\w.:]*\bfocused\b|[\w.:]*\bfocus_within\b'
    r'|[\w.:]*\.is_focused\(window\))\Z')

# The focus flag's position in each helper's argument list. Checking by
# position rather than by proximity is what keeps a neighbouring `is_invalid`
# or `show_focus_ring` argument from standing in for the focus flag: every one
# of these calls has several boolean arguments, and only one of them is the
# one this audit is about.
#
# `apply_field_chrome`   (el, variant, is_invalid, is_focused, radius, cx)
# `..._with_focus_ring`  (el, variant, is_invalid, is_focused, show_ring,
#                         radius, cx)
# `..._overlay`          -- same shape; the ring is an overlay child, not a
#                        blurred shadow
# `..._ringless`         -- same shape; paints no ring at all, on purpose
# `field_ring_color`     (is_invalid, is_focused, show_ring, cx)
_FOCUS_POSITION = {
    'apply_field_chrome': 3,
    'apply_field_chrome_with_focus_ring': 3,
    'apply_field_chrome_overlay': 3,
    'apply_field_chrome_ringless': 3,
    'field_ring_color': 1,
}

# The chrome spellings that paint the ring themselves. `..._ringless` is
# deliberately absent: it paints no ring, so on its own it is evidence of the
# opposite.
_RINGING_CHROME = ('apply_field_chrome', 'apply_field_chrome_with_focus_ring',
                   'apply_field_chrome_overlay')

# Where a shell that clips hangs the ring it did not paint.
_RING_HUNG = re.compile(r'\b(?:field_ring_carrier|with_field_ring_overlay)\(')


def call_arguments(code, name):
    """Every call to `name` in `code`, as a list of top-level argument texts.

    The argument list is split on commas outside brackets, so a nested call or
    a closure argument counts as one argument and the positions stay true. An
    unbalanced call (the file was truncated, or the name appeared in a string)
    yields nothing rather than a guess.
    """
    calls = []
    for match in re.finditer(r'\b' + re.escape(name) + r'\s*\(', code):
        depth = 0
        start = match.end()
        for index in range(match.end() - 1, len(code)):
            char = code[index]
            if char in '([{':
                depth += 1
            elif char in ')]}':
                depth -= 1
                if depth == 0:
                    calls.append(split_arguments(code[start:index]))
                    break
        else:
            continue
    return calls


def split_arguments(text):
    """`text` split on the commas that are not inside brackets."""
    parts, depth, current = [], 0, []
    for char in text:
        if char in '([{':
            depth += 1
        elif char in ')]}':
            depth -= 1
        if char == ',' and depth == 0:
            parts.append(''.join(current))
            current = []
            continue
        current.append(char)
    if ''.join(current).strip():
        parts.append(''.join(current))
    return [' '.join(part.split()) for part in parts]


def takes_focus_flag(code, name):
    """Whether any call to `name` in `code` passes a real focus expression.

    The flag is read at its documented position. A call that is too short to
    have one is not evidence.
    """
    position = _FOCUS_POSITION[name]
    for arguments in call_arguments(code, name):
        if len(arguments) > position and _FOCUS_ARG.match(arguments[position]):
            return True
    return False


def field_focus_is_wired(code):
    """Whether `code` rings a field for a real focus state.

    Either a ring-painting chrome call reads a real focus flag, or the
    ringless pairing does.

    The clipping shells -- the multi-line `Input`, the `NumberField` group,
    the `DateField` group -- are `overflow-hidden` around their content, so a
    ring drawn in their margin is the first thing the clip cuts. They call
    `apply_field_chrome_ringless`, which paints *no* ring by design, and hand
    the ring to a non-clipping carrier. Accepting the ringless call on its own
    would therefore accept a field that never rings at all, so all three
    halves are required: the ringless chrome reads the focus flag,
    `field_ring_color` resolves the ring from a focus flag too, and the ring
    is actually hung by `field_ring_carrier` or `with_field_ring_overlay`.
    """
    if any(takes_focus_flag(code, name) for name in _RINGING_CHROME):
        return True
    return (takes_focus_flag(code, 'apply_field_chrome_ringless')
            and takes_focus_flag(code, 'field_ring_color')
            and bool(_RING_HUNG.search(code)))


# `apply_field_chrome(.., is_invalid, false, cx)` draws no ring at all, and
# eight fields shipped that way. So the check below demands at least one
# ringing call in the module whose focus argument is something other than the
# literal `false` -- a module with both kinds (a field *and* a trigger that
# rings for itself) passes, and one with only `false` does not.
#
# For a state whose evidence is a *call*, the argument matters as much as the
# call. The value is a predicate over the module source.
REQUIRED = {
    'status-focused-field': field_focus_is_wired,
}


# States this port does not draw, with the reason.
WONT_DO = {
    # v3 rings the whole dialog when the focus lands on the panel itself rather
    # than on something inside it. Here the panel takes the focus on open, so
    # ringing it would mean every modal opens with a ring around it.
    ('modal', 'status-focused'): 'panel-holds-focus',
    ('alert-dialog', 'status-focused'): 'panel-holds-focus',
    ('drawer', 'status-focused'): 'panel-holds-focus',
    ('popover', 'status-focused'): 'panel-holds-focus',
    # The wrapper follows its caller-provided trigger but React Aria removes
    # the wrapper's own tab index; the child control owns the visible ring.
    ('tooltip', 'status-focused'): 'trigger-child-owns-focus',
    # `.label` dims with the field it belongs to, which is the field's own
    # `status-disabled` -- there is no separate label opacity.
    ('label', 'status-disabled'): 'field-dims-its-label',
    # v3 styles `[aria-disabled]` on these, but documents no prop that could set
    # it: there is nothing to disable a progress bar *with*. `extra_audit.py`
    # would flag the builder as undocumented if this port invented one.
    ('meter', 'status-disabled'): 'no-disabled-prop',
    ('progress-bar', 'status-disabled'): 'no-disabled-prop',
    ('progress-circle', 'status-disabled'): 'no-disabled-prop',
    ('table', 'status-disabled'): 'no-disabled-prop',
    # Same for `[data-pending]`: v3 styles it on the close button and the menu
    # but documents `isPending` on neither, so nothing can put them in it.
    ('close-button', 'status-pending'): 'no-pending-prop',
    ('dropdown', 'status-pending'): 'no-pending-prop',
}


# --- the prose pass -------------------------------------------------------
#
# One state name -> the code that draws it. A name is normalised to letters, so
# "Active/Pressed" and "Pressed" are one entry and "Focus visible" is
# `focusvisible`.
PROSE_EVIDENCE = {
    'disabled': r'is_disabled|disabled_opacity',
    # An animated hover fill owns the pointer listener and keeps the stable
    # element's layout path; it is the GPUI equivalent of a CSS `:hover`
    # transition and does not need a second `.hover(...)` style refinement.
    'hover': r'\.hover\(|\.group_hover\(|hover_fade(?:_with_duration)?\(',
    'hovered': r'\.hover\(|\.group_hover\(|hover_fade(?:_with_duration)?\(',
    'focus': r'ring_if_focused|with_focus_ring|is_focused|track_focus',
    # A field's ring is drawn by its chrome, not by a ring call of its own.
    'focusvisible': r'ring_if_focused|with_focus_ring|focus_visible|apply_field_chrome',
    'focuswithin': r'ring_if_focused|with_focus_ring|focus_within|is_focused',
    'selected': r'is_selected|selected|is_start|in_range',
    'selectionstart': r'is_start',
    'selectionend': r'is_end',
    'rangemiddle': r'in_range',
    'invalid': r'is_invalid|validity',
    'pressed': r'anim::pressed|\.active\(',
    'activepressed': r'anim::pressed|\.active\(',
    'active': r'anim::pressed|\.active\(|is_active|active',
    'placement': r'placement',
    'open': r'is_open',
    'entering': r'anim::entering|entering_zoom|entering_from|toast_entering',
    'exiting': r'anim::exiting|overlay_phase',
    'dragging': r'dragging|on_mouse_move',
    'required': r'is_required',
    'today': r'is_today',
    'unavailable': r'unavailable',
    'outsidemonth': r'in_month|outside',
    'expanded': r'expanded',
    'expandedmanagement': r'expanded_keys',
    'pending': r'is_pending',
    'sortable': r'allows_sorting',
    'indeterminate': r'is_indeterminate',
    'readonly': r'is_read_only',
    'empty': r'is_empty|empty_state|\.is_empty\(\)',
    'current': r'is_current|current|is_last',
    'hidden': r'is_open|expanded',
    'activepage': r'active',
    'filled': r'filled|ch != ',
    'frontmost': r'depth',
    'index': r'depth',
}

PROSE_EVIDENCE_OVERRIDE = {
    # Modal delegates to CloseButton; prose mentioning an "active theme"
    # must not count as evidence of a pressed style. CloseButton now uses the
    # shared animated press ramp instead of a raw `.active` style listener.
    ('Modal', 'active'): r'pressed_with_background(?:_ramp)?\(',
    # Switch's pressed background now feeds the animated track target from the
    # same interaction slot its render props read, rather than using `.active`.
    ('Switch', 'pressed'): r'interaction_state\.pressed',
    # Checkbox presses only its indeterminate background. Require the color
    # branch and its animated control layer, not just a stored press flag.
    ('Checkbox', 'pressed'):
        r'(?m)^\s*let control_bg_target = if self\.is_indeterminate \{\s*'
        r'if is_pressed \{\s*accent_hover\s*\} else \{\s*accent_color\s*\}'
        r'[\s\S]*?^\s*let control_background = easing_bg_layer\(\s*'
        r'&self\.id,\s*"control-bg",\s*control_bg_target,'
        r'[\s\S]*?^\s*boxel = boxel\.child\(control_background\);',
    # The picker records hover through GPUI's event handler on the stable
    # interaction slot; it does not use the Div style helper `.hover(...)`.
    ('ColorSwatchPicker', 'hover'): r'\.on_hover\(',
}

# Prose states this port does not draw, with the reason.
PROSE_WONT_DO = {
    # React Aria's drag-and-drop reordering, which no list here implements.
    ('Table', 'droptarget'): 'no-drag-and-drop',
    ('Table', 'dragging'): 'no-drag-and-drop',
    # The docs claim these, and the component's own stylesheet has no rule for
    # them: `slider.css` styles no hover, `tag.css` no press. Following the CSS
    # rather than the prose is the same choice `design_audit.py` makes.
    ('Slider', 'hover'): 'not-in-the-stylesheet',
    ('ColorSlider', 'hover'): 'not-in-the-stylesheet',
    ('TagGroup', 'pressed'): 'not-in-the-stylesheet',
    # v3 rings the panel itself when the focus lands on it rather than on
    # something inside; here the panel takes the focus on open, so a ring would
    # be permanent.
    ('Popover', 'focus'): 'panel-holds-focus',
    # No prop can disable a table, so nothing can put it in that state.
    ('Table', 'disabled'): 'no-disabled-prop',
}

# A state drawn by a component this one composes.
PROSE_ELSEWHERE = {
    # An overlay's hover and press states belong to the close button and the
    # buttons inside it. All three dialogs compose `CloseButton` now -- they used
    # to hand-roll a circle with its own `.hover`, which is not a shape v3 has.
    ('AlertDialog', 'hover'): 'close_button.rs',
    ('Modal', 'hover'): 'close_button.rs',
    ('Drawer', 'hover'): 'close_button.rs',
    ('AlertDialog', 'active'): 'button.rs',
    # Modal's page scopes Active to the close button alone -- its panel and
    # trigger hold no press of their own, so the evidence is the close
    # button's `.active`.
    ('Modal', 'active'): 'close_button.rs',
    # The drawer's own sheet presses `.drawer__trigger` (built by the caller);
    # inside the component the only pressed thing is the composed close
    # button, which is where the evidence lives.
    ('Drawer', 'active'): 'close_button.rs',
    # These compose an `Input`, which is what hovers and takes the focus.
    ('ComboBox', 'focus'): 'input.rs',
    # A `Disclosure` is a one-item `Accordion`.
    ('Disclosure', 'focus'): 'accordion.rs',
    # A `TextArea` is an `Input` with a taller box: the element the pointer is
    # over, and the one that hovers, is the field.
    ('TextArea', 'hover'): 'input.rs',
}

# The page's module, where the component's name does not give it away.
PROSE_MODULE = {
    'ColorArea': 'color_picker.rs',
    'ColorField': 'color_picker.rs',
    'ColorPicker': 'color_picker.rs',
    'ColorSlider': 'color_picker.rs',
    'ColorSwatchPicker': 'color_picker.rs',
    'DisclosureGroup': 'disclosure.rs',
    'SearchField': 'input.rs',
    'TextField': 'input.rs',
    'TextArea': 'textarea.rs',
    'InputOTP': 'input_otp.rs',
    'DatePicker': 'date_picker.rs',
    'DateRangePicker': 'date_picker.rs',
    'DateField': 'date_picker.rs',
    'RangeCalendar': 'range_calendar.rs',
    'AlertDialog': 'alert_dialog.rs',
    'ListBox': 'list_box.rs',
    'TagGroup': 'tag_group.rs',
    'NumberField': 'number_field.rs',
    'RadioGroup': 'radio_group.rs',
    'ToggleButton': 'toggle_button.rs',
    'InputGroup': 'input_group.rs',
    'ComboBox': 'combo_box.rs',
    'ProgressBar': 'progress.rs',
    'ProgressCircle': 'progress.rs',
}


def prose_states():
    """`{page: [normalised state, ...]}` from each page's Interactive States."""
    # No silent zero: an unreadable bundle is a broken audit, not a clean one.
    text = read_path(BUNDLE, errors='replace')
    out, page = {}, None
    for m in re.finditer(r'^(#|###) (.+?)[ \t]*$', text, re.M):
        if m.group(1) == '#':
            page = m.group(2).strip()
        elif m.group(2).strip() == 'Interactive States' and page:
            chunk = text[m.end():]
            nxt = re.search(r'^#{1,4} ', chunk, re.M)
            chunk = chunk[:nxt.start()] if nxt else chunk
            names = [re.sub(r'[^a-z]', '', n.lower())
                     for n in re.findall(r'^\* \*\*(.+?)\*\*', chunk.strip(), re.M)]
            if names:
                out.setdefault(page, names)
    return out


def module_for(page):
    if page in PROSE_MODULE:
        return PROSE_MODULE[page]
    return re.sub(r'(?<!^)(?=[A-Z])', '_', page).lower() + '.rs'


def statuses(path):
    """The `status-*` utilities a stylesheet applies."""
    text = read_path(path, errors='replace')
    return sorted(set(re.findall(r'status-[a-z-]+', text)))


def self_test():
    """Known-positive and known-negative proof for component press mappings.

    Modal's prose scopes its Active state to the close button, and
    `close_button.rs` draws the press through the shared press ramp. Modal's override
    requires that concrete call rather than the shared pattern's bare word
    "active", which can also appear in comments about the theme. The positives
    pin the mapping to `close_button.rs` and its `.active(` call. The negative is the regression this test
    is for: before the mapping existed, the prose pass read `modal.rs`,
    which matches nothing, so removing the mapping (or the close button's
    `.active`) must resurface as a loud MISSING, never a silent pass.
    """
    failures = []

    def expect(condition, message):
        if not condition:
            failures.append(message)

    wired = REQUIRED['status-focused-field']
    for radius in ['None', 'Some(radius)']:
        for helper in ['apply_field_chrome',
                       'apply_field_chrome_with_focus_ring',
                       'apply_field_chrome_overlay']:
            focused = (helper + '(field, variant, invalid,\n'
                       '    focused, ' + radius + ', cx)')
            unfocused = focused.replace('    focused,', '    false,')
            expect(wired(focused),
                   helper + ' focus must read the flag before ' + radius)
            expect(not wired(unfocused),
                   'a radius argument must not disguise a literal false focus '
                   'flag in ' + helper)
            expect(wired(unfocused + ';\n' + focused),
                   'an unfocused sibling must not hide a real focused ' + helper)
            expect(not wired(helper + '(field, variant, focused, false, '
                             + radius + ', cx)'),
                   'the invalid flag must not stand in for the focus argument '
                   'of ' + helper)

    # The ringless pairing: a clipping shell takes the chrome without a ring
    # and hangs the ring on a non-clipping carrier. All three halves are
    # load-bearing, so each is removed in turn and must fail.
    ringless = ('let ring = crate::util::field_ring_color(is_invalid, focused,\n'
                '    show_focus_ring, cx);\n'
                'field = crate::util::apply_field_chrome_ringless(field,\n'
                '    self.variant, is_invalid, focused, show_focus_ring,\n'
                '    Some(radius), cx);\n'
                'field = crate::util::with_field_ring_overlay(field, ring,\n'
                '    radius, cx);\n')
    expect(wired(ringless),
           'the ringless chrome plus a focus-resolved ring hung on an overlay '
           'must count as a wired field focus')
    expect(wired(ringless.replace('with_field_ring_overlay(field, ring,',
                                  'field_ring_carrier(field, ring,')),
           'the carrier spelling of the hung ring must count too')
    expect(not wired(ringless.replace('is_invalid, focused, show_focus_ring,\n'
                                      '    Some(radius), cx);',
                                      'is_invalid, false, show_focus_ring,\n'
                                      '    Some(radius), cx);')),
           'ringless chrome with a literal false focus flag must not pass')
    expect(not wired(ringless.replace('field_ring_color(is_invalid, focused,',
                                      'field_ring_color(is_invalid, false,')),
           'a ring resolved from a literal false must not pass')
    expect(not wired(re.sub(r'field = crate::util::with_field_ring_overlay'
                            r'[\s\S]*', '', ringless)),
           'ringless chrome whose ring is never hung must not pass: the '
           'ringless helper paints no ring by design')
    expect(not wired('field = crate::util::apply_field_chrome_ringless(field,\n'
                     '    self.variant, is_invalid, focused, show_focus_ring,\n'
                     '    Some(radius), cx);\n'),
           'the ringless call alone must never stand for a focus state')

    def module_source(module):
        path = SRC + module
        return (read_path(path, errors='replace')
                if module_exists(path) else '')

    def mapped_source(page, state, elsewhere):
        module = elsewhere.get((page, state)) or module_for(page)
        return module_source(module)

    pattern = (PROSE_EVIDENCE_OVERRIDE.get(('Modal', 'active'))
               or PROSE_EVIDENCE.get('active'))
    expect(pattern is not None, 'no PROSE_EVIDENCE for the active state')

    # Known positive: the mapping points at the close button, and the close
    # button really draws its press through `.active`.
    expect(PROSE_ELSEWHERE.get(('Modal', 'active')) == 'close_button.rs',
           "Modal's active state is not mapped to close_button.rs")
    close_button = module_source('close_button.rs')
    expect(bool(re.search(r'pressed_with_background(?:_ramp)?\(', close_button)),
           'close_button.rs no longer draws its press through the shared ramp')
    if pattern:
        expect(bool(re.search(pattern, close_button)),
               'close_button.rs no longer matches the active evidence pattern')

    # Known negative: without the mapping the prose pass falls back to
    # modal.rs, which matches nothing -- so deleting the mapping cannot pass
    # silently.
    without_modal = {k: v for k, v in PROSE_ELSEWHERE.items()
                     if k != ('Modal', 'active')}
    if pattern:
        expect(not re.search(pattern, mapped_source('Modal', 'active',
                                                    without_modal)),
               'modal.rs now matches the active pattern on its own; the '
               'mapping is no longer load-bearing and this test guards '
               'nothing')

    checkbox = module_source('checkbox.rs')
    pressed = PROSE_EVIDENCE_OVERRIDE[('Checkbox', 'pressed')]
    expect(bool(re.search(pressed, checkbox)),
           'Checkbox pressed must reach the animated control background')
    for old, new in [
            ('if is_pressed {', 'if false {'),
            ('if is_pressed {', 'if is_hovered {'),
            ('accent_hover\n', 'accent_color\n'),
            ('"control-bg",\n            control_bg_target,',
             '"control-bg",\n            accent_color,'),
            ('boxel = boxel.child(control_background);',
             'boxel = boxel.child(fill_background);')]:
        broken = checkbox.replace(old, new)
        expect(broken != checkbox, 'Checkbox negative fixture did not mutate: ' + old)
        expect(not re.search(pressed, broken),
               'Checkbox pressed must reject broken wiring: ' + old)

    if failures:
        print('self-test FAIL')
        for failure in failures:
            print('- %s' % failure)
        return 1
    print('self-test PASS: the field-focus reader takes every chrome spelling '
          '(plain, with_focus_ring, overlay) at its documented argument '
          'position, rejects a literal false and a neighbouring flag standing '
          'in for it, and accepts the ringless shells only when the ring they '
          'do not paint is resolved from a focus flag and hung on a carrier; '
          'Modal active resolves to close_button.rs and its shared press ramp; '
          'Checkbox pressed requires its indeterminate color branch to reach '
          'the animated control background')
    return 0


def main():
    if '--self-test' in sys.argv[1:]:
        return self_test()
    if not os.path.exists(BUNDLE):
        print('no docs bundle at %s' % BUNDLE)
        return 1
    missing_css = [sheet for sheet in MODULE
                   if not os.path.exists(os.path.join(CSS, sheet + '.css'))]
    if missing_css:
        print('no CSS cache at %s -- run `python .shots/design_audit.py --fetch`' % CSS)
        print('missing stylesheets: %s' % ', '.join(sorted(missing_css)))
        return 1
    sources = {}
    claimed = drawn = excused = 0
    missing, unmapped = [], []
    by_reason = {}

    for name in sorted(os.listdir(CSS)):
        if not name.endswith('.css'):
            continue
        sheet = name[:-4]
        # `utilities.css` is where the states are *defined*.
        if sheet == 'utilities':
            continue
        states = statuses(os.path.join(CSS, name))
        if not states:
            # A sheet with no state utilities has nothing to ask about.
            continue
        if sheet not in MODULE:
            unmapped.append(sheet)
            continue
        for status in states:
            key = (sheet, status)
            module = ELSEWHERE.get(key, MODULE[sheet])
            if module not in sources:
                path = SRC + module
                sources[module] = (read_path(path, errors='replace')
                                   if module_exists(path) else '')
            code = sources[module]
            claimed += 1
            if key in WONT_DO:
                excused += 1
                by_reason[WONT_DO[key]] = by_reason.get(WONT_DO[key], 0) + 1
                continue
            pattern = EVIDENCE_OVERRIDE.get(key) or EVIDENCE.get(status)
            if pattern is None:
                missing.append('%-22s %-22s (no EVIDENCE for this state)' % (sheet, status))
                continue
            required = None if key in EVIDENCE_OVERRIDE else REQUIRED.get(status)
            if required and not required(code):
                missing.append('%-22s %-22s %s: called, but never with a focus flag'
                               % (sheet, status, module))
                continue
            if re.search(pattern, code):
                drawn += 1
            else:
                missing.append('%-22s %-22s %s: /%s/' % (sheet, status, module, pattern))

    # --- second pass: the states the docs state in prose -------------------
    prose_claimed = prose_drawn = prose_excused = 0
    for page, states in sorted(prose_states().items()):
        module = module_for(page)
        path = SRC + module
        if not module_exists(path):
            missing.append('%-22s %-22s (no module named %s)' % (page, '-', module))
            continue
        if module not in sources:
            sources[module] = read_path(path, errors='replace')
        for state in states:
            prose_claimed += 1
            elsewhere = PROSE_ELSEWHERE.get((page, state))
            if elsewhere:
                if elsewhere not in sources:
                    sources[elsewhere] = read_path(SRC + elsewhere, errors='replace')
                code = sources[elsewhere]
            else:
                code = sources[module]
            if (page, state) in PROSE_WONT_DO:
                prose_excused += 1
                reason = PROSE_WONT_DO[(page, state)]
                by_reason[reason] = by_reason.get(reason, 0) + 1
                continue
            pattern = PROSE_EVIDENCE_OVERRIDE.get((page, state)) or PROSE_EVIDENCE.get(state)
            if pattern is None:
                missing.append('%-22s %-22s (no PROSE_EVIDENCE)' % (page, state))
                continue
            if re.search(pattern, code):
                prose_drawn += 1
            else:
                missing.append('%-22s %-22s %s: /%s/' % (page, state, module, pattern))

    for line in missing:
        print('MISSING  ' + line)
    for sheet in unmapped:
        print('UNMAPPED %s.css  (add it to MODULE)' % sheet)

    print()
    print('states claimed  : %d' % claimed)
    print('drawn           : %d' % drawn)
    print('not drawn here  : %d' % excused)
    for reason, n in sorted(by_reason.items(), key=lambda kv: (-kv[1], kv[0])):
        print('    %-22s %d' % (reason, n))
    print('prose states    : %d claimed, %d drawn, %d not drawn here'
          % (prose_claimed, prose_drawn, prose_excused))
    print('MISSING         : %d' % len(missing))
    print('UNMAPPED        : %d' % len(unmapped))
    return 1 if missing or unmapped else 0


if __name__ == '__main__':
    sys.exit(main())
