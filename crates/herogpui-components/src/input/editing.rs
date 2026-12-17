use super::*;

// -- char-index editing helpers -------------------------------------------

/// Checks a whole value against the v3 field constraints.
pub(super) fn validate_value(
    value: &str,
    input_type: InputType,
    min_length: Option<usize>,
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    pattern: Option<&dyn Fn(&str) -> bool>,
) -> InputValidity {
    // An empty field is "not yet filled in", not invalid; `is_required` is the
    // prop that speaks to emptiness.
    if value.is_empty() {
        return InputValidity::Valid;
    }

    if let Some(f) = pattern {
        if !f(value) {
            return InputValidity::PatternMismatch;
        }
    }

    if min_length.is_some_and(|n| value.chars().count() < n) {
        return InputValidity::TooShort;
    }

    // The numeric bounds only mean anything for a numeric field with a
    // parsable value.
    if input_type == InputType::Number {
        if let Ok(n) = value.parse::<f64>() {
            if min.is_some_and(|lo| n < lo) {
                return InputValidity::BelowMin;
            }
            if max.is_some_and(|hi| n > hi) {
                return InputValidity::AboveMax;
            }
            if let Some(step) = step.filter(|s| *s > 0.0) {
                let base = min.unwrap_or(0.0);
                let steps = (n - base) / step;
                if (steps - steps.round()).abs() > 1e-6 {
                    return InputValidity::OffStep;
                }
            }
        }
    }

    InputValidity::Valid
}

/// Refreshes the stored validity mirror after an accepted edit. `render`
/// writes that mirror, so without this it is one frame old — and an
/// `on_change` may submit the enclosing `Form` synchronously (the auto-submit
/// v3's own docs invite) before any frame catches up, reading the routed
/// server error the edit just answered as still blocking. The routed slot is
/// left out — the edit suppressed it — so the mirror is resolved from the
/// builder's own sources exactly as the next render would resolve it with an
/// empty routed slot, HTML5 attribute check included.
pub(super) fn refresh_stored_validity(
    state: &Entity<InputState>,
    is_invalid: bool,
    validation_errors: &[SharedString],
    validate: Option<&crate::validation::Validator<str>>,
    error_message: Option<SharedString>,
    native_valid: &dyn Fn(&str) -> bool,
    cx: &mut App,
) {
    let value = state.read(cx).value().to_owned();
    let mut validity = crate::validation::resolve(
        is_invalid,
        validation_errors,
        validate.and_then(|f| f(&value)),
        error_message,
    );
    if !native_valid(&value) {
        validity.is_invalid = true;
    }
    if state.read(cx).validity() != &validity {
        state.update(cx, |s, _| s.set_validity(validity));
    }
}

/// Whether `ch` may be inserted, honouring `type` and `maxLength`.
///
/// Takes the measured lengths rather than the whole state so it stays a pure
/// function (an `InputState` needs an `App` for its focus handle).
pub(super) fn accepts_char(
    len_chars: usize,
    selected_chars: usize,
    ch: char,
    input_type: InputType,
    max_length: Option<usize>,
) -> bool {
    if !input_type.accepts(ch) {
        return false;
    }
    match max_length {
        // A selection is replaced by the keystroke, so it frees up room.
        Some(max) => len_chars.saturating_sub(selected_chars) < max,
        None => true,
    }
}

/// [`accepts_char`] for a live state.
pub(super) fn state_accepts(
    state: &InputState,
    ch: char,
    input_type: InputType,
    max_length: Option<usize>,
) -> bool {
    let selected = state.selection().map_or(0, |(lo, hi)| hi - lo);
    accepts_char(
        state.value.chars().count(),
        selected,
        ch,
        input_type,
        max_length,
    )
}

pub(super) fn insert_char(state: &mut InputState, ch: char) {
    delete_selection(state);
    // A collapsed anchor can remain after a multi-character platform edit
    // sets the range once and then inserts several characters. Treat the
    // first insertion as a normal caret edit so the next character does not
    // delete the character just inserted.
    state.anchor = None;
    let byte_idx = char_to_byte(&state.value, state.cursor);
    state.value.insert(byte_idx, ch);
    state.cursor += 1;
}

/// Removes the active selection (if any); returns true when it did.
pub(super) fn delete_selection(state: &mut InputState) -> bool {
    if let Some((lo, hi)) = state.selection() {
        let lo_b = char_to_byte(&state.value, lo);
        let hi_b = char_to_byte(&state.value, hi);
        state.value.replace_range(lo_b..hi_b, "");
        state.cursor = lo;
        state.anchor = None;
        true
    } else {
        false
    }
}

/// The char index of the extended grapheme cluster boundary before `cursor`
/// (a char index), so caret motion and deletion never split an emoji, a flag,
/// a ZWJ sequence or a base letter from its combining marks.
pub(super) fn prev_grapheme(value: &str, cursor: usize) -> usize {
    if cursor == 0 {
        return 0;
    }
    let byte = char_to_byte(value, cursor);
    let mut graphemes = unicode_segmentation::GraphemeCursor::new(byte, value.len(), true);
    match graphemes.prev_boundary(value, 0) {
        Ok(Some(prev)) => byte_to_char(value, prev),
        _ => cursor - 1,
    }
}

