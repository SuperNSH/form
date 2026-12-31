use std::cell::{Cell, RefCell};
use std::rc::Rc;

use nsh_base::ColorPickerEvent;
use nsh_base::rich_editor::view::{RichEditor, RichEditorApi, RichEditorChange, RichEditorElement};
use nsh_base::{
    CalendarElement, CalendarValue, CheckboxElement, ColorPickerElement, Combobox, ComboboxApi,
    ComboboxElement, Date, DatePickerElement, DatePickerValue, DateTime, Editor, EditorApi,
    EditorChange, EditorElement, Input, NumberInput, NumberInputApi, NumberInputElement, OtpInput,
    OtpInputApi, OtpInputElement, PickedDate, RadioElement, SelectElement, ShortcutInputElement,
    Slider, SliderApi, SliderElement, SliderValue, SwitchElement, TimeFieldElement, TimeOfDay,
    ToggleElement,
};
use nsh_core::JsonValue;
use nsh_core::prelude::*;

use crate::field::Field;

pub trait BindField {
    fn bind(self, input: Input) -> Input;
}

impl<H: Clone + PartialEq + 'static> BindField for Field<H, String> {
    fn bind(self, input: Input) -> Input {
        let reference = element_ref();
        self.on_focus_request(move || focus_element(reference, Stop::Itself));
        input
            .element_ref(&reference)
            .value(move || self.value())
            .on_change(move |text: &str| self.handle_change(text.to_owned()))
            .on_blur(move || self.handle_blur())
    }
}

#[derive(Clone, Copy)]
enum Stop {
    Itself,
    Inside,
}

fn focus_element(reference: ElementRef, stop: Stop) -> bool {
    if reference.node().is_none() {
        return false;
    }
    reference.reveal(RevealOptions::default());
    match stop {
        Stop::Itself => reference.focus(),
        Stop::Inside => reference.focus_past(None::<ElementRef>, true),
    }
    true
}

impl<H: Clone + PartialEq + 'static, T: Clone + PartialEq + 'static> Field<H, T> {
    fn watch_element<E: Element>(self, control: E, stop: Stop) -> E {
        let reference = element_ref();
        self.on_focus_request(move || focus_element(reference, stop));
        reference.on_focus_out(move || self.handle_blur());
        control.element_ref(&reference)
    }
}

