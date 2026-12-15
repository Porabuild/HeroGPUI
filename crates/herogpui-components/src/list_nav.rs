//! Arrow-key navigation shared by every list-shaped control.
//!
//! v3 sits on React Aria, so a listbox, a select's popover, a dropdown menu and
//! a combo box's suggestions all answer the same four keys the same way. Keeping
//! one implementation means they cannot disagree — and a list that only answers
//! the pointer is not the same control.

/// What a keystroke does to the cursor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    /// Put the cursor on this stop.
    To(usize),
    /// Activate the row the cursor is on.
    Activate,
    /// Not a navigation key.
    Ignore,
}

/// Where `key` moves the cursor, over the rows a keyboard may land on.
///
/// `stops` holds the indices of the selectable rows, in order — sections,
/// separators and disabled rows are left out, so the cursor never stops on
/// something that cannot be chosen. `from` is the cursor's current index into
/// the *item* list, not into `stops`.
///
/// With nothing focused, `down` starts at the top and `up` at the bottom, which
/// is what React Aria does. `wrap` is `shouldFocusWrap`: without it the ends
/// hold instead of joining up.
pub fn resolve(stops: &[usize], from: Option<usize>, key: &str, wrap: bool) -> Move {
    if stops.is_empty() {
        return Move::Ignore;
    }
    let last = stops.len() as i32 - 1;
    let here = from.and_then(|i| stops.iter().position(|s| *s == i));

    let step = |delta: i32| -> Move {
        let next = match here {
            None if delta > 0 => 0,
            None => last,
            Some(pos) => {
                let raw = pos as i32 + delta;
                if raw < 0 {
                    if wrap {
                        last
                    } else {
                        0
                    }
                } else if raw > last {
                    if wrap {
                        0
                    } else {
                        last
                    }
                } else {
                    raw
                }
            }
        };
        stops
            .get(next as usize)
            .copied()
            .map_or(Move::Ignore, Move::To)
    };

    match key {
        "down" => step(1),
        "up" => step(-1),
        "home" => Move::To(stops[0]),
        "end" => Move::To(stops[stops.len() - 1]),
        "enter" | "space" => Move::Activate,
        _ => Move::Ignore,
    }
}

/// How long a typeahead buffer survives without a keystroke.
///
/// React Aria clears after a second of quiet, which is what makes "de" find
/// "Denmark" while a later "n" starts again at "Netherlands" rather than looking
/// for "den".
pub const TYPEAHEAD_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(1000);

/// The letters typed so far, and when the last one arrived.
///
/// Held in the component's keyed state, because a search that reset every frame
/// could only ever match one letter.
#[derive(Clone, Debug, Default)]
pub struct Typeahead {
    query: String,
    last: Option<web_time::Instant>,
}

impl Typeahead {
    /// Adds a keystroke and returns the search it makes.
    ///
    /// Repeating one letter is not a two-letter search: React Aria treats
    /// `aa` as "the next row starting with a", which is how a list of names is
    /// walked by initial.
    pub fn push(&mut self, key: &str, now: web_time::Instant) -> String {
        let stale = self
            .last
            .is_none_or(|last| now.duration_since(last) > TYPEAHEAD_TIMEOUT);
        if stale {
            self.query.clear();
        }
        self.last = Some(now);
        let repeat = !self.query.is_empty() && self.query.chars().all(|c| c.to_string() == key);
        if repeat {
            self.query = key.to_owned();
        } else {
            self.query.push_str(key);
        }
        self.query.clone()
    }

    /// Whether the last keystroke repeated a single letter, in which case the
    /// search starts *after* the cursor rather than at it.
    pub fn is_repeat(&self) -> bool {
        self.query.chars().count() == 1
    }

    /// The characters typed so far.
    pub fn query(&self) -> &str {
        &self.query
    }
}

/// Whether `key` is a character a typeahead should collect.
///
/// One printable character, and not a space: a space activates the focused row
/// in every one of these controls, which is why React Aria only takes it into a
/// search that has already started.
pub fn is_typeahead_key(key: &str) -> bool {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => c.is_alphanumeric(),
        _ => false,
    }
}

