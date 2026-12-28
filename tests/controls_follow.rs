use std::time::{Duration, SystemTime};

use nsh_base::rich_editor::view::rich_editor;
use nsh_base::{
    ColorChannel, ColorSpace, Date, DateTime, SelectEntry, SelectItem, SliderValue, TimeOfDay,
    calendar, checkbox, color_field, color_picker, color_slider, combobox, date_picker, editor,
    input, number_input, otp_input, radio, select, shortcut_input, slider, switch, time_field,
    toggle,
};
use nsh_core::JsonValue;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Root};
use nsh_form::{BindField, Field, field, rules, use_form};
use nsh_testing::{DragOptions, Headless, windowed_root};

fn start(root: Root) -> Headless {
    start_on(root, Os::Ios, Idiom::Phone)
}

fn start_on(root: Root, os: Os, idiom: Idiom) -> Headless {
    let mut config = EngineConfig::new(root);
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_258_000));
    config.environment.os = os;
    config.environment.idiom = idiom;
    let mut app = Headless::start(config).unwrap();
    app.wait_for("text:ready").unwrap();
    app
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Values {
    flag: bool,
    pick: Option<SharedString>,
    tags: Option<Vec<SharedString>>,
    code: Option<SharedString>,
    count: Option<f64>,
    volume: Option<SliderValue>,
    day: Date,
    when: DateTime,
    time: Option<TimeOfDay>,
    swatch: Option<Hsla>,
    notes: Option<JsonValue>,
    name: String,
    keys: Option<SharedString>,
    styles: Vec<String>,
}

fn probe<T: Clone + PartialEq + 'static>(
    field: Field<Values, T>,
    control: impl IntoElement,
) -> impl IntoElement {
    let other = element_ref();
    view()
        .child(control)
        .child(input().element_ref(&other))
        .child(text("leave").on_press(move || other.focus()))
        .child(text("focus it").on_press(move || field.focus()))
        .child(text(move || format!("blurred {}", field.is_blurred())))
        .child(text("ready"))
}

fn items() -> Vec<SelectItem> {
    vec![
        SelectItem::new("rust", "Rust"),
        SelectItem::new("swift", "Swift"),
    ]
}

#[component]
pub fn CheckboxBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), flag);
    probe(
        field,
        field.bind_checkbox(checkbox().accessibility_label("Terms").child(text("Terms"))),
    )
}

#[component]
pub fn SwitchBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), flag);
    probe(
        field,
        field.bind_switch(switch().accessibility_label("Notify").child(text("Notify"))),
    )
}

#[component]
pub fn ToggleBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), flag);
    probe(
        field,
        field.bind_toggle(toggle().accessibility_label("Bold").child(text("Bold"))),
    )
}

#[component]
pub fn RadioBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), pick);
    probe(
        field,
        field.bind_radio(
            Some("s".into()),
            radio().accessibility_label("Small").child(text("Small")),
        ),
    )
}

#[component]
pub fn SelectBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), pick);
    probe(
        field,
        field.bind_select(
            select()
                .items(items())
                .trigger(text("Choose"))
                .render_item(|entry: &SelectEntry| text(entry.title.clone())),
        ),
    )
}

#[component]
pub fn ComboboxBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), tags);
    probe(
        field,
        field.bind_combobox(
            combobox()
                .items(items())
                .accessibility_label("Tags")
                .trigger_button(text("Pick"))
                .render_item(|entry: &SelectEntry| text(entry.title.clone())),
        ),
    )
}

#[component]
pub fn SliderBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), volume);
    probe(
        field,
        field.bind_slider(
            slider()
                .accessibility_label("Volume")
                .track_style(|s| s.w(px(200.0)).h(px(20.0)))
                .thumb_style(|s| s.size(px(10.0))),
        ),
    )
}

#[component]
pub fn CalendarBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), day);
    probe(field, field.bind_calendar(calendar()))
}

#[component]
pub fn DatePickerBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), when);
    probe(
        field,
        field.bind_date_picker(date_picker().trigger(text("Pick date"))),
    )
}

#[component]
pub fn TimeBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), time);
    probe(
        field,
        field.bind_time_field(time_field().accessibility_label("Time")),
    )
}

