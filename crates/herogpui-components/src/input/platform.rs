use super::*;

pub(crate) fn char_to_utf16(value: &str, offset: usize) -> usize {
    value.chars().take(offset).map(char::len_utf16).sum()
}

pub(crate) fn utf16_to_char(value: &str, offset: usize) -> usize {
    let mut units = 0;
    value
        .chars()
        .take_while(|ch| {
            units += ch.len_utf16();
            units <= offset
        })
        .count()
}

pub(super) struct PlatformTextInput {
    pub(super) state: Entity<InputState>,
    pub(super) on_edit: TextCallback,
    pub(super) input_type: InputType,
    pub(super) max_length: Option<usize>,
    pub(super) multiline: bool,
    pub(super) bounds: gpui::Bounds<Pixels>,
    pub(super) font: gpui::Font,
    pub(super) text_left: Option<Pixels>,
    pub(super) font_size: Pixels,
    pub(super) line_height: Pixels,
    pub(super) paragraphs: Entity<Vec<gpui::Bounds<Pixels>>>,
}

impl PlatformTextInput {
    pub(super) fn replace(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        marked_selection: Option<Option<std::ops::Range<usize>>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let changed = self.state.update(cx, |state, cx| {
            if state.is_read_only || !state.is_successful {
                return false;
            }
            let range = range
                .map(|range| {
                    utf16_to_char(&state.value, range.start)..utf16_to_char(&state.value, range.end)
                })
                .or_else(|| state.marked.clone())
                .unwrap_or_else(|| {
                    let (start, end) = state.selection().unwrap_or((state.cursor, state.cursor));
                    start..end
                });
            let old_value = state.value.clone();
            let old_cursor = state.cursor;
            let old_anchor = state.anchor;
            state.anchor = Some(range.start);
            state.cursor = range.end;
            let mut inserted = false;
            for ch in text.chars() {
                if (ch == '\n' && self.multiline || !ch.is_control())
                    && state_accepts(state, ch, self.input_type, self.max_length)
                {
                    insert_char(state, ch);
                    inserted = true;
                }
            }
            if text.is_empty() {
                delete_selection(state);
            } else if !inserted {
                state.cursor = old_cursor;
                state.anchor = old_anchor;
                return false;
            }
            let end = state.cursor;
            state.anchor = None;
            state.marked = marked_selection
                .as_ref()
                .and_then(|_| (end > range.start).then_some(range.start..end));
            if let Some(Some(selection)) = marked_selection {
                let inserted: String = state
                    .value
                    .chars()
                    .skip(range.start)
                    .take(end - range.start)
                    .collect();
                state.anchor = Some(range.start + utf16_to_char(&inserted, selection.start));
                state.cursor = range.start + utf16_to_char(&inserted, selection.end);
            }
            cx.notify();
            state.value != old_value
        });
        if changed {
            let value = self.state.read(cx).value.clone();
            (self.on_edit)(&value, window, cx);
        }
    }
}

impl gpui::InputHandler for PlatformTextInput {
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::UTF16Selection> {
        let state = self.state.read(cx);
        let (start, end) = state.selection().unwrap_or((state.cursor, state.cursor));
        Some(gpui::UTF16Selection {
            range: char_to_utf16(&state.value, start)..char_to_utf16(&state.value, end),
            reversed: state.anchor.is_some_and(|anchor| anchor > state.cursor),
        })
    }

    fn marked_text_range(
        &mut self,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<std::ops::Range<usize>> {
        let state = self.state.read(cx);
        state.marked.as_ref().map(|range| {
            char_to_utf16(&state.value, range.start)..char_to_utf16(&state.value, range.end)
        })
    }

    fn text_for_range(
        &mut self,
        range: std::ops::Range<usize>,
        actual: &mut Option<std::ops::Range<usize>>,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        let value = &self.state.read(cx).value;
        let start = utf16_to_char(value, range.start);
        let end = utf16_to_char(value, range.end);
        let resolved = char_to_utf16(value, start)..char_to_utf16(value, end);
        *actual = Some(resolved.clone());
        if self.input_type.masks() {
            // The browser IME mirror is a textarea. Do not expose secrets
            // through it. Its selection offsets count UTF-16 code units.
            return Some("•".repeat(resolved.len()));
        }
        Some(
            value
                .chars()
                .skip(start)
                .take(end.saturating_sub(start))
                .collect(),
        )
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.replace(range, text, None, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<std::ops::Range<usize>>,
        text: &str,
        selection: Option<std::ops::Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.replace(range, text, Some(selection), window, cx);
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.marked = None;
            cx.notify();
        });
    }