/// The row `query` finds, searching from the cursor.
///
/// `labels` is every row's text, indexed like the item list -- a row that cannot
/// be landed on has an empty label, so it is never a match. The search wraps
/// once, so typing the initial of a row above the cursor still finds it.
pub fn typeahead(
    labels: &[String],
    stops: &[usize],
    from: Option<usize>,
    query: &str,
    repeat: bool,
) -> Option<usize> {
    let needle = query.to_lowercase();
    if needle.is_empty() || stops.is_empty() {
        return None;
    }
    // A repeated letter walks to the *next* match; a growing query re-tests the
    // row the cursor is on, so "d" then "e" does not skip "Denmark".
    let start = match (from, repeat) {
        (Some(at), true) => stops.iter().position(|s| *s == at).map_or(0, |p| p + 1),
        (Some(at), false) => stops.iter().position(|s| *s == at).unwrap_or(0),
        (None, _) => 0,
    };
    for step in 0..stops.len() {
        let index = stops[(start + step) % stops.len()];
        let label = labels.get(index).map_or_default(String::as_str);
        if label.to_lowercase().starts_with(&needle) {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn down_from_nothing_starts_at_the_top() {
        assert_eq!(resolve(&[1, 2, 4], None, "down", false), Move::To(1));
    }

    #[test]
    fn up_from_nothing_starts_at_the_bottom() {
        assert_eq!(resolve(&[1, 2, 4], None, "up", false), Move::To(4));
    }

    #[test]
    fn skips_the_rows_that_are_not_stops() {
        // 3 is a separator, so Down from 2 lands on 4.
        assert_eq!(resolve(&[1, 2, 4], Some(2), "down", false), Move::To(4));
    }

    #[test]
    fn the_ends_hold_without_wrap() {
        assert_eq!(resolve(&[1, 2, 4], Some(4), "down", false), Move::To(4));
        assert_eq!(resolve(&[1, 2, 4], Some(1), "up", false), Move::To(1));
    }

    #[test]
    fn the_ends_join_up_with_wrap() {
        assert_eq!(resolve(&[1, 2, 4], Some(4), "down", true), Move::To(1));
        assert_eq!(resolve(&[1, 2, 4], Some(1), "up", true), Move::To(4));
    }

    #[test]
    fn home_and_end_jump() {
        assert_eq!(resolve(&[1, 2, 4], Some(2), "home", false), Move::To(1));
        assert_eq!(resolve(&[1, 2, 4], Some(2), "end", false), Move::To(4));
    }

    #[test]
    fn enter_and_space_activate() {
        assert_eq!(resolve(&[1], Some(1), "enter", false), Move::Activate);
        assert_eq!(resolve(&[1], Some(1), "space", false), Move::Activate);
    }

    #[test]
    fn anything_else_is_ignored() {
        assert_eq!(resolve(&[1], Some(1), "a", false), Move::Ignore);
        assert_eq!(resolve(&[], None, "down", false), Move::Ignore);
    }

    #[test]
    fn typeahead_finds_the_first_match_from_the_cursor() {
        let labels: Vec<String> = ["Argentina", "Belgium", "Denmark", "Brazil"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let stops = [0, 1, 2, 3];
        assert_eq!(typeahead(&labels, &stops, None, "b", true), Some(1));
        // Case does not matter, and a growing query re-tests the current row.
        assert_eq!(typeahead(&labels, &stops, Some(2), "DEN", false), Some(2));
    }

    #[test]
    fn a_repeated_letter_walks_the_matches() {
        let labels: Vec<String> = ["Belgium", "Brazil", "Denmark"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let stops = [0, 1, 2];
        assert_eq!(typeahead(&labels, &stops, Some(0), "b", true), Some(1));
        // And wraps back round.
        assert_eq!(typeahead(&labels, &stops, Some(1), "b", true), Some(0));
    }

    #[test]
    fn typeahead_skips_rows_that_are_not_stops() {
        let labels: Vec<String> = ["Section", "Belgium"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        // 0 is a heading, so "s" matches nothing.
        assert_eq!(typeahead(&labels, &[1], None, "s", true), None);
    }

    #[test]
    fn nothing_matches_nothing() {
        let labels = vec!["Belgium".to_owned()];
        assert_eq!(typeahead(&labels, &[0], None, "", true), None);
        assert_eq!(typeahead(&labels, &[0], None, "z", true), None);
        assert_eq!(typeahead(&[], &[], None, "b", true), None);
    }

    #[test]
    fn the_buffer_clears_after_the_timeout() {
        let mut ta = Typeahead::default();
        let t0 = web_time::Instant::now();
        assert_eq!(ta.push("d", t0), "d");
        assert_eq!(
            ta.push("e", t0 + std::time::Duration::from_millis(200)),
            "de"
        );
        // A second of quiet starts a new search.
        assert_eq!(ta.push("n", t0 + std::time::Duration::from_secs(3)), "n");
    }

    #[test]
    fn a_repeated_letter_is_not_a_two_letter_search() {
        let mut ta = Typeahead::default();
        let t0 = web_time::Instant::now();
        assert_eq!(ta.push("b", t0), "b");
        assert_eq!(
            ta.push("b", t0 + std::time::Duration::from_millis(100)),
            "b"
        );
        assert!(ta.is_repeat());
        assert_eq!(
            ta.push("r", t0 + std::time::Duration::from_millis(200)),
            "br"
        );
        assert!(!ta.is_repeat());
    }

    #[test]
    fn only_single_printable_characters_are_collected() {
        assert!(is_typeahead_key("a"));
        assert!(is_typeahead_key("7"));
        assert!(!is_typeahead_key("space"));
        assert!(!is_typeahead_key("enter"));
        assert!(!is_typeahead_key("-"));
        assert!(!is_typeahead_key(""));
    }
}

/// Property tests over the contract the doc comments and React Aria's
/// `ListKeyboardDelegate` / `useTypeSelect` state. Case counts are kept small:
/// the cores are pure, so a few hundred shrinkable cases per property is ample.
#[cfg(test)]
mod properties {
    use super::*;
    use proptest::prelude::*;
    use std::collections::BTreeSet;
    use std::time::Duration;

    const NAV_KEYS: [&str; 4] = ["down", "up", "home", "end"];

    fn config() -> ProptestConfig {
        ProptestConfig::with_cases(256)
    }

    /// Strictly increasing item indices, as `stops` always is.
    fn stops_strategy(min: usize) -> impl Strategy<Value = Vec<usize>> {
        proptest::collection::btree_set(0usize..40, min..12)
            .prop_map(|set: BTreeSet<usize>| set.into_iter().collect())
    }

    /// A non-empty `stops` plus the position (into `stops`) of a stop to start from.
    fn stops_and_pos() -> impl Strategy<Value = (Vec<usize>, usize)> {
        stops_strategy(1).prop_flat_map(|stops| {
            let n = stops.len();
            (Just(stops), 0..n)
        })
    }

    fn nav_key() -> impl Strategy<Value = &'static str> {
        proptest::sample::select(&NAV_KEYS[..])
    }

    proptest! {
        #![proptest_config(config())]

        /// A move only ever lands on a stop; with no stops nothing moves.
        #[test]
        fn a_move_lands_on_a_stop_or_not_at_all(
            stops in stops_strategy(0),
            from in proptest::option::of(0usize..45),
            key in "[a-z]{0,6}|down|up|home|end|enter|space",
            wrap in any::<bool>(),
        ) {
            match resolve(&stops, from, &key, wrap) {
                Move::To(i) => prop_assert!(stops.contains(&i)),
                Move::Activate | Move::Ignore => {}
            }
            if stops.is_empty() {
                prop_assert_eq!(resolve(&stops, from, &key, wrap), Move::Ignore);
            }
        }

        /// Over a non-empty list the four arrows always move; Enter and Space
        /// always activate; any other key is not navigation.
        #[test]
        fn keys_are_classified_the_same_way_everywhere(
            stops in stops_strategy(1),
            from in proptest::option::of(0usize..45),
            wrap in any::<bool>(),
            key in nav_key(),
            other in "[a-z0-9]{1,6}",
        ) {
            prop_assert!(matches!(resolve(&stops, from, key, wrap), Move::To(_)));
            prop_assert_eq!(resolve(&stops, from, "enter", wrap), Move::Activate);
            prop_assert_eq!(resolve(&stops, from, "space", wrap), Move::Activate);
            prop_assume!(!["down", "up", "home", "end", "enter", "space"].contains(&other.as_str()));
            prop_assert_eq!(resolve(&stops, from, &other, wrap), Move::Ignore);
        }

        /// Home is the first stop and End the last, wherever the cursor is, and
        /// pressing either again stays put.
        #[test]
        fn home_and_end_reach_the_extremes_and_are_idempotent(
            stops in stops_strategy(1),
            from in proptest::option::of(0usize..45),
            wrap in any::<bool>(),
        ) {
            let first = stops[0];
            let last = stops[stops.len() - 1];
            prop_assert_eq!(resolve(&stops, from, "home", wrap), Move::To(first));
            prop_assert_eq!(resolve(&stops, from, "end", wrap), Move::To(last));
            prop_assert_eq!(resolve(&stops, Some(first), "home", wrap), Move::To(first));
            prop_assert_eq!(resolve(&stops, Some(last), "end", wrap), Move::To(last));
        }

        /// With nothing focused, Down starts at the top and Up at the bottom.
        #[test]
        fn from_nothing_down_is_first_and_up_is_last(
            stops in stops_strategy(1),
            wrap in any::<bool>(),
        ) {
            prop_assert_eq!(resolve(&stops, None, "down", wrap), Move::To(stops[0]));
            prop_assert_eq!(resolve(&stops, None, "up", wrap), Move::To(stops[stops.len() - 1]));
        }

        /// Without wrap, an arrow never leaves the list: Down never moves
        /// backwards, Up never forwards, and the ends hold.
        #[test]
        fn without_wrap_the_ends_hold((stops, pos) in stops_and_pos()) {
            let here = stops[pos];
            let Move::To(down) = resolve(&stops, Some(here), "down", false) else {
                return Err(TestCaseError::fail("down did not move"));
            };
            let Move::To(up) = resolve(&stops, Some(here), "up", false) else {
                return Err(TestCaseError::fail("up did not move"));
            };
            prop_assert!(down >= here);
            prop_assert!(up <= here);
            if pos + 1 == stops.len() {
                prop_assert_eq!(down, here);
            } else {
                prop_assert_eq!(down, stops[pos + 1]);
            }
            if pos == 0 {
                prop_assert_eq!(up, here);
            } else {
                prop_assert_eq!(up, stops[pos - 1]);
            }
        }

        /// With wrap, Down from the last stop joins up with the first and Up
        /// from the first with the last; one full lap of Down returns home.
        #[test]
        fn with_wrap_the_ends_join_up((stops, pos) in stops_and_pos()) {
            let first = stops[0];
            let last = stops[stops.len() - 1];
            prop_assert_eq!(resolve(&stops, Some(last), "down", true), Move::To(first));
            prop_assert_eq!(resolve(&stops, Some(first), "up", true), Move::To(last));

            let start = stops[pos];
            let mut at = start;
            for _ in 0..stops.len() {
                let Move::To(next) = resolve(&stops, Some(at), "down", true) else {
                    return Err(TestCaseError::fail("down did not move"));
                };
                at = next;
            }
            prop_assert_eq!(at, start);
        }

        /// Away from the boundary Down then Up (and Up then Down) is a no-op,
        /// with or without wrap.
        #[test]
        fn opposite_arrows_cancel_away_from_the_ends(
            (stops, pos) in stops_and_pos(),
            wrap in any::<bool>(),
        ) {
            let start = stops[pos];
            if pos + 1 < stops.len() {
                let Move::To(mid) = resolve(&stops, Some(start), "down", wrap) else {
                    return Err(TestCaseError::fail("down did not move"));
                };
                prop_assert_eq!(resolve(&stops, Some(mid), "up", wrap), Move::To(start));
            }
            if pos > 0 {
                let Move::To(mid) = resolve(&stops, Some(start), "up", wrap) else {
                    return Err(TestCaseError::fail("up did not move"));
                };
                prop_assert_eq!(resolve(&stops, Some(mid), "down", wrap), Move::To(start));
            }
        }
    }

    /// Labels over a tiny mixed-case alphabet so prefixes collide often.
    fn labels_strategy() -> impl Strategy<Value = Vec<String>> {
        proptest::collection::vec("[abAB]{0,3}", 1..10)
    }

    fn labels_and_stops() -> impl Strategy<Value = (Vec<String>, Vec<usize>)> {
        labels_strategy().prop_flat_map(|labels| {
            let n = labels.len();
            let stops = proptest::collection::btree_set(0..n, 0..=n)
                .prop_map(|s| s.into_iter().collect::<Vec<_>>());
            (Just(labels), stops)
        })
    }

    fn matches(label: &str, query: &str) -> bool {
        label.to_lowercase().starts_with(&query.to_lowercase())
    }

    proptest! {
        #![proptest_config(config())]

        /// Typeahead only ever returns a stop whose label starts with the
        /// query (case-insensitively); it finds one whenever any stop
        /// qualifies, because the search wraps over the whole list; an empty
        /// query finds nothing.
        #[test]
        fn typeahead_returns_exactly_an_eligible_stop(
            (labels, stops) in labels_and_stops(),
            from in proptest::option::of(0usize..12),
            query in "[abAB]{1,3}",
            repeat in any::<bool>(),
        ) {
            let found = typeahead(&labels, &stops, from, &query, repeat);
            let any_eligible = stops.iter().any(|i| matches(&labels[*i], &query));
            match found {
                Some(i) => {
                    prop_assert!(stops.contains(&i));
                    prop_assert!(matches(&labels[i], &query));
                }
                None => prop_assert!(!any_eligible),
            }
            prop_assert_eq!(found.is_some(), any_eligible);
            prop_assert_eq!(typeahead(&labels, &stops, from, "", repeat), None);
        }

        /// A growing (non-repeat) query re-tests the row the cursor is on, so
        /// a cursor on a row the query is a prefix of stays put.
        #[test]
        fn a_growing_query_keeps_a_matching_cursor(
            labels in proptest::collection::vec("[abAB]{1,3}", 1..10),
            pick in any::<proptest::sample::Index>(),
            len in 1usize..=3,
        ) {
            let stops: Vec<usize> = (0..labels.len()).collect();
            let at = pick.index(labels.len());
            let query: String = labels[at].chars().take(len).collect();
            prop_assert_eq!(typeahead(&labels, &stops, Some(at), &query, false), Some(at));
        }

        /// Case never changes which row is found.
        #[test]
        fn typeahead_ignores_case(
            (labels, stops) in labels_and_stops(),
            from in proptest::option::of(0usize..12),
            query in "[abAB]{1,3}",
            repeat in any::<bool>(),
        ) {
            prop_assert_eq!(
                typeahead(&labels, &stops, from, &query.to_uppercase(), repeat),
                typeahead(&labels, &stops, from, &query.to_lowercase(), repeat),
            );
        }

        /// Repeating one letter inside the timeout is always the one-letter
        /// search ("aaa" is "a", not "aaa"), and is flagged as a repeat.
        #[test]
        fn a_repeated_letter_stays_a_one_letter_search(
            letter in "[a-z0-9]",
            presses in 1usize..8,
            gap in 0u64..=1000,
        ) {
            let mut ta = Typeahead::default();
            let t0 = web_time::Instant::now();
            for n in 0..presses {
                let at = t0 + Duration::from_millis(gap * n as u64);
                prop_assert_eq!(ta.push(&letter, at), letter.clone());
                prop_assert!(ta.is_repeat());
            }
            prop_assert_eq!(ta.query(), letter.as_str());
        }

        /// Whatever was typed, `push` returns the buffer, the buffer ends in
        /// the key just pressed, and `is_repeat` means "one character".
        #[test]
        fn push_reports_the_buffer_it_holds(
            keys in proptest::collection::vec("[a-c]", 1..10),
            gaps in proptest::collection::vec(0u64..=1000, 10),
        ) {
            let mut ta = Typeahead::default();
            let mut at = web_time::Instant::now();
            for (key, gap) in keys.iter().zip(gaps) {
                at += Duration::from_millis(gap);
                let returned = ta.push(key, at);
                prop_assert_eq!(returned.as_str(), ta.query());
                prop_assert!(ta.query().ends_with(key.as_str()));
                prop_assert_eq!(ta.is_repeat(), ta.query().chars().count() == 1);
            }
            prop_assert!(ta.query().chars().count() <= keys.len());
        }

        /// Quiet for longer than the timeout starts a new search; a gap up to
        /// and including the timeout continues the old one.
        #[test]
        fn the_timeout_boundary_separates_searches(
            first in "[a-c]{1,3}",
            key in "[x-z]",
            gap in 0u64..3000,
        ) {
            let mut ta = Typeahead::default();
            let t0 = web_time::Instant::now();
            for (n, ch) in first.chars().enumerate() {
                ta.push(&ch.to_string(), t0 + Duration::from_millis(n as u64));
            }
            let before = ta.query().to_owned();
            let last = t0 + Duration::from_millis(first.chars().count() as u64 - 1);
            let after = ta.push(&key, last + Duration::from_millis(gap));
            if gap > 1000 {
                prop_assert_eq!(after, key);
            } else {
                prop_assert_eq!(after, format!("{before}{key}"));
            }
        }

        /// Exactly one alphanumeric character is a typeahead key; nothing
        /// longer is, and neither is whitespace.
        #[test]
        fn typeahead_keys_are_a_single_alphanumeric_character(
            c in proptest::char::any(),
            long in "\\PC{2,6}",
        ) {
            prop_assert_eq!(is_typeahead_key(&c.to_string()), c.is_alphanumeric());
            prop_assert!(!is_typeahead_key(&long));
            prop_assert!(!is_typeahead_key(" "));
        }
    }
}
