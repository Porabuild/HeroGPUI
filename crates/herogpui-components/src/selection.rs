//! The shared `selectionMode` semantics.
//!
//! Toggle groups, dropdown menus, tables and pickers all answer the same
//! question when an item is activated: what is the selection now? Keeping one
//! implementation means they cannot disagree.

use gpui::SharedString;
use herogpui_core::{SelectionBehavior, SelectionMode};

/// Pinned React Aria's en-US list conjunction, preserving the caller's key order.
pub(crate) fn format_selected_names(names: &[SharedString]) -> String {
    let mut text = String::new();
    for (i, name) in names.iter().enumerate() {
        if i > 0 {
            text.push_str(match (names.len(), i + 1 == names.len()) {
                (2, _) => " and ",
                (_, true) => ", and ",
                _ => ", ",
            });
        }
        text.push_str(name);
    }
    text
}

/// What an unmodified Escape press does in a selectable collection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EscapeKeyBehavior {
    /// Clear a nonempty selection and consume the key.
    #[default]
    ClearSelection,
    /// Leave selection unchanged and let the key bubble.
    None,
}

/// Whether activating an item in `mode` has a selection change to report.
pub(crate) fn reports_changes(mode: SelectionMode) -> bool {
    mode != SelectionMode::None
}

/// Normalizes a keyed selection to the shape of pinned react-stately 3.49.0's
/// `selectedKeys`: a JS `Set`, which collapses duplicates to the first
/// insertion and iterates in insertion order. A single-mode selection holds at
/// most one key — the first the owner (or default) listed.
pub(crate) fn normalize_selection(keys: Vec<SharedString>, multiple: bool) -> Vec<SharedString> {
    let mut out: Vec<SharedString> = Vec::with_capacity(keys.len());
    for key in keys {
        if out.contains(&key) {
            continue;
        }
        out.push(key);
        if !multiple {
            break;
        }
    }
    out
}

/// Toggles `key` in an ordered selection: removing takes it out in place so
/// the remaining keys keep their insertion order; adding appends — the
/// mutation a JS `Set` performs.
pub(crate) fn toggle_key(selection: &mut Vec<SharedString>, key: &SharedString) {
    if let Some(at) = selection.iter().position(|k| k == key) {
        selection.remove(at);
    } else {
        selection.push(key.clone());
    }
}

/// The selection after activating `key`.
///
/// `Single` collapses to just `key` (or clears it, unless
/// `disallow_empty_selection`); `Multiple` toggles membership; `None` is inert.
pub fn next_selection(
    current: &[SharedString],
    key: &SharedString,
    mode: SelectionMode,
    disallow_empty: bool,
) -> Vec<SharedString> {
    let is_selected = current.iter().any(|k| k == key);
    match mode {
        SelectionMode::None => current.to_vec(),
        SelectionMode::Single => {
            if is_selected && !disallow_empty {
                Vec::new()
            } else {
                vec![key.clone()]
            }
        }
        SelectionMode::Multiple => {
            if is_selected {
                if disallow_empty && current.len() == 1 {
                    return current.to_vec();
                }
                current.iter().filter(|k| *k != key).cloned().collect()
            } else {
                let mut next = current.to_vec();
                next.push(key.clone());
                next
            }
        }
    }
}