    fn set_selected_text_range(
        &mut self,
        range: std::ops::Range<usize>,
        _: &mut Window,
        cx: &mut App,
    ) {
        self.state.update(cx, |state, cx| {
            state.anchor = Some(utf16_to_char(&state.value, range.start));
            state.cursor = utf16_to_char(&state.value, range.end);
            cx.notify();
        });
    }

    fn text_length_utf16(&mut self, _: &mut Window, cx: &mut App) -> Option<usize> {
        Some(self.state.read(cx).value.encode_utf16().count())
    }

    fn accepts_text_input(&mut self, _: &mut Window, cx: &mut App) -> bool {
        let state = self.state.read(cx);
        !state.is_read_only && state.is_successful
    }

    fn prefers_ime_for_printable_keys(&mut self, _: &mut Window, _: &mut App) -> bool {
        true
    }

    fn element_bounds(&mut self, _: &mut Window, _: &mut App) -> Option<gpui::Bounds<Pixels>> {
        Some(self.bounds)
    }

    fn bounds_for_range(
        &mut self,
        range: std::ops::Range<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<gpui::Bounds<Pixels>> {
        let state = self.state.read(cx);
        let start = utf16_to_char(&state.value, range.start);
        let end = utf16_to_char(&state.value, range.end);
        let shown = displayed_value(state, self.input_type.masks());
        let (line, offset, bounds) = if self.multiline {
            let prefix: String = shown.chars().take(start).collect();
            let paragraph = prefix.chars().filter(|&ch| ch == '\n').count();
            let offset = prefix.rsplit('\n').next()?.chars().count();
            (
                shown.split('\n').nth(paragraph)?,
                offset,
                *self.paragraphs.read(cx).get(paragraph)?,
            )
        } else {
            // The input element includes padding, icons and optional addons.
            // Use the same measured text origin as pointer selection.
            let mut bounds = self.bounds;
            bounds.origin.x = self.text_left.unwrap_or(bounds.left());
            (shown.as_str(), start, bounds)
        };
        let size = self.font_size;
        let height = self.line_height;
        let run = gpui::TextRun {
            len: line.len(),
            font: self.font.clone(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_text(
                line.to_owned().into(),
                size,
                &[run],
                self.multiline.then_some(bounds.size.width.max(px(1.))),
                None,
            )
            .ok()?;
        let shaped = shaped.first()?;
        let left = shaped.position_for_index(char_to_byte(line, offset), height)?;
        let right = shaped
            .position_for_index(
                char_to_byte(line, offset + end.saturating_sub(start)),
                height,
            )
            .unwrap_or(left);
        let y = if self.multiline {
            bounds.top()
        } else {
            bounds.top() + (bounds.size.height - height) / 2.
        };
        Some(gpui::Bounds::new(
            gpui::point(bounds.left() + left.x, y + left.y),
            gpui::size(
                if left.y == right.y {
                    (right.x - left.x).max(px(1.))
                } else {
                    px(1.)
                },
                height,
            ),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        let state = self.state.read(cx);
        let shown = displayed_value(state, self.input_type.masks());
        let offset = if self.multiline {
            char_at_point(
                &shown,
                point,
                self.paragraphs.read(cx),
                &self.font,
                self.font_size,
                self.line_height,
                window,
            )?
        } else {
            char_at_x(
                &shown,
                point.x - self.text_left.unwrap_or(self.bounds.left()),
                &self.font,
                self.font_size,
                window,
            )
        };
        Some(char_to_utf16(&state.value, offset))
    }
}