#[component]
pub fn ColorBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), swatch);
    let hue = color_slider()
        .color_space(ColorSpace::Hsb)
        .channel(ColorChannel::Hue)
        .accessibility_label("Hue")
        .w(px(200.0))
        .h(px(20.0))
        .thumb_style(|s| s.size(px(10.0)));
    probe(field, field.bind_color_picker(color_picker().child(hue)))
}

#[test]
fn every_focusable_control_takes_focus_and_reports_blur() {
    let roots = [
        ("checkbox", Root::of::<CheckboxBlur>()),
        ("switch", Root::of::<SwitchBlur>()),
        ("toggle", Root::of::<ToggleBlur>()),
        ("radio", Root::of::<RadioBlur>()),
        ("select", Root::of::<SelectBlur>()),
        ("combobox", Root::of::<ComboboxBlur>()),
        ("slider", Root::of::<SliderBlur>()),
        ("calendar", Root::of::<CalendarBlur>()),
        ("date picker", Root::of::<DatePickerBlur>()),
        ("time field", Root::of::<TimeBlur>()),
        ("color picker", Root::of::<ColorBlur>()),
    ];
    let mut failed = Vec::new();
    for (name, root) in roots {
        let mut app = start(root);
        app.press("text:focus it").unwrap();
        app.press("text:leave").unwrap();
        if app.wait_for("text:blurred true").is_err() {
            failed.push(name);
        }
    }
    assert_eq!(failed, Vec::<&str>::new());
}

#[component]
pub fn NumberBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), count);
    probe(
        field,
        field.bind_number_input(number_input().accessibility_label("Count")),
    )
}

#[component]
pub fn OtpBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), code);
    probe(
        field,
        field.bind_otp_input(
            otp_input()
                .length(6u32)
                .accessibility_label("Code")
                .cell_style(|s| s.w(px(30.0)).h(px(40.0))),
        ),
    )
}

#[component]
pub fn EditorBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), code);
    probe(
        field,
        view()
            .test_id("area")
            .w(px(600.0))
            .h(px(200.0))
            .child(field.bind_editor(editor())),
    )
}

#[component]
pub fn RichBlur() -> impl IntoElement {
    let field = field!(use_form(Values::default()), notes);
    probe(
        field,
        view()
            .test_id("area")
            .w(px(600.0))
            .h(px(200.0))
            .child(field.bind_rich_editor(rich_editor())),
    )
}

#[test]
fn typing_controls_report_blur() {
    let cases = [
        ("number", Root::of::<NumberBlur>(), "label:Count", "4"),
        ("otp", Root::of::<OtpBlur>(), "label:Code", "1"),
        ("editor", Root::of::<EditorBlur>(), "id:area", "a"),
        ("rich editor", Root::of::<RichBlur>(), "id:area", "a"),
    ];
    let mut failed = Vec::new();
    for (name, root, target, typed) in cases {
        let mut app = start(root);
        app.type_text(target, typed).unwrap();
        app.press("text:leave").unwrap();
        if app.wait_for("text:blurred true").is_err() {
            failed.push(name);
        }
    }
    assert_eq!(failed, Vec::<&str>::new());
}

#[component]
pub fn FocusSkipsApp() -> impl IntoElement {
    let form = use_form(Values::default());
    field!(form, flag).rule(|value: &bool, _| (!*value).then(|| "Needed".to_owned()));
    let count = field!(form, count).rule(rules::required("Needed"));
    view()
        .child(count.bind_number_input(number_input().accessibility_label("Count")))
        .child(text("submit").on_press(move || form.submit(|_: Values| async { Ok(()) })))
        .child(text(move || format!("count {:?}", count.value())))
        .child(text("ready"))
}

#[test]
fn a_failed_submit_focuses_the_first_invalid_field_that_has_a_control() {
    let mut app = start(Root::of::<FocusSkipsApp>());
    app.press("text:submit").unwrap();
    app.press_char("7").unwrap();
    app.wait_for("text:count Some(7.0)").unwrap();
}

#[component]
pub fn OtpReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let code = field!(form, code);
    view()
        .child(
            code.bind_otp_input(
                otp_input()
                    .length(6u32)
                    .accessibility_label("Code")
                    .cell_style(|s| s.w(px(30.0)).h(px(40.0))),
            ),
        )
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || {
            format!("code {}", code.value().unwrap_or_default())
        }))
        .child(text("ready"))
}