/// The selection after an activation with React Stately's
/// `selectionBehavior` applied.
///
/// A single-select collection always uses its single-item toggle rule. In a
/// multi-select collection, `Toggle` preserves the existing set while
/// `Replace` selects only the activated key. Callers that received Shift or a
/// platform non-contiguous modifier should use their range/toggle path before
/// calling this helper, just as React Aria does.
pub(crate) fn next_selection_with_behavior(
    current: &[SharedString],
    key: &SharedString,
    mode: SelectionMode,
    behavior: SelectionBehavior,
    disallow_empty: bool,
) -> Vec<SharedString> {
    match (mode, behavior) {
        (SelectionMode::Multiple, SelectionBehavior::Replace) => vec![key.clone()],
        _ => next_selection(current, key, mode, disallow_empty),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(items: &[&str]) -> Vec<SharedString> {
        items
            .iter()
            .map(|s| SharedString::from(s.to_string()))
            .collect()
    }

    #[test]
    fn normalize_keeps_first_insertion_order_and_collapses_duplicates() {
        assert_eq!(
            normalize_selection(keys(&["b", "a", "b", "c"]), true),
            keys(&["b", "a", "c"]),
            "duplicates collapse to their first insertion; the rest keep \
             insertion order"
        );
        assert_eq!(
            normalize_selection(keys(&["a", "b"]), false),
            keys(&["a"]),
            "single mode keeps only the first listed key"
        );
    }

    #[test]
    fn toggle_removes_in_place_and_appends() {
        let mut selection = keys(&["a", "b", "c"]);
        toggle_key(&mut selection, &SharedString::from("b"));
        assert_eq!(selection, keys(&["a", "c"]));
        toggle_key(&mut selection, &SharedString::from("d"));
        assert_eq!(selection, keys(&["a", "c", "d"]));
    }

    #[test]
    fn only_selection_modes_report_changes() {
        assert!(!reports_changes(SelectionMode::None));
        assert!(reports_changes(SelectionMode::Single));
        assert!(reports_changes(SelectionMode::Multiple));
    }

    #[test]
    fn single_replaces() {
        let next = next_selection(
            &keys(&["a"]),
            &SharedString::from("b"),
            SelectionMode::Single,
            false,
        );
        assert_eq!(next, keys(&["b"]));
    }

    #[test]
    fn single_clears_on_reselect() {
        let next = next_selection(
            &keys(&["a"]),
            &SharedString::from("a"),
            SelectionMode::Single,
            false,
        );
        assert!(next.is_empty());
    }

    #[test]
    fn single_keeps_when_empty_disallowed() {
        let next = next_selection(
            &keys(&["a"]),
            &SharedString::from("a"),
            SelectionMode::Single,
            true,
        );
        assert_eq!(next, keys(&["a"]));
    }

    #[test]
    fn multiple_toggles() {
        let added = next_selection(
            &keys(&["a"]),
            &SharedString::from("b"),
            SelectionMode::Multiple,
            false,
        );
        assert_eq!(added, keys(&["a", "b"]));
        let removed = next_selection(
            &keys(&["a", "b"]),
            &SharedString::from("a"),
            SelectionMode::Multiple,
            false,
        );
        assert_eq!(removed, keys(&["b"]));
    }

    #[test]
    fn multiple_keeps_last_when_empty_disallowed() {
        let next = next_selection(
            &keys(&["a"]),
            &SharedString::from("a"),
            SelectionMode::Multiple,
            true,
        );
        assert_eq!(next, keys(&["a"]));
        let next = next_selection(
            &keys(&["a", "b"]),
            &SharedString::from("a"),
            SelectionMode::Multiple,
            true,
        );
        assert_eq!(next, keys(&["b"]));
    }

    #[test]
    fn none_is_inert() {
        let next = next_selection(
            &keys(&["a"]),
            &SharedString::from("b"),
            SelectionMode::None,
            false,
        );
        assert_eq!(next, keys(&["a"]));
    }

    #[test]
    fn replace_behavior_collapses_a_multiple_selection() {
        let next = next_selection_with_behavior(
            &keys(&["a", "b"]),
            &SharedString::from("c"),
            SelectionMode::Multiple,
            SelectionBehavior::Replace,
            false,
        );
        assert_eq!(next, keys(&["c"]));
    }

    #[test]
    fn replace_behavior_keeps_the_activated_key_selected() {
        let next = next_selection_with_behavior(
            &keys(&["a", "b"]),
            &SharedString::from("b"),
            SelectionMode::Multiple,
            SelectionBehavior::Replace,
            false,
        );
        assert_eq!(next, keys(&["b"]));
    }
}

/// Property tests over the `selectionMode` contract documented above.
#[cfg(test)]
mod properties {
    use super::*;
    use proptest::prelude::*;

    fn config() -> ProptestConfig {
        ProptestConfig::with_cases(256)
    }

    fn key(n: u8) -> SharedString {
        SharedString::from(format!("k{n}"))
    }

    /// Possibly-repeating keys from a small alphabet, so duplicates are common.
    fn raw_keys() -> impl Strategy<Value = Vec<SharedString>> {
        proptest::collection::vec(0u8..5, 0..9).prop_map(|v| v.into_iter().map(key).collect())
    }

    /// A selection with no duplicates, as the owner state always holds.
    fn unique_keys() -> impl Strategy<Value = Vec<SharedString>> {
        raw_keys().prop_map(|keys| normalize_selection(keys, true))
    }

    fn any_key() -> impl Strategy<Value = SharedString> {
        (0u8..6).prop_map(key)
    }

    fn mode() -> impl Strategy<Value = SelectionMode> {
        proptest::sample::select(vec![
            SelectionMode::None,
            SelectionMode::Single,
            SelectionMode::Multiple,
        ])
    }

    fn behavior() -> impl Strategy<Value = SelectionBehavior> {
        proptest::sample::select(vec![SelectionBehavior::Toggle, SelectionBehavior::Replace])
    }

    fn has_duplicates(keys: &[SharedString]) -> bool {
        keys.iter().enumerate().any(|(i, k)| keys[..i].contains(k))
    }

    proptest! {
        #![proptest_config(config())]

        /// Normalizing is idempotent, drops duplicates, invents nothing, and
        /// keeps each key's first-insertion order.
        #[test]
        fn normalize_is_idempotent_and_set_like(raw in raw_keys(), multiple in any::<bool>()) {
            let once = normalize_selection(raw.clone(), multiple);
            prop_assert_eq!(&normalize_selection(once.clone(), multiple), &once);
            prop_assert!(!has_duplicates(&once));
            prop_assert!(once.iter().all(|k| raw.contains(k)));
            let first_positions: Vec<usize> = once
                .iter()
                .map(|k| raw.iter().position(|r| r == k).unwrap())
                .collect();
            prop_assert!(first_positions.windows(2).all(|w| w[0] < w[1]));
        }

        /// Multiple keeps every distinct key; single keeps only the first.
        #[test]
        fn normalize_respects_the_mode(raw in raw_keys()) {
            let multiple = normalize_selection(raw.clone(), true);
            for k in &raw {
                prop_assert!(multiple.contains(k));
            }
            let single = normalize_selection(raw.clone(), false);
            prop_assert!(single.len() <= 1);
            prop_assert_eq!(single.first(), raw.first());
        }

        /// Toggling flips membership, moves the size by one, and leaves every
        /// other key in its relative order.
        #[test]
        fn toggle_flips_one_key_and_keeps_the_rest_in_order(
            sel in unique_keys(),
            k in any_key(),
        ) {
            let mut after = sel.clone();
            toggle_key(&mut after, &k);
            prop_assert_eq!(after.contains(&k), !sel.contains(&k));
            prop_assert_eq!(after.len().abs_diff(sel.len()), 1);
            let others = |s: &[SharedString]| -> Vec<SharedString> {
                s.iter().filter(|x| **x != k).cloned().collect()
            };
            prop_assert_eq!(others(&after), others(&sel));
        }

        /// Toggling the same key twice restores the selection as a set. It
        /// restores the exact order unless the key was selected and not last:
        /// removal is in place but re-adding appends (a JS `Set` does the same).
        #[test]
        fn toggling_twice_restores_the_selection(sel in unique_keys(), k in any_key()) {
            let mut twice = sel.clone();
            toggle_key(&mut twice, &k);
            toggle_key(&mut twice, &k);
            let sorted = |s: &[SharedString]| {
                let mut v = s.to_vec();
                v.sort();
                v
            };
            prop_assert_eq!(sorted(&twice), sorted(&sel));
            if sel.last() == Some(&k) || !sel.contains(&k) {
                prop_assert_eq!(&twice, &sel);
            }
        }

        /// `None` is inert and the only mode that reports nothing.
        #[test]
        fn none_mode_is_inert(
            sel in raw_keys(),
            k in any_key(),
            disallow in any::<bool>(),
        ) {
            prop_assert_eq!(next_selection(&sel, &k, SelectionMode::None, disallow), sel);
            prop_assert!(!reports_changes(SelectionMode::None));
            prop_assert!(reports_changes(SelectionMode::Single));
            prop_assert!(reports_changes(SelectionMode::Multiple));
        }

        /// Single holds at most one key, which is the activated one, and only
        /// clears when the activated key was selected and empty is allowed.
        #[test]
        fn single_mode_holds_at_most_one_key(
            sel in unique_keys(),
            k in any_key(),
            disallow in any::<bool>(),
        ) {
            let next = next_selection(&sel, &k, SelectionMode::Single, disallow);
            prop_assert!(next.len() <= 1);
            if let Some(only) = next.first() {
                prop_assert_eq!(only, &k);
            }
            if sel.contains(&k) && !disallow {
                prop_assert!(next.is_empty());
            } else {
                prop_assert_eq!(&next, &vec![k]);
            }
        }

        /// Multiple toggles the activated key, preserves the others in order,
        /// adds no duplicates, and never empties the selection when disallowed.
        #[test]
        fn multiple_mode_toggles_membership(
            sel in unique_keys(),
            k in any_key(),
            disallow in any::<bool>(),
        ) {
            let next = next_selection(&sel, &k, SelectionMode::Multiple, disallow);
            prop_assert!(!has_duplicates(&next));
            let blocked = sel.contains(&k) && disallow && sel.len() == 1;
            if blocked {
                prop_assert_eq!(&next, &sel);
            } else {
                prop_assert_eq!(next.contains(&k), !sel.contains(&k));
                let others = |s: &[SharedString]| -> Vec<SharedString> {
                    s.iter().filter(|x| **x != k).cloned().collect()
                };
                prop_assert_eq!(others(&next), others(&sel));
            }
            if disallow && !sel.is_empty() {
                prop_assert!(!next.is_empty());
            }
        }

        /// Activating the same key twice in a multi-select (toggle, empty
        /// allowed) restores the selection as a set.
        #[test]
        fn multiple_activation_twice_restores_the_set(sel in unique_keys(), k in any_key()) {
            let once = next_selection(&sel, &k, SelectionMode::Multiple, false);
            let twice = next_selection(&once, &k, SelectionMode::Multiple, false);
            let sorted = |s: &[SharedString]| {
                let mut v = s.to_vec();
                v.sort();
                v
            };
            prop_assert_eq!(sorted(&twice), sorted(&sel));
        }

        /// Selection behavior only matters for a multi-select: Replace
        /// collapses it to the activated key, Toggle is the plain toggle, and
        /// single/none ignore the behavior entirely.
        #[test]
        fn behavior_only_changes_a_multiple_selection(
            sel in unique_keys(),
            k in any_key(),
            m in mode(),
            b in behavior(),
            disallow in any::<bool>(),
        ) {
            let with = next_selection_with_behavior(&sel, &k, m, b, disallow);
            match (m, b) {
                (SelectionMode::Multiple, SelectionBehavior::Replace) => {
                    prop_assert_eq!(with, vec![k]);
                }
                _ => prop_assert_eq!(with, next_selection(&sel, &k, m, disallow)),
            }
        }
    }
}
