//! Keep this in a package with only herogpui, including dev-dependencies.
//! Facade doctests also have gpui in their extern prelude and miss broken paths.

use herogpui::{actions, Action};

actions!(
    form,
    [
        /// Submit the current form.
        Submit,
        Cancel,
        #[cfg(any())]
        NotCompiled,
        #[cfg_attr(all(), cfg(any()))]
        AlsoNotCompiled,
    ]
);
herogpui::actions!([ResetForm]);

#[test]
fn facade_actions_register_without_a_direct_gpui_dependency() {
    assert_eq!(Submit.name(), "form::Submit");
    assert_eq!(ResetForm.name(), "ResetForm");
    assert_eq!(Submit::documentation(), Some("Submit the current form."));
    assert_eq!(Cancel::documentation(), None);
    let data = herogpui::generate_list_of_all_registered_actions()
        .find(|entry| entry.name == Submit.name())
        .expect("registered unit action");
    assert_eq!(data.type_id, std::any::TypeId::of::<Submit>());
    let action = (data.build)(Default::default()).unwrap();
    assert!(action.partial_eq(&Submit));
    assert!(action.boxed_clone().partial_eq(&Submit));
    assert!(!action.partial_eq(&Cancel));
}