#[component]
pub fn EditorReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let code = field!(form, code);
    view()
        .child(
            view()
                .test_id("area")
                .w(px(600.0))
                .h(px(200.0))
                .child(code.bind_editor(editor())),
        )
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || {
            format!("code {}", code.value().unwrap_or_default())
        }))
        .child(text("ready"))
}

#[test]
fn a_reset_to_empty_empties_the_typing_controls() {
    let mut failed = Vec::new();
    for (name, root, target) in [
        ("otp", Root::of::<OtpReset>(), "label:Code"),
        ("editor", Root::of::<EditorReset>(), "id:area"),
    ] {
        let mut app = start(root);
        app.type_text(target, "12").unwrap();
        app.wait_for("text:code 12").unwrap();
        app.press("text:reset").unwrap();
        app.wait_for_gone("text:code 12", Duration::from_secs(1))
            .unwrap();
        app.type_text(target, "3").unwrap();
        if app.wait_for("text:code 3").is_err() {
            failed.push(name);
        }
    }
    assert_eq!(failed, Vec::<&str>::new());
}

#[component]
pub fn TimeReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let time = field!(form, time);
    view()
        .child(time.bind_time_field(time_field().accessibility_label("Time")))
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || format!("set {}", time.value().is_some())))
        .child(text("ready"))
}

#[test]
fn a_reset_to_empty_clears_the_time_field() {
    let mut app = start(Root::of::<TimeReset>());
    app.type_text("label:Time", "0930").unwrap();
    app.wait_for("text:set true").unwrap();
    assert!(app.shows("09"));
    app.press("text:reset").unwrap();
    app.wait_for("text:set false").unwrap();
    app.wait_for_gone("text:09", Duration::from_secs(1))
        .unwrap();
}

#[component]
pub fn ComboReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let tags = field!(form, tags);
    view()
        .child(
            tags.bind_combobox(
                combobox()
                    .items(items())
                    .multiple(true)
                    .accessibility_label("Tags")
                    .trigger_button(text("Pick"))
                    .render_item(|entry: &SelectEntry| text(entry.title.clone())),
            ),
        )
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || {
            format!("count {}", tags.value().map_or(0, |tags| tags.len()))
        }))
        .child(text("ready"))
}

#[test]
fn a_reset_to_empty_clears_the_combobox_choice() {
    let mut app = start(Root::of::<ComboReset>());
    app.press("text:Pick").unwrap();
    app.press("role:option[Swift]").unwrap();
    app.wait_for("text:count 1").unwrap();
    app.press_key("escape").unwrap();
    app.press("text:reset").unwrap();
    app.wait_for("text:count 0").unwrap();
    app.press("text:Pick").unwrap();
    app.press("role:option[Rust]").unwrap();
    app.wait_for("text:count 1").unwrap();
}

fn boxes(app: &Headless) -> Vec<String> {
    app.screen()
        .layout_nodes()
        .iter()
        .filter(|node| node.text.is_none())
        .map(|node| format!("{:?}", node.bounds))
        .collect()
}

#[component]
pub fn SliderReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let volume = field!(form, volume);
    view()
        .child(
            volume.bind_slider(
                slider()
                    .accessibility_label("Volume")
                    .track_style(|s| s.w(px(200.0)).h(px(20.0)).justify_center())
                    .indicator_style(|s| s.h(px(4.0)))
                    .thumb_style(|s| s.size(px(10.0))),
            ),
        )
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || format!("set {}", volume.value().is_some())))
        .child(text("ready"))
}

#[test]
fn a_reset_to_empty_moves_the_thumb_back() {
    let mut app = start(Root::of::<SliderReset>());
    let before = boxes(&app);
    app.drag(
        "label:Volume",
        nsh_core::Point::new(px(60.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.wait_for("text:set true").unwrap();
    assert_ne!(boxes(&app), before);
    app.press("text:reset").unwrap();
    app.wait_for("text:set false").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(boxes(&app), before);
}

#[component]
pub fn ColorReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let swatch = field!(form, swatch);
    view()
        .child(
            swatch
                .bind_color_picker(color_picker().child(color_field().accessibility_label("Hex"))),
        )
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || format!("set {}", swatch.value().is_some())))
        .child(text("ready"))
}

