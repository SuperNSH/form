use std::time::{Duration, SystemTime};

use nsh_base::input;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_form::{
    BindField, FormOptions, FormValidationResult, FormValidators, SubmitError, array_field, field,
    rules, use_form, use_form_with,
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
struct Item {
    name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Shelf {
    items: Vec<Item>,
}

fn item(name: &str) -> Item {
    Item {
        name: name.to_owned(),
    }
}

#[component]
pub fn RemovedRowApp() -> impl IntoElement {
    let form = use_form(Shelf {
        items: vec![item("a"), item("b")],
    });
    let items = array_field!(form, items);
    let first = items.field_of(0, "name", |i: &Item| &i.name, |i: &mut Item| &mut i.name);
    first.rule(rules::required("first needs a name"));
    items
        .field_of(1, "name", |i: &Item| &i.name, |i: &mut Item| &mut i.name)
        .rule(rules::required("second needs a name"));
    let saved = signal(String::new());
    let checked = signal(String::new());
    view()
        .child(text("remove last").on_press(move || items.remove_value(1)))
        .child(text("clear").on_press(move || items.clear_values()))
        .child(text("submit").on_press(move || {
            form.submit(move |values: Shelf| async move {
                saved.set(format!("{}", values.items.len()));
                Ok(())
            })
        }))
        .child(text("validate").on_press(move || checked.set(format!("{}", form.validate()))))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text(move || format!("checked {}", checked.get())))
        .child(text("ready"))
}

#[test]
fn submit_works_after_a_row_with_a_field_is_removed() {
    let mut app = start(Root::of::<RemovedRowApp>());
    app.press("text:remove last").unwrap();
    app.press("text:submit").unwrap();
    app.wait_for("text:saved 1").unwrap();
}

#[test]
fn validate_works_after_every_row_is_cleared() {
    let mut app = start(Root::of::<RemovedRowApp>());
    app.press("text:clear").unwrap();
    app.press("text:validate").unwrap();
    app.wait_for("text:checked true").unwrap();
}

#[component]
pub fn AddedRowApp() -> impl IntoElement {
    let form = use_form(Shelf {
        items: vec![item("a")],
    });
    let items = array_field!(form, items);
    let saved = signal(String::new());
    view()
        .child(text("add").on_press(move || {
            items.push_value(item(""));
            items
                .field_of(1, "name", |i: &Item| &i.name, |i: &mut Item| &mut i.name)
                .rule(rules::required("second needs a name"));
        }))
        .child(text("reset").on_press(move || form.reset()))
        .child(text("load one").on_press(move || {
            form.load(Shelf {
                items: vec![item("only")],
            })
        }))
        .child(text("set none").on_press(move || form.set_values(Shelf::default())))
        .child(text("submit").on_press(move || {
            form.submit(move |values: Shelf| async move {
                saved.set(format!("{}", values.items.len()));
                Ok(())
            })
        }))
        .child(text(move || format!("rows {}", items.len())))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text("ready"))
}