/// The char index of the extended grapheme cluster boundary after `cursor`;
/// see [`prev_grapheme`].
pub(super) fn next_grapheme(value: &str, cursor: usize) -> usize {
    let byte = char_to_byte(value, cursor);
    if byte >= value.len() {
        return cursor;
    }
    let mut graphemes = unicode_segmentation::GraphemeCursor::new(byte, value.len(), true);
    match graphemes.next_boundary(value, 0) {
        Ok(Some(next)) => byte_to_char(value, next),
        _ => cursor + 1,
    }
}

pub(super) fn backspace(state: &mut InputState) -> bool {
    if delete_selection(state) {
        return true;
    }
    if state.cursor == 0 {
        return false;
    }
    let byte_idx = char_to_byte(&state.value, state.cursor);
    let prev_char = prev_grapheme(&state.value, state.cursor);
    let prev = char_to_byte(&state.value, prev_char);
    state.value.replace_range(prev..byte_idx, "");
    state.cursor = prev_char;
    true
}

pub(super) fn delete(state: &mut InputState) -> bool {
    if delete_selection(state) {
        return true;
    }
    let len = state.value.chars().count();
    if state.cursor >= len {
        return false;
    }
    let byte_idx = char_to_byte(&state.value, state.cursor);
    let next = char_to_byte(&state.value, next_grapheme(&state.value, state.cursor));
    state.value.replace_range(byte_idx..next, "");
    true
}

pub(super) fn move_left(state: &mut InputState, extend: bool) {
    if !extend {
        state.anchor = None;
    } else if state.anchor.is_none() {
        state.anchor = Some(state.cursor);
    }
    state.cursor = prev_grapheme(&state.value, state.cursor);
}

pub(super) fn move_right(state: &mut InputState, extend: bool) {
    if !extend {
        state.anchor = None;
    } else if state.anchor.is_none() {
        state.anchor = Some(state.cursor);
    }
    state.cursor = next_grapheme(&state.value, state.cursor);
}

pub(super) fn move_home(state: &mut InputState, extend: bool) {
    if !extend {
        state.anchor = None;
    } else if state.anchor.is_none() {
        state.anchor = Some(state.cursor);
    }
    state.cursor = 0;
}

pub(super) fn move_end(state: &mut InputState, extend: bool) {
    if !extend {
        state.anchor = None;
    } else if state.anchor.is_none() {
        state.anchor = Some(state.cursor);
    }
    state.cursor = state.value.chars().count();
}

pub(super) fn select_all(state: &mut InputState) {
    state.anchor = Some(0);
    state.cursor = state.value.chars().count();
}

/// The text a char range covers, which is what the clipboard gets.
///
/// Pure, so the tests can reach it: building an `InputState` needs an `App` for
/// its focus handle, and none of the motion logic touches that.
pub(super) fn slice_selection(value: &str, selection: Option<(usize, usize)>) -> Option<String> {
    let (lo, hi) = selection?;
    let lo_b = char_to_byte(value, lo);
    let hi_b = char_to_byte(value, hi);
    Some(value[lo_b..hi_b].to_owned())
}

/// Starts the selection at the caret if `extend` and there is none yet, and
/// clears it otherwise. Every motion begins this way.
pub(super) fn before_move(state: &mut InputState, extend: bool) {
    if !extend {
        state.anchor = None;
    } else if state.anchor.is_none() {
        state.anchor = Some(state.cursor);
    }
}

/// Whether a char counts as part of a word for `move_word`.
pub(super) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where Ctrl+Left / Ctrl+Right lands: over any run of separators, then over
/// the word.
pub(super) fn word_target(value: &str, cursor: usize, forward: bool) -> usize {
    let chars: Vec<char> = value.chars().collect();
    let mut i = cursor.min(chars.len());
    if forward {
        while i < chars.len() && !is_word(chars[i]) {
            i += 1;
        }
        while i < chars.len() && is_word(chars[i]) {
            i += 1;
        }
    } else {
        while i > 0 && !is_word(chars[i - 1]) {
            i -= 1;
        }
        while i > 0 && is_word(chars[i - 1]) {
            i -= 1;
        }
    }
    i
}

pub(super) fn move_word(state: &mut InputState, forward: bool, extend: bool) {
    before_move(state, extend);
    state.cursor = word_target(&state.value, state.cursor, forward);
}

/// What the field draws: the value, or one bullet per char for a password.
///
/// The click maths runs on this rather than on the value, so a masked field maps
/// its own glyph widths.
pub(super) fn displayed_value(state: &InputState, masks: bool) -> String {
    if masks {
        "\u{2022}".repeat(state.value.chars().count())
    } else {
        state.value.clone()
    }
}