fn kept<T>(had: &Cell<bool>, value: Option<T>, empty: impl FnOnce() -> T) -> Option<T> {
    match value {
        Some(value) => {
            had.set(true);
            Some(value)
        }
        None => had.get().then(empty),
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, bool> {
    pub fn bind_switch(self, switch: SwitchElement) -> SwitchElement {
        self.watch_element(switch, Stop::Itself)
            .checked(move || self.value())
            .on_change(move |next: &bool| self.handle_change(*next))
    }

    pub fn bind_checkbox(self, checkbox: CheckboxElement) -> CheckboxElement {
        self.watch_element(checkbox, Stop::Itself)
            .checked(move || self.value())
            .on_change(move |next: &bool| self.handle_change(*next))
    }

    pub fn bind_toggle(self, toggle: ToggleElement) -> ToggleElement {
        self.watch_element(toggle, Stop::Itself)
            .pressed(move || self.value())
            .on_change(move |next: &bool| self.handle_change(*next))
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, Option<SharedString>> {
    pub fn bind_select(self, select: SelectElement) -> SelectElement {
        self.watch_element(select, Stop::Inside)
            .value(move || self.value())
            .on_change(move |next: &Option<SharedString>| self.handle_change(next.clone()))
    }

    pub fn bind_editor(self, editor: EditorElement) -> EditorElement {
        let reference = component_ref::<Editor>();
        self.on_focus_request(move || {
            let api = reference.api::<EditorApi>();
            api.inspect(|api| api.focus()).is_some()
        });
        let had = Cell::new(false);
        editor
            .component_ref(&reference)
            .value(move || kept(&had, self.value(), SharedString::default))
            .on_change(move |next: &EditorChange| self.handle_change(Some(next.value.clone())))
            .on_blur(move || self.handle_blur())
    }

    pub fn bind_otp_input(self, otp: OtpInputElement) -> OtpInputElement {
        let reference = component_ref::<OtpInput>();
        self.on_focus_request(move || {
            let api = reference.api::<OtpInputApi>();
            api.inspect(|api| api.focus()).is_some()
        });
        let had = Cell::new(false);
        otp.component_ref(&reference)
            .value(move || kept(&had, self.value(), SharedString::default))
            .on_change(move |next: &SharedString| self.handle_change(Some(next.clone())))
            .on_blur(move || self.handle_blur())
    }

    pub fn bind_shortcut_input(self, shortcut: ShortcutInputElement) -> ShortcutInputElement {
        let had = Cell::new(false);
        self.watch_element(shortcut, Stop::Itself)
            .value(move || kept(&had, self.value(), SharedString::default))
            .on_change(move |next: &SharedString| self.handle_change(Some(next.clone())))
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, Option<f64>> {
    pub fn bind_number_input(self, input: NumberInputElement) -> NumberInputElement {
        let reference = component_ref::<NumberInput>();
        self.on_focus_request(move || {
            let api = reference.api::<NumberInputApi>();
            api.inspect(|api| api.focus()).is_some()
        });
        input
            .component_ref(&reference)
            .value(move || self.value())
            .on_change(move |next: &Option<f64>| self.handle_change(*next))
            .on_blur(move || self.handle_blur())
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, Option<Vec<SharedString>>> {
    pub fn bind_combobox(self, combobox: ComboboxElement) -> ComboboxElement {
        let reference = component_ref::<Combobox>();
        self.on_focus_request(move || {
            let api = reference.api::<ComboboxApi>();
            api.inspect(|api| api.focus()).is_some()
        });
        let watched = element_ref();
        watched.on_focus_out(move || self.handle_blur());
        let had = Cell::new(false);
        combobox
            .element_ref(&watched)
            .component_ref(&reference)
            .value(move || kept(&had, self.value(), Vec::new))
            .on_change(move |next: &Vec<SharedString>| self.handle_change(Some(next.clone())))
    }
}

impl<H: Clone + PartialEq + 'static, T: Clone + PartialEq + 'static> Field<H, Vec<T>> {
    pub fn bind_toggle_item(self, item: T, toggle: ToggleElement) -> ToggleElement {
        let shown = item.clone();
        self.watch_element(toggle, Stop::Itself)
            .pressed(move || self.value().contains(&shown))
            .on_change(move |next: &bool| {
                let mut list = self.value_untracked();
                list.retain(|value| value != &item);
                if *next {
                    list.push(item.clone());
                }
                self.handle_change(list);
            })
    }
}

impl<H: Clone + PartialEq + 'static, T: Clone + PartialEq + 'static> Field<H, T> {
    pub fn bind_radio(self, option: T, radio: RadioElement) -> RadioElement {
        let shown = option.clone();
        self.watch_element(radio, Stop::Itself)
            .checked(move || self.value() == shown)
            .on_change(move |next: &bool| {
                if *next {
                    self.handle_change(option.clone());
                }
            })
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, Option<SliderValue>> {
    pub fn bind_slider(self, slider: SliderElement) -> SliderElement {
        let reference = component_ref::<Slider>();
        self.on_focus_request(move || {
            let api = reference.api::<SliderApi>();
            api.inspect(|api| api.focus(None)).is_some()
        });
        let watched = element_ref();
        watched.on_focus_out(move || self.handle_blur());
        let range = Cell::new(None);
        slider
            .element_ref(&watched)
            .component_ref(&reference)
            .value(move || match self.value() {
                Some(value) => {
                    range.set(Some(value.is_range()));
                    Some(value)
                }
                None => range.get().map(|range| {
                    if range {
                        SliderValue::Range(f64::MIN, f64::MIN)
                    } else {
                        SliderValue::Single(f64::MIN)
                    }
                }),
            })
            .on_change(move |next: &SliderValue| self.handle_change(Some(*next)))
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, Date> {
    pub fn bind_calendar(self, calendar: CalendarElement) -> CalendarElement {
        self.watch_element(calendar, Stop::Inside)
            .value(move || CalendarValue::from(self.value()))
            .on_change(move |next: &Date| self.handle_change(*next))
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, DateTime> {
    pub fn bind_date_picker(self, picker: DatePickerElement) -> DatePickerElement {
        self.watch_element(picker, Stop::Inside)
            .value(move || DatePickerValue::from(self.value()))
            .on_change(move |picked: &PickedDate| self.handle_change(picked.value))
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, Option<TimeOfDay>> {
    pub fn bind_time_field(self, time: TimeFieldElement) -> TimeFieldElement {
        let had = Cell::new(false);
        self.watch_element(time, Stop::Inside)
            .value(move || kept(&had, self.value(), TimeOfDay::default))
            .on_change(move |next: &TimeOfDay| self.handle_change(Some(*next)))
    }
}

impl<H: Clone + PartialEq + 'static> Field<H, Option<Hsla>> {
    pub fn bind_color_picker(self, picker: ColorPickerElement) -> ColorPickerElement {
        let had = Cell::new(false);
        self.watch_element(picker, Stop::Inside)
            .value(move || kept(&had, self.value(), black))
            .on_change(move |event: &ColorPickerEvent| {
                if let ColorPickerEvent::Change(color, _formatted) = event {
                    self.handle_change(Some(*color));
                }
            })
    }
}

#[derive(Default)]
struct Shown {
    value: Option<Option<JsonValue>>,
    document: Option<JsonValue>,
}

fn empty_document() -> Option<JsonValue> {
    r#"{"type":"doc","content":[{"type":"paragraph"}]}"#.parse().ok()
}

impl<H: Clone + PartialEq + 'static> Field<H, Option<JsonValue>> {
    pub fn bind_rich_editor(self, editor: RichEditorElement) -> RichEditorElement {
        let reference = component_ref::<RichEditor>();
        self.on_focus_request(move || {
            let api = reference.api::<RichEditorApi>();
            api.inspect(|api| api.focus()).is_some()
        });
        let newest = Cell::new(0u64);
        let shown = Rc::new(RefCell::new(Shown::default()));
        let typed = shown.clone();
        effect(move || {
            let value = self.value();
            if shown.borrow().value.as_ref() == Some(&value) {
                return;
            }
            let first = shown.borrow().value.is_none();
            shown.borrow_mut().value = Some(value.clone());
            if first || (value.is_some() && shown.borrow().document == value) {
                return;
            }
            untracked(|| {
                let Some(api) = reference.api::<RichEditorApi>() else {
                    return;
                };
                let Some(next) = value.or_else(empty_document) else {
                    return;
                };
                if api.set_doc_json(next).is_ok() {
                    shown.borrow_mut().document = Some(api.doc_json());
                }
            });
        });
        editor
            .component_ref(&reference)
            .content(move || self.value())
            .on_change(move |change: &RichEditorChange| {
                if change.revision < newest.get() {
                    return;
                }
                newest.set(change.revision);
                let Some(api) = reference.api::<RichEditorApi>() else {
                    return;
                };
                let document = api.doc_json();
                if typed.borrow().document.as_ref() == Some(&document) {
                    return;
                }
                {
                    let mut typed = typed.borrow_mut();
                    typed.document = Some(document.clone());
                    typed.value = Some(Some(document.clone()));
                }
                self.handle_change(Some(document));
            })
            .on_blur(move || self.handle_blur())
    }
}