#[test]
fn reset_load_and_set_values_drop_the_fields_of_missing_rows() {
    for (press, rows) in [("reset", 1), ("load one", 1), ("set none", 0)] {
        let mut app = start(Root::of::<AddedRowApp>());
        app.press("text:add").unwrap();
        app.wait_for("text:rows 2").unwrap();
        app.press(&format!("text:{press}")).unwrap();
        app.wait_for(&format!("text:rows {rows}")).unwrap();
        app.press("text:submit").unwrap();
        app.wait_for(&format!("text:saved {rows}")).unwrap();
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Account {
    email: String,
    secret: String,
    tags: Vec<String>,
}

fn guarded(path: &'static str) -> FormValidators<Account> {
    FormValidators::new().on_submit(move |_: &Account| FormValidationResult::field(path, "bad"))
}

fn guarded_app(validators: FormValidators<Account>) -> impl IntoElement {
    let saved = signal(0);
    let rejected = signal(0);
    let form = use_form_with(
        FormOptions::new(Account {
            tags: vec!["x".to_owned()],
            ..Account::default()
        })
        .validators(validators)
        .on_submit_invalid(move |_| rejected.update(|n| *n += 1)),
    );
    view()
        .child(text("submit").on_press(move || {
            form.submit(move |_: Account| async move {
                saved.update(|n| *n += 1);
                Ok(())
            })
        }))
        .child(text("server").on_press(move || {
            form.submit(|_: Account| async { Err(SubmitError::field("secret", "refused")) })
        }))
        .child(text("late field").on_press(move || {
            let secret = field!(form, secret);
            let shown = secret.errors().join("|");
            saved.update(|n| *n += 100);
            form.set_error_map(
                nsh_form::ErrorMap::new()
                    .with(nsh_form::ValidationCause::Mount, format!("late {shown}")),
            );
        }))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text(move || format!("rejected {}", rejected.get())))
        .child(text(move || format!("valid {}", form.is_valid())))
        .child(text(move || {
            format!("form error {}", form.error().unwrap_or_default())
        }))
        .child(text("ready"))
}

#[component]
pub fn UnbuiltFieldApp() -> impl IntoElement {
    guarded_app(guarded("secret"))
}

#[component]
pub fn BracketPathApp() -> impl IntoElement {
    guarded_app(guarded("tags[0]"))
}

#[component]
pub fn UnbuiltAsyncApp() -> impl IntoElement {
    guarded_app(
        FormValidators::new()
            .on_submit_async(|_: Account| async { FormValidationResult::field("secret", "bad") }),
    )
}

#[component]
pub fn UnbuiltServerApp() -> impl IntoElement {
    guarded_app(FormValidators::new())
}

#[test]
fn an_error_for_a_field_nobody_built_blocks_the_submit() {
    for root in [
        Root::of::<UnbuiltFieldApp>(),
        Root::of::<BracketPathApp>(),
        Root::of::<UnbuiltAsyncApp>(),
    ] {
        let mut app = start(root);
        app.press("text:submit").unwrap();
        app.wait_for("text:rejected 1").unwrap();
        assert!(app.shows("saved 0"));
        assert!(app.shows("valid false"));
    }
}

#[test]
fn a_field_built_later_shows_the_error_already_reported_for_it() {
    let mut app = start(Root::of::<UnbuiltFieldApp>());
    app.press("text:submit").unwrap();
    app.wait_for("text:rejected 1").unwrap();
    app.press("text:late field").unwrap();
    app.wait_for("text:form error late bad").unwrap();
}

#[test]
fn a_server_error_for_a_field_nobody_built_is_kept() {
    let mut app = start(Root::of::<UnbuiltServerApp>());
    app.press("text:server").unwrap();
    app.wait_for("text:valid false").unwrap();
    app.press("text:submit").unwrap();
    app.wait_for("text:saved 1").unwrap();
    assert!(app.shows("valid true"));
}

#[component]
pub fn SecondHandleApp() -> impl IntoElement {
    let form = use_form(Account::default());
    let email = field!(form, email).rule(rules::required("Enter your email"));
    let shown = field!(form, email);
    let saved = signal(0);
    view()
        .child(shown.bind(input().test_id("email")))
        .child(text(move || format!("error {}", email.errors().join("|"))))
        .child(text("submit").on_press(move || {
            form.submit(move |_: Account| async move {
                saved.update(|n| *n += 1);
                Ok(())
            })
        }))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text(move || format!("submits {}", form.submit_count())))
        .child(text("ready"))
}

#[test]
fn a_second_handle_without_rules_keeps_validation_on() {
    let mut app = start(Root::of::<SecondHandleApp>());
    app.press("text:submit").unwrap();
    app.wait_for("text:submits 1").unwrap();
    app.wait_for("text:error Enter your email").unwrap();
    assert!(app.shows("saved 0"));
}

#[component]
pub fn RerenderedRowFieldApp() -> impl IntoElement {
    let form = use_form(Account {
        tags: vec![String::new()],
        ..Account::default()
    });
    let tags = array_field!(form, tags);
    tags.item_field(0).rule(rules::required("Enter a tag"));
    let redraw = signal(0);
    let saved = signal(0);
    view()
        .child(text(move || {
            format!("draw {} [{}]", redraw.get(), tags.item_field(0).value())
        }))
        .child(text("redraw").on_press(move || redraw.update(|n| *n += 1)))
        .child(text("submit").on_press(move || {
            form.submit(move |_: Account| async move {
                saved.update(|n| *n += 1);
                Ok(())
            })
        }))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text(move || format!("submits {}", form.submit_count())))
        .child(text(move || format!("valid {}", form.is_valid())))
        .child(text("ready"))
}

#[test]
fn building_a_row_field_again_keeps_its_rules() {
    let mut app = start(Root::of::<RerenderedRowFieldApp>());
    app.press("text:redraw").unwrap();
    app.wait_for("text:draw 1 []").unwrap();
    app.press("text:submit").unwrap();
    app.wait_for("text:submits 1").unwrap();
    app.wait_for("text:valid false").unwrap();
    assert!(app.shows("saved 0"));
}

#[component]
pub fn TwoArrayHandlesApp() -> impl IntoElement {
    let form = use_form(Account {
        tags: vec!["a".to_owned(), "b".to_owned()],
        ..Account::default()
    });
    let writer = array_field!(form, tags);
    let reader = array_field!(form, tags);
    let second = reader.item_field(1);
    view()
        .child(text(move || format!("keys {:?}", reader.keys())))
        .child(text(move || format!("path {}", second.path())))
        .child(text(move || format!("value {}", second.value())))
        .child(text("remove first").on_press(move || writer.remove_value(0)))
        .child(text("rename first").on_press(move || writer.replace_value(0, "c".to_owned())))
        .child(text("ready"))
}

#[test]
fn two_handles_on_one_array_share_their_rows() {
    let mut app = start(Root::of::<TwoArrayHandlesApp>());
    app.wait_for("text:value b").unwrap();
    app.press("text:remove first").unwrap();
    app.wait_for("text:path tags.0").unwrap();
    assert!(app.shows("keys [1]"));
    assert!(app.shows("value b"));
    app.press("text:rename first").unwrap();
    app.wait_for("text:value c").unwrap();
}
