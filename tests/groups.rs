use std::future::Future;
use std::pin::Pin;
use std::time::{Duration, SystemTime};

use nsh_base::input;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_form::{
    AsyncSchema, BindField, FieldListeners, FormOptions, FormValidationResult, FormValidators,
    Schema, SchemaIssue, ValidationLogic, array_field, field, field_group, form_group, rules,
    use_form, use_form_with,
};
use nsh_testing::Headless;

fn start(root: Root) -> Headless {
    let mut config = EngineConfig::new(root);
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000));
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:ready").unwrap();
    app
}

fn settle(app: &mut Headless) {
    app.run_for(Duration::from_secs(1)).unwrap();
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Account {
    name: String,
    city: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Steps {
    account: Account,
    other: String,
}

#[component]
pub fn StepApp() -> impl IntoElement {
    let form = use_form(Steps::default());
    let saved = signal(String::from("nothing"));
    let invalid = signal(0u32);
    let group = form_group!(form, account)
        .validators(
            FormValidators::new()
                .on_submit(|account: &Account| {
                    if account.city == "x" {
                        FormValidationResult::field("city", "bad city")
                    } else {
                        FormValidationResult::ok()
                    }
                })
                .on_submit_async(|account: Account| async move {
                    timer(Duration::from_millis(100)).await;
                    if account.name == "taken" {
                        FormValidationResult::field("name", "name taken")
                    } else {
                        FormValidationResult::ok()
                    }
                }),
        )
        .on_group_submit_invalid(move |_| invalid.update(|count| *count += 1));
    let name = group
        .field(
            &["name"],
            |account: &Account| &account.name,
            |account: &mut Account| &mut account.name,
        )
        .on_submit(rules::required("Needed"));
    let city = group.field(
        &["city"],
        |account: &Account| &account.city,
        |account: &mut Account| &mut account.city,
    );
    let other = field!(form, other).on_submit(rules::required("Other needed"));
    let shared = field_group!(form, account).field(
        &["city"],
        |account: &Account| &account.city,
        |account: &mut Account| &mut account.city,
    );
    view()
        .child(name.bind(input().test_id("name")))
        .child(city.bind(input().test_id("city")))
        .child(other.bind(input().test_id("other")))
        .child(text(move || format!("name[{}]", name.errors().join("|"))))
        .child(text(move || {
            format!("shown[{}]", name.error().unwrap_or_default())
        }))
        .child(text(move || format!("city[{}]", city.errors().join("|"))))
        .child(text(move || format!("other[{}]", other.errors().join("|"))))
        .child(text(move || format!("shared[{}]", shared.value())))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text(move || format!("invalid {}", invalid.get())))
        .child(text(move || {
            format!("attempts {}", group.submission_attempts())
        }))
        .child(text(move || format!("valid {}", group.is_valid())))
        .child(text("next").on_press(move || {
            group.submit(move |account: Account| async move {
                saved.set(account.name);
                Ok(())
            });
        }))
        .child(text("reset").on_press(move || form.reset()))
        .child(text("ready"))
}

#[test]
fn a_step_submit_checks_and_saves_only_its_group() {
    let mut app = start(Root::of::<StepApp>());
    app.press("text:next").unwrap();
    settle(&mut app);
    assert!(app.shows("name[Needed]"));
    assert!(app.shows("shown[Needed]"));
    assert!(app.shows("other[]"));
    assert!(app.shows("saved nothing"));
    assert!(app.shows("invalid 1"));
    assert!(app.shows("valid false"));
    app.type_text("id:name", "taken").unwrap();
    app.press("text:next").unwrap();
    settle(&mut app);
    assert!(app.shows("name[name taken]"));
    assert!(app.shows("saved nothing"));
    assert!(app.shows("invalid 2"));
    app.type_text("id:name", "!").unwrap();
    assert!(app.shows("name[]"));
    app.press("text:next").unwrap();
    settle(&mut app);
    assert!(app.shows("saved taken!"));
    assert!(app.shows("valid true"));
    assert!(app.shows("attempts 3"));
}

#[test]
fn group_errors_stay_through_outside_edits_and_clear_on_reset() {
    let mut app = start(Root::of::<StepApp>());
    app.type_text("id:name", "Ada").unwrap();
    app.type_text("id:city", "x").unwrap();
    assert!(app.shows("shared[x]"));
    app.press("text:next").unwrap();
    settle(&mut app);
    assert!(app.shows("city[bad city]"));
    assert!(app.shows("saved nothing"));
    app.type_text("id:other", "z").unwrap();
    assert!(app.shows("city[bad city]"));
    app.press("text:reset").unwrap();
    assert!(app.shows("city[]"));
    assert!(app.shows("attempts 0"));
    assert!(app.shows("valid true"));
}

#[component]
pub fn RejectedStepApp() -> impl IntoElement {
    let rules = FormValidators::new().on_submit(|steps: &Steps| {
        if steps.account.name == "bad" {
            FormValidationResult::field("account.name", "rejected")
        } else {
            FormValidationResult::ok()
        }
    });
    let form = use_form_with(FormOptions::new(Steps::default()).validators(rules));
    let saved = signal(String::from("nothing"));
    let group = form_group!(form, account);
    let name = group.field(
        &["name"],
        |account: &Account| &account.name,
        |account: &mut Account| &mut account.name,
    );
    view()
        .child(name.bind(input().test_id("name")))
        .child(text(move || format!("name[{}]", name.errors().join("|"))))
        .child(text(move || format!("saved {}", saved.get())))
        .child(text("send").on_press(move || form.submit(|_: Steps| async { Ok(()) })))
        .child(text("next").on_press(move || {
            group.submit(move |account: Account| async move {
                saved.set(account.name);
                Ok(())
            });
        }))
        .child(text("ready"))
}

#[test]
fn a_step_submit_drops_what_a_whole_submit_said_about_its_fields() {
    let mut app = start(Root::of::<RejectedStepApp>());
    app.type_text("id:name", "bad").unwrap();
    app.press("text:send").unwrap();
    settle(&mut app);
    assert!(app.shows("name[rejected]"));
    app.clear("id:name").unwrap();
    app.type_text("id:name", "good").unwrap();
    app.press("text:next").unwrap();
    settle(&mut app);
    assert!(app.shows("saved good"));
    assert!(app.shows("name[]"));
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Team {
    members: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Teams {
    teams: Vec<Team>,
}

#[component]
pub fn NestedApp() -> impl IntoElement {
    let form = use_form(Teams {
        teams: vec![Team {
            members: vec![String::from("a")],
        }],
    });
    let teams = array_field!(form, teams);
    let members = teams.array_of(
        0,
        "members",
        |team: &Team| &team.members,
        |team: &mut Team| &mut team.members,
    );
    let grouped = teams.item_group(0).array_field(
        &["members"],
        |team: &Team| &team.members,
        |team: &mut Team| &mut team.members,
    );
    view()
        .child(text(move || {
            let rows: Vec<Vec<String>> = form
                .values()
                .teams
                .into_iter()
                .map(|team| team.members)
                .collect();
            format!("teams {rows:?}")
        }))
        .child(text(move || format!("count {}", grouped.len())))
        .child(text("add member").on_press(move || members.push_value(String::from("m"))))
        .child(text("group add").on_press(move || grouped.push_value(String::from("g"))))
        .child(text("add team").on_press(move || teams.insert_value(0, Team::default())))
        .child(text("ready"))
}

#[test]
fn nested_array_handles_follow_their_row() {
    let mut app = start(Root::of::<NestedApp>());
    app.press("text:add member").unwrap();
    app.press("text:add team").unwrap();
    app.press("text:add member").unwrap();
    app.press("text:group add").unwrap();
    assert!(app.shows(r#"teams [[], ["a", "m", "m", "g"]]"#));
    assert!(app.shows("count 4"));
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Profile {
    nick: String,
}

struct ProfileSchema;

impl Schema<Profile> for ProfileSchema {
    fn check(&self, value: &Profile) -> Vec<SchemaIssue> {
        if value.nick.len() < 3 {
            vec![SchemaIssue::field("nick", "too short")]
        } else {
            Vec::new()
        }
    }
}

struct Short;

impl Schema<String> for Short {
    fn check(&self, value: &String) -> Vec<SchemaIssue> {
        if value.len() < 3 {
            vec![SchemaIssue::form("short")]
        } else {
            Vec::new()
        }
    }
}

struct Taken;

impl AsyncSchema<String> for Taken {
    fn check(&self, value: String) -> Pin<Box<dyn Future<Output = Vec<SchemaIssue>>>> {
        Box::pin(async move {
            timer(Duration::from_millis(100)).await;
            if value == "taken" {
                vec![SchemaIssue::form("taken")]
            } else {
                Vec::new()
            }
        })
    }
}

#[component]
pub fn SchemaKindsApp() -> impl IntoElement {
    let validators = FormValidators::new().on_mount_schema(ProfileSchema);
    let form = use_form_with(FormOptions::new(Profile::default()).validators(validators));
    let blurs = signal(0u32);
    let nick = field!(form, nick)
        .on_change_async_schema(Taken)
        .on_change_async_debounce(Duration::ZERO)
        .listeners(
            FieldListeners::new()
                .on_blur(move |_: &String| blurs.update(|count| *count += 1))
                .on_blur_debounce(Duration::from_millis(500)),
        );
    form.mount();
    view()
        .child(nick.bind(input().test_id("nick")))
        .child(text(move || format!("nick[{}]", nick.errors().join("|"))))
        .child(text(move || format!("blurs {}", blurs.get())))
        .child(text("blur").on_press(move || nick.blur()))
        .child(text("reset").on_press(move || form.reset()))
        .child(text("ready"))
}

#[test]
fn mount_and_async_schemas_validate_and_a_blur_listener_debounces() {
    let mut app = start(Root::of::<SchemaKindsApp>());
    assert!(app.shows("nick[too short]"));
    app.type_text("id:nick", "taken").unwrap();
    settle(&mut app);
    assert!(app.shows("nick[taken]"));
    app.press("text:blur").unwrap();
    app.press("text:blur").unwrap();
    assert!(app.shows("blurs 0"));
    settle(&mut app);
    assert!(app.shows("blurs 1"));
    app.press("text:blur").unwrap();
    app.press("text:reset").unwrap();
    settle(&mut app);
    assert!(app.shows("blurs 1"), "a reset drops the waiting listener");
}

#[component]
pub fn DynamicSchemaApp() -> impl IntoElement {
    let form = use_form_with(
        FormOptions::new(Profile::default()).validation_logic(ValidationLogic::revalidate()),
    );
    let nick = field!(form, nick).on_dynamic_schema(Short);
    view()
        .child(nick.bind(input().test_id("nick")))
        .child(text(move || format!("nick[{}]", nick.errors().join("|"))))
        .child(text("submit").on_press(move || form.submit(|_: Profile| async { Ok(()) })))
        .child(text("ready"))
}

#[test]
fn a_dynamic_schema_waits_for_the_first_submit() {
    let mut app = start(Root::of::<DynamicSchemaApp>());
    app.type_text("id:nick", "a").unwrap();
    assert!(app.shows("nick[]"));
    app.press("text:submit").unwrap();
    settle(&mut app);
    assert!(app.shows("nick[short]"));
    app.type_text("id:nick", "bc").unwrap();
    assert!(app.shows("nick[]"));
}
