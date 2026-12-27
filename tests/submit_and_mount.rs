use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use nsh_base::input;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_form::{
    BindField, FieldListeners, FieldValidators, FormOptions, FormValidationResult, FormValidators,
    field, rules, use_form, use_form_with,
};
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let mut config = EngineConfig::new(root);
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:ready").unwrap();
    app
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Account {
    name: String,
}

#[component]
pub fn SlowCheckApp() -> impl IntoElement {
    let form = use_form(Account::default());
    let name = field!(form, name).on_change_async(|value: String| async move {
        timer(Duration::from_secs(1)).await;
        (value == "taken").then(|| "Already taken".to_owned())
    });
    let saved = signal(0);
    view()
        .child(name.bind(input().test_id("name")))
        .child(text("submit").on_press(move || {
            form.submit(move |_: Account| async move {
                saved.update(|n| *n += 1);
                Ok(())
            })
        }))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text(move || format!("submitting {}", form.is_submitting())))
        .child(text("ready"))
}

#[test]
fn an_edit_during_the_submit_checks_does_not_save_the_unchecked_value() {
    let mut app = start(Root::of::<SlowCheckApp>());
    app.type_text("id:name", "taken").unwrap();
    app.press("text:submit").unwrap();
    app.type_text("id:name", "x").unwrap();
    app.run_for(Duration::from_secs(3)).unwrap();
    app.wait_for("text:submitting false").unwrap();
    assert!(app.shows("saved 0"));
}

#[component]
pub fn SlowSaveApp() -> impl IntoElement {
    let form = use_form(Account::default());
    let name = field!(form, name);
    view()
        .child(name.bind(input().test_id("name")))
        .child(text("submit").on_press(move || {
            form.submit(|_: Account| async {
                timer(Duration::from_secs(1)).await;
                Ok(())
            })
        }))
        .child(text(move || format!("dirty {}", form.is_dirty())))
        .child(text(move || {
            format!("done {}", form.is_submit_successful())
        }))
        .child(text("ready"))
}

#[test]
fn an_edit_during_the_save_stays_dirty() {
    let mut app = start(Root::of::<SlowSaveApp>());
    app.type_text("id:name", "a").unwrap();
    app.press("text:submit").unwrap();
    app.type_text("id:name", "b").unwrap();
    app.run_for(Duration::from_secs(2)).unwrap();
    app.wait_for("text:done true").unwrap();
    assert!(app.shows("dirty true"));
}

#[component]
pub fn ResetInSaveApp() -> impl IntoElement {
    let form = use_form(Account::default());
    let name = field!(form, name);
    view()
        .child(name.bind(input().test_id("name")))
        .child(text("submit").on_press(move || {
            form.submit(move |_: Account| async move {
                form.reset();
                Ok(())
            })
        }))
        .child(text(move || format!("dirty {}", form.is_dirty())))
        .child(text(move || {
            format!("done {}", form.is_submit_successful())
        }))
        .child(text("ready"))
}

#[test]
fn a_reset_by_the_save_leaves_the_form_clean() {
    let mut app = start(Root::of::<ResetInSaveApp>());
    app.type_text("id:name", "a").unwrap();
    app.press("text:submit").unwrap();
    app.wait_for("text:done true").unwrap();
    assert!(app.shows("dirty false"));
    assert_eq!(app.screen().input_text("id:name").unwrap(), Some(""));
}

#[component]
pub fn DebouncedSubmitApp() -> impl IntoElement {
    let form = use_form(Account::default());
    field!(form, name).async_rule(Duration::from_secs(600), |_: String| async { None });
    let saved = signal(0);
    view()
        .child(text("submit").on_press(move || {
            form.submit(move |_: Account| async move {
                saved.update(|n| *n += 1);
                Ok(())
            })
        }))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text("ready"))
}

#[test]
fn a_submit_does_not_wait_for_the_debounce() {
    let mut app = start(Root::of::<DebouncedSubmitApp>());
    app.press("text:submit").unwrap();
    app.wait_for("text:saved 1").unwrap();
}

static MOUNTS: AtomicUsize = AtomicUsize::new(0);

#[component]
pub fn MountRuleApp() -> impl IntoElement {
    let form = use_form(Account::default());
    let name = field!(form, name)
        .validators(FieldValidators::new().on_mount(rules::required("Needed at once")));
    view()
        .child(text(move || format!("errors {}", name.errors().join("|"))))
        .child(text("ready"))
}

#[test]
fn a_mount_rule_given_through_validators_runs() {
    let mut app = start(Root::of::<MountRuleApp>());
    app.wait_for("text:errors Needed at once").unwrap();
}

#[component]
pub fn FormMountApp() -> impl IntoElement {
    let form = use_form_with(
        FormOptions::new(Account::default()).validators(
            FormValidators::new()
                .on_mount(|_: &Account| FormValidationResult::field("name", "From the form")),
        ),
    );
    let name = field!(form, name);
    view()
        .child(text(move || format!("errors {}", name.errors().join("|"))))
        .child(text("ready"))
}

#[test]
fn a_form_mount_error_shows_on_its_field() {
    let mut app = start(Root::of::<FormMountApp>());
    app.wait_for("text:errors From the form").unwrap();
}

#[component]
pub fn MountListenerApp() -> impl IntoElement {
    let form = use_form(Account::default());
    field!(form, name)
        .listeners(FieldListeners::new().on_mount(|_: &String| {
            MOUNTS.fetch_add(1, Ordering::SeqCst);
        }))
        .on_mount(rules::required("Needed"));
    view().child(text("ready"))
}

#[test]
fn a_mount_listener_runs_once() {
    let _app = start(Root::of::<MountListenerApp>());
    assert_eq!(MOUNTS.load(Ordering::SeqCst), 1);
}