#[test]
fn a_reset_to_empty_turns_the_color_picker_black() {
    let mut app = start(Root::of::<ColorReset>());
    app.clear("label:Hex").unwrap();
    app.type_text("label:Hex", "#ff0000").unwrap();
    app.submit("label:Hex").unwrap();
    app.wait_for("text:set true").unwrap();
    app.press("text:reset").unwrap();
    app.wait_for("text:set false").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(
        app.screen().input_text("label:Hex").unwrap(),
        Some("#000000")
    );
}

#[component]
pub fn RichReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let notes = field!(form, notes);
    view()
        .child(
            view()
                .test_id("area")
                .w(px(600.0))
                .h(px(200.0))
                .child(notes.bind_rich_editor(rich_editor())),
        )
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || {
            format!(
                "doc {}",
                notes.value().map(|doc| doc.to_string()).unwrap_or_default()
            )
        }))
        .child(text(move || format!("dirty {}", form.is_dirty())))
        .child(text("ready"))
}

#[test]
fn a_reset_replaces_the_rich_editor_document() {
    let mut app = start(Root::of::<RichReset>());
    app.type_text("id:area", "old").unwrap();
    app.wait_for("text:dirty true").unwrap();
    app.press("text:reset").unwrap();
    app.wait_for("text:dirty false").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("dirty false"));
    app.type_text("id:area", "new").unwrap();
    app.wait_for("text:dirty true").unwrap();
    let doc = app
        .screen()
        .texts()
        .into_iter()
        .find(|line| line.starts_with("doc "))
        .unwrap()
        .to_owned();
    assert!(doc.contains("new") && !doc.contains("old"), "{doc}");
}

#[component]
pub fn ChoiceReset() -> impl IntoElement {
    let form = use_form(Values::default());
    let flag = field!(form, flag);
    let pick = field!(form, pick);
    let name = field!(form, name);
    let keys = field!(form, keys);
    let styles = field!(form, styles);
    view()
        .child(flag.bind_checkbox(checkbox().accessibility_label("Terms").child(text("Terms"))))
        .child(flag.bind_switch(switch().accessibility_label("Notify").child(text("Notify"))))
        .child(flag.bind_toggle(toggle().accessibility_label("Bold").child(text("Bold"))))
        .child(pick.bind_radio(
            Some(SharedString::from("swift")),
            radio().accessibility_label("Swift").child(text("Swift")),
        ))
        .child(styles.bind_toggle_item(
            String::from("italic"),
            toggle().accessibility_label("Italic").child(text("Italic")),
        ))
        .child(name.bind(input().test_id("name")))
        .child(
            keys.bind_shortcut_input(
                shortcut_input()
                    .test_id("keys")
                    .h(px(40.0))
                    .placeholder("Record"),
            ),
        )
        .child(text("reset").on_press(move || form.reset()))
        .child(text(move || format!("flag {}", flag.value())))
        .child(text(move || {
            format!("pick[{}]", pick.value().unwrap_or_default())
        }))
        .child(text(move || format!("styles {}", styles.value().len())))
        .child(text(move || {
            format!("keys[{}]", keys.value().unwrap_or_default())
        }))
        .child(text("ready"))
}

#[test]
fn a_reset_returns_the_choice_controls_to_their_defaults() {
    let mut app = start_on(windowed_root::<ChoiceReset>(), Os::Linux, Idiom::Desktop);
    for control in ["label:Terms", "label:Notify", "label:Bold"] {
        app.press(control).unwrap();
        app.wait_for("text:flag true").unwrap();
        app.press("text:reset").unwrap();
        app.wait_for("text:flag false").unwrap();
    }
    for _ in 0..2 {
        app.press("label:Swift").unwrap();
        app.wait_for("text:pick[swift]").unwrap();
        app.press("label:Italic").unwrap();
        app.wait_for("text:styles 1").unwrap();
        app.press("id:keys").unwrap();
        app.press_key("ctrl+k").unwrap();
        app.wait_for("text:keys[ctrl+k]").unwrap();
        app.type_text("id:name", "ab").unwrap();
        app.press("text:reset").unwrap();
        app.wait_for("text:pick[]").unwrap();
        app.wait_for("text:styles 0").unwrap();
        app.wait_for("text:keys[]").unwrap();
        assert!(app.shows("Record"));
        assert_eq!(app.screen().input_text("id:name").unwrap(), Some(""));
    }
}