/// Which char a pointer at `x` (relative to the text's left edge) is nearest.
///
/// A mouse listener is handed the pointer position and nothing else, so the
/// text's own origin has to be remembered from the previous frame -- see
/// `TEXT_ORIGIN` in `Input::render`. gpui shapes the line for us, and
/// `closest_index_for_x` answers in *bytes*, which the state counts in chars.
pub(super) fn char_at_x(
    value: &str,
    x: Pixels,
    font: &gpui::Font,
    font_size: Pixels,
    window: &mut Window,
) -> usize {
    if value.is_empty() {
        return 0;
    }
    let run = gpui::TextRun {
        len: value.len(),
        font: font.clone(),
        // Shaping needs a colour and does not use it.
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(
        SharedString::from(value.to_owned()),
        font_size,
        &[run],
        None,
    );
    let byte = line.closest_index_for_x(x.max(px(0.)));
    value[..byte.min(value.len())].chars().count()
}

/// The char offset a click lands on inside a wrapped, multi-line body.
///
/// The paragraph is found by the bounds it was painted with, then gpui shapes
/// that paragraph at the width it was given and reports the closest character
/// boundary to the point -- `WrappedLine` derefs to the layout that answers it,
/// so a wrapped line does have a position after all. Returns `None` when no
/// paragraph has been laid out yet, which is any frame before the first paint.
pub(super) fn char_at_point(
    value: &str,
    point: gpui::Point<Pixels>,
    paragraphs: &[gpui::Bounds<Pixels>],
    font: &gpui::Font,
    font_size: Pixels,
    line_height: Pixels,
    window: &mut Window,
) -> Option<usize> {
    let lines: Vec<&str> = value.split('\n').collect();
    let usable = paragraphs.len().min(lines.len());
    if usable == 0 {
        return None;
    }

    // The paragraph the click is inside, else the nearest one vertically: a
    // click in the padding below the last line belongs to the last line.
    let index = (0..usable)
        .find(|&i| {
            let b = paragraphs[i];
            point.y >= b.origin.y && point.y < b.origin.y + b.size.height.max(line_height)
        })
        .unwrap_or_else(|| {
            (0..usable)
                .min_by_key(|&i| {
                    let b = paragraphs[i];
                    let mid = b.origin.y + b.size.height.max(line_height) / 2.;
                    (f32::from(point.y - mid)).abs() as i64
                })
                .unwrap_or(0)
        });

    let offset: usize = lines[..index].iter().map(|l| l.chars().count() + 1).sum();
    let line = lines[index];
    if line.is_empty() {
        return Some(offset);
    }

    let bounds = paragraphs[index];
    let run = gpui::TextRun {
        len: line.len(),
        font: font.clone(),
        // Shaping needs a colour and does not use it.
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let shaped = window
        .text_system()
        .shape_text(
            SharedString::from(line.to_owned()),
            font_size,
            &[run],
            Some(bounds.size.width.max(px(1.))),
            None,
        )
        .ok()?;
    let wrapped = shaped.first()?;
    let local = gpui::point(point.x - bounds.origin.x, point.y - bounds.origin.y);
    let byte = match wrapped.closest_index_for_position(local, line_height) {
        Ok(byte) | Err(byte) => byte,
    };
    Some(offset + line[..byte.min(line.len())].chars().count())
}

/// The char indices bounding the line the caret is on, newlines excluded.
pub(super) fn line_bounds(value: &str, cursor: usize) -> (usize, usize) {
    let chars: Vec<char> = value.chars().collect();
    let mut start = cursor.min(chars.len());
    while start > 0 && chars[start - 1] != '\n' {
        start -= 1;
    }
    let mut end = cursor.min(chars.len());
    while end < chars.len() && chars[end] != '\n' {
        end += 1;
    }
    (start, end)
}

/// Where Up / Down lands in a multiline field, keeping the column where it can.
///
/// The lines are the *logical* ones -- the ones `Enter` puts in. Up and Down
/// keeping to those rather than to visual rows is a deliberate difference from
/// the pointer, which lands on the visual row it was clicked on
/// (`char_at_point`); moving the keyboard caret to visual rows would need the
/// same shaping on every keystroke.
pub(super) fn vertical_target(value: &str, cursor: usize, down: bool) -> usize {
    let (start, end) = line_bounds(value, cursor);
    let column = cursor - start;
    if down {
        let len = value.chars().count();
        if end >= len {
            return len;
        }
        let (next_start, next_end) = line_bounds(value, end + 1);
        (next_start + column).min(next_end)
    } else {
        if start == 0 {
            return 0;
        }
        let (prev_start, prev_end) = line_bounds(value, start - 1);
        (prev_start + column).min(prev_end)
    }
}

pub(super) fn move_vertical(state: &mut InputState, down: bool, extend: bool) {
    before_move(state, extend);
    state.cursor = vertical_target(&state.value, state.cursor, down);
}

pub(super) fn char_to_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map_or(s.len(), |(b, _)| b)
}

/// The char index of a byte offset that sits on a char boundary.
pub(super) fn byte_to_char(s: &str, byte: usize) -> usize {
    s[..byte.min(s.len())].chars().count()
}
