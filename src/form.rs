use std::any::Any;
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::panic::Location;
use std::pin::Pin;
use std::rc::Rc;
use std::time::Duration;

use gpui_form_core::{FieldPath, FormState, PathSegment};
use nsh_core::prelude::*;

use crate::array::Table;
use crate::field::{Access, AnyField, Field, Id, Locate, Part, Record, access};
use crate::group::{AnyGroup, FieldGroup, FormGroup};
use crate::listeners::{Callback, FormListeners};
use crate::meta::{Entries, Entry, FieldInfo, FieldMeta, FieldMetaBase, Node, Signals, Slot};
use crate::validation::{
    AsyncFormRule, CAUSE_COUNT, ErrorMap, Event, FormJob, FormRule, FormValidationResult,
    ValidationCause, ValidationError, ValidationLogic, boxed, plan,
};

pub type SubmitError = FormValidationResult;

pub type SubmitResult = Result<(), SubmitError>;

type Persist<H> = Rc<dyn Fn(&H, &H, &[String]) -> Result<(), String>>;

pub(crate) type SaveFn<H> = Box<dyn FnOnce(H) -> Pin<Box<dyn Future<Output = SubmitResult>>>>;
type SubmitFn<H> = Rc<dyn Fn(H) -> Pin<Box<dyn Future<Output = SubmitResult>>>>;

pub struct FormValidators<H> {
    pub(crate) sync: [Vec<FormRule<H>>; CAUSE_COUNT],
    pub(crate) asynch: [Vec<AsyncFormRule<H>>; CAUSE_COUNT],
    pub(crate) debounce: [Option<Duration>; CAUSE_COUNT],
}

impl<H> Default for FormValidators<H> {
    fn default() -> Self {
        Self {
            sync: Default::default(),
            asynch: Default::default(),
            debounce: [None; CAUSE_COUNT],
        }
    }
}

impl<H: 'static> FormValidators<H> {
    pub fn new() -> Self {
        Self::default()
    }

    fn push_sync(
        mut self,
        cause: ValidationCause,
        rule: impl Fn(&H) -> FormValidationResult + 'static,
    ) -> Self {
        self.sync[cause.index()].push(Rc::new(rule));
        self
    }

    fn push_async<F, Fut>(mut self, cause: ValidationCause, rule: F) -> Self
    where
        F: Fn(H) -> Fut + 'static,
        Fut: Future<Output = FormValidationResult> + 'static,
    {
        let rule: AsyncFormRule<H> = Rc::new(move |values: H| boxed(rule(values)));
        self.asynch[cause.index()].push(rule);
        self
    }

    pub fn on_change_schema(self, schema: impl crate::Schema<H> + 'static) -> Self {
        self.push_sync(ValidationCause::Change, move |values: &H| {
            crate::schema::to_result(schema.check(values))
        })
    }

    pub fn on_blur_schema(self, schema: impl crate::Schema<H> + 'static) -> Self {
        self.push_sync(ValidationCause::Blur, move |values: &H| {
            crate::schema::to_result(schema.check(values))
        })
    }

    pub fn on_submit_schema(self, schema: impl crate::Schema<H> + 'static) -> Self {
        self.push_sync(ValidationCause::Submit, move |values: &H| {
            crate::schema::to_result(schema.check(values))
        })
    }

    pub fn on_mount_schema(self, schema: impl crate::Schema<H> + 'static) -> Self {
        self.push_sync(ValidationCause::Mount, move |values: &H| {
            crate::schema::to_result(schema.check(values))
        })
    }

    pub fn on_dynamic_schema(self, schema: impl crate::Schema<H> + 'static) -> Self {
        self.push_sync(ValidationCause::Dynamic, move |values: &H| {
            crate::schema::to_result(schema.check(values))
        })
    }

    pub fn on_change_async_schema<S: crate::AsyncSchema<H> + 'static>(self, schema: S) -> Self {
        self.push_async(ValidationCause::Change, move |values: H| {
            let found = schema.check(values);
            async move { crate::schema::to_result(found.await) }
        })
    }

    pub fn on_blur_async_schema<S: crate::AsyncSchema<H> + 'static>(self, schema: S) -> Self {
        self.push_async(ValidationCause::Blur, move |values: H| {
            let found = schema.check(values);
            async move { crate::schema::to_result(found.await) }
        })
    }

    pub fn on_submit_async_schema<S: crate::AsyncSchema<H> + 'static>(self, schema: S) -> Self {
        self.push_async(ValidationCause::Submit, move |values: H| {
            let found = schema.check(values);
            async move { crate::schema::to_result(found.await) }
        })
    }

    pub fn on_dynamic_async_schema<S: crate::AsyncSchema<H> + 'static>(self, schema: S) -> Self {
        self.push_async(ValidationCause::Dynamic, move |values: H| {
            let found = schema.check(values);
            async move { crate::schema::to_result(found.await) }
        })
    }

    pub fn on_mount(self, rule: impl Fn(&H) -> FormValidationResult + 'static) -> Self {
        self.push_sync(ValidationCause::Mount, rule)
    }

    pub fn on_change(self, rule: impl Fn(&H) -> FormValidationResult + 'static) -> Self {
        self.push_sync(ValidationCause::Change, rule)
    }

    pub fn on_blur(self, rule: impl Fn(&H) -> FormValidationResult + 'static) -> Self {
        self.push_sync(ValidationCause::Blur, rule)
    }

    pub fn on_submit(self, rule: impl Fn(&H) -> FormValidationResult + 'static) -> Self {
        self.push_sync(ValidationCause::Submit, rule)
    }

    pub fn on_dynamic(self, rule: impl Fn(&H) -> FormValidationResult + 'static) -> Self {
        self.push_sync(ValidationCause::Dynamic, rule)
    }

    pub fn on_change_async<F, Fut>(self, rule: F) -> Self
    where
        F: Fn(H) -> Fut + 'static,
        Fut: Future<Output = FormValidationResult> + 'static,
    {
        self.push_async(ValidationCause::Change, rule)
    }

    pub fn on_change_async_debounce(mut self, delay: Duration) -> Self {
        self.debounce[ValidationCause::Change.index()] = Some(delay);
        self
    }

    pub fn on_blur_async<F, Fut>(self, rule: F) -> Self
    where
        F: Fn(H) -> Fut + 'static,
        Fut: Future<Output = FormValidationResult> + 'static,
    {
        self.push_async(ValidationCause::Blur, rule)
    }

    pub fn on_blur_async_debounce(mut self, delay: Duration) -> Self {
        self.debounce[ValidationCause::Blur.index()] = Some(delay);
        self
    }

    pub fn on_submit_async<F, Fut>(self, rule: F) -> Self
    where
        F: Fn(H) -> Fut + 'static,
        Fut: Future<Output = FormValidationResult> + 'static,
    {
        self.push_async(ValidationCause::Submit, rule)
    }

    pub fn on_dynamic_async<F, Fut>(self, rule: F) -> Self
    where
        F: Fn(H) -> Fut + 'static,
        Fut: Future<Output = FormValidationResult> + 'static,
    {
        self.push_async(ValidationCause::Dynamic, rule)
    }

    pub fn on_dynamic_async_debounce(mut self, delay: Duration) -> Self {
        self.debounce[ValidationCause::Dynamic.index()] = Some(delay);
        self
    }
}

pub(crate) type Loader<H> = Rc<dyn Fn(&H, &[String]) -> Option<H>>;

pub(crate) struct FormRuntime<H: 'static> {
    defaults: H,
    persist: Option<Persist<H>>,
    omit: Vec<String>,
    restore: Option<Loader<H>>,
    persist_debounce: Duration,
    persist_slot: Slot,
    last_saved: Option<H>,
    persist_writes: usize,
    baseline_moves: u64,
    form_id: String,
    default_meta: Option<Rc<dyn Any>>,
    validators: FormValidators<H>,
    listeners: FormListeners<H>,
    logic: ValidationLogic,
    async_always: bool,
    async_debounce: Duration,
    can_submit_when_invalid: bool,
    on_submit_invalid: Option<Callback<H>>,
    on_submit: Option<SubmitFn<H>>,
    errors: ErrorMap,
    slots: [Slot; CAUSE_COUNT],
    pending: [bool; CAUSE_COUNT],
    listener_slot: Slot,
    blur_listener_slot: Slot,
}

impl<H: 'static> FormRuntime<H> {
    fn take_settings(&mut self, new: FormRuntime<H>) {
        self.defaults = new.defaults;
        self.form_id = new.form_id;
        self.default_meta = new.default_meta;
        self.validators = new.validators;
        self.listeners = new.listeners;
        self.logic = new.logic;
        self.async_always = new.async_always;
        self.async_debounce = new.async_debounce;
        self.can_submit_when_invalid = new.can_submit_when_invalid;
        self.on_submit_invalid = new.on_submit_invalid;
        self.on_submit = new.on_submit;
        if self.persist.is_none() {
            self.last_saved = None;
        }
        self.persist = new.persist;
        self.omit = new.omit;
        self.restore = new.restore;
        self.persist_debounce = new.persist_debounce;
    }
}

pub struct FormOptions<H> {
    default_values: H,
    persist_hook: Option<Persist<H>>,
    omit: Vec<String>,
    restore_hook: Option<Loader<H>>,
    load_draft: bool,
    persist_debounce: Duration,
    default_state: Option<FormStateSnapshot<H>>,
    transform: Option<StateTransform<H>>,
    form_id: String,
    default_meta: Option<Rc<dyn Any>>,
    async_always: bool,
    async_debounce: Duration,
    can_submit_when_invalid: bool,
    validators: FormValidators<H>,
    validation_logic: ValidationLogic,
    listeners: FormListeners<H>,
    on_submit: Option<SubmitFn<H>>,
    on_submit_invalid: Option<Callback<H>>,
}

impl<H: 'static> FormOptions<H> {
    pub fn new(default_values: H) -> Self {
        Self {
            default_values,
            persist_hook: None,
            omit: Vec::new(),
            restore_hook: None,
            load_draft: false,
            persist_debounce: Duration::from_millis(300),
            default_state: None,
            transform: None,
            form_id: String::from("form"),
            default_meta: None,
            async_always: false,
            async_debounce: Duration::ZERO,
            can_submit_when_invalid: false,
            validators: FormValidators::default(),
            validation_logic: ValidationLogic::Default,
            listeners: FormListeners::default(),
            on_submit: None,
            on_submit_invalid: None,
        }
    }

    pub fn default_state(mut self, state: FormStateSnapshot<H>) -> Self {
        self.default_state = Some(state);
        self.load_draft = false;
        self
    }

    pub fn transform(
        mut self,
        transform: impl Fn(FormStateSnapshot<H>) -> FormStateSnapshot<H> + 'static,
    ) -> Self {
        self.transform = Some(Rc::new(transform));
        self
    }

    #[cfg(feature = "persist")]
    pub fn persist(mut self, key: impl Into<String>) -> Self
    where
        H: Clone + serde::Serialize + serde::de::DeserializeOwned,
    {
        let key = key.into();
        let load_key = key.clone();
        self.restore_hook = Some(Rc::new(move |defaults: &H, omit: &[String]| {
            load_draft(&load_key, defaults, omit)
        }));
        self.load_draft = true;
        self.persist_hook = Some(Rc::new(
            move |values: &H, defaults: &H, omit: &[String]| -> Result<(), String> {
                let text = saved_text(values, defaults, omit).map_err(|error| error.to_string())?;
                nsh_core::storage::Storage::set_item(key.clone(), text)
                    .map_err(|error| error.to_string())
            },
        ));
        self
    }

    #[cfg(feature = "persist")]
    pub fn omit(mut self, paths: &[&str]) -> Self {
        self.omit.extend(paths.iter().map(|path| normalized(path)));
        self
    }

    pub fn persist_debounce(mut self, delay: Duration) -> Self {
        self.persist_debounce = delay;
        self
    }

    pub fn form_id(mut self, id: impl Into<String>) -> Self {
        self.form_id = id.into();
        self
    }

    pub fn on_submit_meta<M: Clone + 'static>(mut self, meta: M) -> Self {
        self.default_meta = Some(Rc::new(meta));
        self
    }

    pub fn async_always(mut self, yes: bool) -> Self {
        self.async_always = yes;
        self
    }

    pub fn async_debounce(mut self, delay: Duration) -> Self {
        self.async_debounce = delay;
        self
    }

    pub fn can_submit_when_invalid(mut self, yes: bool) -> Self {
        self.can_submit_when_invalid = yes;
        self
    }

    pub fn validators(mut self, validators: FormValidators<H>) -> Self {
        self.validators = validators;
        self
    }

    pub fn validation_logic(mut self, logic: ValidationLogic) -> Self {
        self.validation_logic = logic;
        self
    }

    pub fn listeners(mut self, listeners: FormListeners<H>) -> Self {
        self.listeners = listeners;
        self
    }

    pub fn on_submit<F, Fut>(mut self, save: F) -> Self
    where
        F: Fn(H) -> Fut + 'static,
        Fut: Future<Output = SubmitResult> + 'static,
    {
        self.on_submit = Some(Rc::new(move |values: H| boxed(save(values))));
        self
    }

    pub fn on_submit_invalid(mut self, hook: impl Fn(&H) + 'static) -> Self {
        self.on_submit_invalid = Some(Rc::new(hook));
        self
    }

    fn into_parts(self) -> (FormStateSnapshot<H>, FormRuntime<H>, bool)
    where
        H: Clone,
    {
        let draft = self
            .restore_hook
            .as_ref()
            .filter(|_| self.load_draft)
            .and_then(|load| load(&self.default_values, &self.omit));
        let given = draft.is_some() || self.default_state.is_some();
        let initial = draft
            .map(FormStateSnapshot::from_values)
            .or(self.default_state)
            .unwrap_or_else(|| FormStateSnapshot::from_values(self.default_values.clone()));
        let initial = match &self.transform {
            Some(transform) => transform(initial),
            None => initial,
        };
        let last_saved = self.persist_hook.as_ref().map(|_| initial.values.clone());
        let runtime = FormRuntime {
            defaults: self.default_values,
            persist: self.persist_hook,
            omit: self.omit,
            restore: self.restore_hook,
            persist_debounce: self.persist_debounce,
            persist_slot: Slot::default(),
            last_saved,
            persist_writes: 0,
            baseline_moves: 0,
            form_id: self.form_id,
            default_meta: self.default_meta,
            validators: self.validators,
            listeners: self.listeners,
            logic: self.validation_logic,
            async_always: self.async_always,
            async_debounce: self.async_debounce,
            can_submit_when_invalid: self.can_submit_when_invalid,
            on_submit_invalid: self.on_submit_invalid,
            on_submit: self.on_submit,
            errors: ErrorMap::default(),
            slots: Default::default(),
            pending: [false; CAUSE_COUNT],
            listener_slot: Slot::default(),
            blur_listener_slot: Slot::default(),
        };
        (initial, runtime, given)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FormDiagnostics {
    pub field_paths: Vec<FieldPath>,
    pub changed_paths: Vec<FieldPath>,
    pub error_count: usize,
    pub pending_validations: usize,
    pub is_submitting: bool,
    pub submission_attempts: u32,
    pub can_submit: bool,
    pub persist_writes: usize,
}

pub struct Form<H: 'static> {
    pub(crate) state: Stored<FormState<H>>,
    pub(crate) owner: Owner,
    pub(crate) entries: Stored<Entries>,
    fields: Stored<Vec<Rc<dyn AnyField<H>>>>,
    tables: Stored<HashMap<Id, Rc<Table<H>>>>,
    loose: Stored<BTreeMap<String, ErrorMap>>,
    groups: Stored<Vec<Rc<dyn AnyGroup<H>>>>,
    runtime: Stored<FormRuntime<H>>,
    last_root: Stored<Option<H>>,
    pub(crate) flags: FormSignals,
    pub(crate) submitting: Signal<bool>,
    pub(crate) submitted: Signal<bool>,
    attempts: Signal<u32>,
    succeeded: Signal<bool>,
    successful: Signal<bool>,
}

impl<H> Clone for Form<H> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H> Copy for Form<H> {}

#[derive(Clone, Copy)]
pub(crate) struct FormSignals {
    pub root: Signal<u64>,
    pub is_dirty: Signal<bool>,
    pub touched: Signal<bool>,
    pub blurred: Signal<bool>,
    pub changed: Signal<bool>,
    pub fields_valid: Signal<bool>,
    pub fields_validating: Signal<bool>,
    pub form_valid: Signal<bool>,
    pub can_submit: Signal<bool>,
    pub errors: Signal<ErrorMap>,
    pub loose: Signal<Vec<(String, ErrorMap)>>,
    pub form_pending: Signal<bool>,
    pub last_error: Signal<Option<SubmitError>>,
    pub persist_error: Signal<Option<String>>,
    pub moved: Signal<u64>,
}

impl FormSignals {
    fn new() -> Self {
        Self {
            root: signal(0),
            is_dirty: signal(false),
            touched: signal(false),
            blurred: signal(false),
            changed: signal(false),
            fields_valid: signal(true),
            fields_validating: signal(false),
            form_valid: signal(true),
            can_submit: signal(true),
            errors: signal(ErrorMap::default()),
            loose: signal(Vec::new()),
            form_pending: signal(false),
            last_error: signal(None),
            persist_error: signal(None),
            moved: signal(0),
        }
    }
}

pub fn use_form<H: Clone + PartialEq + 'static>(initial: H) -> Form<H> {
    use_form_with(FormOptions::new(initial))
}

pub fn use_form_with<H: Clone + PartialEq + 'static>(options: FormOptions<H>) -> Form<H> {
    let (initial, runtime, _) = options.into_parts();
    let mut state = FormState::new(runtime.defaults.clone());
    state.replace_current(initial.values.clone());
    let form = Form {
        state: stored(state),
        owner: Owner::current(),
        entries: stored(Entries::new()),
        fields: stored(Vec::new()),
        tables: stored(HashMap::new()),
        loose: stored(BTreeMap::new()),
        groups: stored(Vec::new()),
        runtime: stored(runtime),
        last_root: stored(None),
        flags: FormSignals::new(),
        submitting: signal(false),
        submitted: signal(false),
        attempts: signal(0),
        succeeded: signal(false),
        successful: signal(false),
    };
    form.restore_extras(&initial);
    form.mount();
    form
}

pub fn form_options<H>(options: FormOptions<H>) -> FormOptions<H> {
    options
}

#[derive(Clone, Debug, PartialEq)]
pub struct FormStateSnapshot<H> {
    pub values: H,
    pub error_map: ErrorMap,
    pub field_meta: Vec<(FieldPath, FieldMeta)>,
    pub submission_attempts: u32,
    pub is_submitted: bool,
    pub is_submit_successful: bool,
}

impl<H> FormStateSnapshot<H> {
    pub fn from_values(values: H) -> Self {
        Self {
            values,
            error_map: ErrorMap::default(),
            field_meta: Vec::new(),
            submission_attempts: 0,
            is_submitted: false,
            is_submit_successful: false,
        }
    }
}

pub(crate) type StateTransform<H> = Rc<dyn Fn(FormStateSnapshot<H>) -> FormStateSnapshot<H>>;

#[derive(Clone)]
pub struct FormSnapshot<H> {
    pub values: H,
    pub is_dirty: bool,
    pub was_changed: bool,
    pub is_default_value: bool,
    pub is_valid: bool,
    pub can_submit: bool,
    pub is_submitting: bool,
    pub is_submitted: bool,
    pub is_submit_successful: bool,
    pub submission_attempts: u32,
    pub is_validating: bool,
    pub is_touched: bool,
    pub is_blurred: bool,
    pub is_form_valid: bool,
    pub is_fields_valid: bool,
    pub errors: Vec<ValidationError>,
}

#[derive(Clone, Debug, Default)]
pub struct AllErrors {
    pub form: ErrorMap,
    pub fields: Vec<(FieldPath, ErrorMap)>,
    pub unmatched: Vec<(String, ErrorMap)>,
}

struct SyncReport {
    form_error: bool,
    fields: Vec<bool>,
}

fn is_within(path: &FieldPath, prefix: &FieldPath) -> bool {
    path.segments().starts_with(prefix.segments())
}

#[cfg(feature = "persist")]
fn saved_text<H>(values: &H, defaults: &H, omit: &[String]) -> serde_json::Result<String>
where
    H: serde::Serialize + serde::de::DeserializeOwned,
{
    if omit.is_empty() {
        return serde_json::to_string(values);
    }
    let mut saved = serde_json::to_value(values)?;
    leave_out(&mut saved, defaults, omit)?;
    H::deserialize(&saved)?;
    serde_json::to_string(&saved)
}

#[cfg(feature = "persist")]
fn load_draft<H>(key: &str, defaults: &H, omit: &[String]) -> Option<H>
where
    H: serde::Serialize + serde::de::DeserializeOwned,
{
    let saved = nsh_core::storage::Storage::get_item(key)?;
    if omit.is_empty() {
        return serde_json::from_str(&saved).ok();
    }
    let mut draft: serde_json::Value = serde_json::from_str(&saved).ok()?;
    let stored = draft.clone();
    leave_out(&mut draft, defaults, omit).ok()?;
    if draft != stored {
        let _ = nsh_core::storage::Storage::set_item(key.to_owned(), draft.to_string());
    }
    serde_json::from_value(draft).ok()
}

#[cfg(feature = "persist")]
fn leave_out<H: serde::Serialize>(
    saved: &mut serde_json::Value,
    defaults: &H,
    omit: &[String],
) -> serde_json::Result<()> {
    let defaults = serde_json::to_value(defaults)?;
    for path in omit {
        let parts: Vec<&str> = path.split('.').collect();
        omit_path(saved, Some(&defaults), &parts);
    }
    Ok(())
}

#[cfg(feature = "persist")]
fn omit_path(value: &mut serde_json::Value, default: Option<&serde_json::Value>, path: &[&str]) {
    let Some((head, rest)) = path.split_first() else {
        *value = default.cloned().unwrap_or_else(|| blank(value));
        return;
    };
    match value {
        serde_json::Value::Object(map) => {
            if let Some(child) = map.get_mut(*head) {
                omit_path(child, default.and_then(|default| default.get(head)), rest);
            }
        }
        serde_json::Value::Array(items) => {
            let only = head.parse::<usize>().ok();
            for (index, item) in items.iter_mut().enumerate() {
                let below = default.and_then(|default| default.get(index));
                match only {
                    Some(only) if only == index => omit_path(item, below, rest),
                    Some(_) => {}
                    None => omit_path(item, below, path),
                }
            }
        }
        _ => {}
    }
}

#[cfg(feature = "persist")]
fn blank(value: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match value {
        Value::Null => Value::Null,
        Value::Bool(_) => Value::Bool(false),
        Value::Number(_) => Value::from(0),
        Value::String(_) => Value::from(""),
        Value::Array(_) => Value::Array(Vec::new()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), blank(value)))
                .collect(),
        ),
    }
}

pub(crate) fn normalized(path: &str) -> String {
    path.split(['.', '[', ']'])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(".")
}

fn default_meta() -> FieldMeta {
    FieldMeta {
        is_touched: false,
        is_blurred: false,
        was_changed: false,
        is_default_value: true,
        is_validating: false,
        error_map: ErrorMap::default(),
    }
}

pub(crate) fn focus_first_invalid<H: 'static>(targets: &[Rc<dyn AnyField<H>>]) {
    targets
        .iter()
        .filter(|field| field.invalid())
        .any(|field| field.focus());
}

impl<H: Clone + PartialEq + 'static> Form<H> {
    #[track_caller]
    pub fn field<T, G, M>(&self, path: &[&'static str], get: G, get_mut: M) -> Field<H, T>
    where
        T: Clone + PartialEq + 'static,
        G: Fn(&H) -> &T + 'static,
        M: Fn(&mut H) -> &mut T + 'static,
    {
        let id: Id = path.iter().copied().map(Part::Name).collect();
        let field_path = FieldPath::new(path);
        let locate: Locate = Rc::new(move || Some(field_path.clone()));
        self.register(Location::caller(), id, access(get, get_mut), locate)
    }

    #[track_caller]
    pub fn field_group<G, Get, GetMut>(
        &self,
        path: &[&'static str],
        get: Get,
        get_mut: GetMut,
    ) -> FieldGroup<H, G>
    where
        G: Clone + PartialEq + 'static,
        Get: Fn(&H) -> &G + 'static,
        GetMut: Fn(&mut H) -> &mut G + 'static,
    {
        FieldGroup::new(self.field(path, get, get_mut))
    }

    #[track_caller]
    pub fn form_group<G, Get, GetMut>(
        &self,
        path: &[&'static str],
        get: Get,
        get_mut: GetMut,
    ) -> FormGroup<H, G>
    where
        G: Clone + PartialEq + 'static,
        Get: Fn(&H) -> &G + 'static,
        GetMut: Fn(&mut H) -> &mut G + 'static,
    {
        FormGroup::new(self.field_group(path, get, get_mut))
    }

    pub(crate) fn add_group(&self, group: Rc<dyn AnyGroup<H>>) {
        self.groups.with(|groups| {
            groups.retain(|group| !group.retired());
            groups.push(group);
        });
    }

    fn live_groups(&self) -> Vec<Rc<dyn AnyGroup<H>>> {
        self.groups.with(|groups| {
            groups.retain(|group| !group.retired());
            groups.clone()
        })
    }

    pub(crate) fn group_event(&self, path: &FieldPath, event: Event) {
        for group in self.live_groups() {
            group.event(path, event);
        }
    }

    pub(crate) fn register<T: Clone + PartialEq + 'static>(
        &self,
        site: &'static Location<'static>,
        id: Id,
        access: Access<H, T>,
        locate: Locate,
    ) -> Field<H, T> {
        let found = self
            .registered()
            .into_iter()
            .filter(|field| field.id() == id)
            .find_map(|field| field.record_any().downcast::<Record<H, T>>().ok());
        if let Some(record) = found {
            return self.owner.run(|| Field::handle(*self, record, site));
        }
        let record = Rc::new(Record::new(id, access, locate));
        let field = self.owner.run(|| Field::handle(*self, record, site));
        self.fields.with(|fields| fields.push(Rc::new(field)));
        self.adopt_loose(field.try_path());
        self.bump();
        field
    }

    pub(crate) fn table(&self, id: Id, make: impl FnOnce() -> Table<H>) -> Rc<Table<H>> {
        self.tables
            .with(|tables| tables.entry(id).or_insert_with(|| Rc::new(make())).clone())
    }

    fn adopt_loose(&self, path: Option<FieldPath>) {
        let Some(path) = path else {
            return;
        };
        let Some(errors) = self.loose.with(|loose| loose.remove(&path.to_string())) else {
            return;
        };
        self.signals_for(&path);
        self.entries.with(|entries| {
            if let Some(node) = entries.get_mut(&path) {
                node.entry.from_form = errors.over(&node.entry.from_form);
            }
        });
    }

    fn drop_missing_rows(&self) {
        let tables: Vec<(Id, Rc<Table<H>>)> = self.tables.with(|tables| {
            tables
                .iter()
                .map(|(id, table)| (id.clone(), table.clone()))
                .collect()
        });
        for (id, table) in tables {
            let Some(len) = self.state.with(|state| (table.len)(state.current())) else {
                self.tables.with(|tables| tables.remove(&id));
                continue;
            };
            let before = table.rows.borrow().keys.len();
            table.rows.borrow_mut().sync(len);
            if len < before
                && let Some(prefix) = (table.locate)()
            {
                self.forget_rows_from(&prefix, len);
            }
        }
        let gone: Vec<Rc<dyn AnyField<H>>> = self
            .registered()
            .into_iter()
            .filter(|field| field.path().is_none())
            .collect();
        if gone.is_empty() {
            return;
        }
        for field in &gone {
            field.cancel_all();
        }
        self.fields.with(|fields| {
            fields.retain(|field| !gone.iter().any(|dead| dead.key() == field.key()));
        });
    }

    fn forget_rows_from(&self, prefix: &FieldPath, len: usize) {
        let depth = prefix.segments().len();
        self.entries.with(|entries| {
            for (path, node) in entries.iter_mut() {
                if is_within(path, prefix)
                    && matches!(path.segments().get(depth), Some(PathSegment::Index(row)) if *row >= len)
                {
                    node.entry = Entry::default();
                }
            }
        });
    }

    pub(crate) fn bump(&self) {
        let now = self.values_untracked();
        let differs = self.last_root.with(|last| last.as_ref() != Some(&now));
        if differs {
            self.schedule_save();
            self.last_root.with(|last| *last = Some(now));
        }
        batch(|| {
            self.drop_missing_rows();
            for field in self.registered() {
                field.publish();
            }
            let nodes: Vec<(Signals, Entry)> = self.entries.with(|entries| {
                entries
                    .values()
                    .map(|node| (node.sig, node.entry.clone()))
                    .collect()
            });
            for (sig, entry) in &nodes {
                sig.apply(entry);
            }
            if differs {
                self.flags.root.update(|root| *root = root.wrapping_add(1));
            }
            self.refresh_flags();
        });
    }

    fn schedule_save(&self) {
        let (persisting, delay) = self
            .runtime
            .with(|runtime| (runtime.persist.is_some(), runtime.persist_debounce));
        if !persisting {
            return;
        }
        let generation = self.runtime.with(|runtime| runtime.persist_slot.restart());
        let form = *self;
        let task = self.spawn_owned(async move {
            timer(delay).await;
            if form
                .runtime
                .with(|runtime| runtime.persist_slot.is_current(generation))
            {
                form.write_saved();
            }
        });
        self.runtime
            .with(|runtime| runtime.persist_slot.set_task(task));
    }

    pub(crate) fn spawn_owned<Fut>(&self, future: Fut) -> Spawned<()>
    where
        Fut: Future<Output = ()> + 'static,
    {
        self.owner.run(|| spawn(future))
    }

    fn write_saved(&self) {
        let now = self.values_untracked();
        let persist = self.runtime.with(|runtime| runtime.persist.clone());
        let Some(persist) = persist else {
            return;
        };
        let differs = self
            .runtime
            .with(|runtime| runtime.last_saved.as_ref() != Some(&now));
        if !differs {
            self.flags.persist_error.set(None);
            return;
        }
        let (defaults, omit) = self
            .runtime
            .with(|runtime| (runtime.defaults.clone(), runtime.omit.clone()));
        match persist(&now, &defaults, &omit) {
            Ok(()) => {
                self.runtime.with(|runtime| {
                    runtime.last_saved = Some(now);
                    runtime.persist_writes += 1;
                });
                self.flags.persist_error.set(None);
            }
            Err(error) => self.flags.persist_error.set(Some(error)),
        }
    }

    pub fn persist_error(&self) -> Option<String> {
        self.flags.persist_error.get()
    }

    pub fn save_values(&self) {
        self.runtime.with(|runtime| runtime.persist_slot.cancel());
        self.write_saved();
    }

    pub fn restore_values(&self) {
        self.runtime.with(|runtime| runtime.persist_slot.cancel());
        let loader = self.runtime.with(|runtime| {
            let load = runtime.restore.clone()?;
            Some((load, runtime.defaults.clone(), runtime.omit.clone()))
        });
        let Some(values) = loader.and_then(|(load, defaults, omit)| load(&defaults, &omit)) else {
            return;
        };
        self.runtime
            .with(|runtime| runtime.last_saved = Some(values.clone()));
        self.reset_with(values);
    }

    fn restore_extras(&self, state: &FormStateSnapshot<H>) {
        self.runtime
            .with(|runtime| runtime.errors = state.error_map.clone());
        self.attempts.set(state.submission_attempts);
        self.succeeded.set(state.is_submitted);
        self.successful.set(state.is_submit_successful);
        for (path, meta) in &state.field_meta {
            self.signals_for(path);
            self.entries.with(|entries| {
                if let Some(node) = entries.get_mut(path) {
                    node.entry.touched = meta.is_touched;
                    node.entry.blurred = meta.is_blurred;
                    node.entry.dirty = meta.was_changed;
                    node.entry.own = meta.error_map.clone();
                }
            });
        }
        self.bump();
    }

    pub fn save_state(&self) -> FormStateSnapshot<H> {
        let field_meta = self
            .registered()
            .into_iter()
            .filter_map(|field| field.path().map(|path| (path, field.snapshot())))
            .collect();
        FormStateSnapshot {
            values: self.values(),
            error_map: self.error_map(),
            field_meta,
            submission_attempts: self.attempts.get(),
            is_submitted: self.succeeded.get(),
            is_submit_successful: self.successful.get(),
        }
    }

    pub fn merge_form(&self, state: FormStateSnapshot<H>) {
        self.state
            .with(|current| current.replace_current(state.values.clone()));
        self.restore_extras(&state);
    }

    pub fn update(&self, options: FormOptions<H>) {
        let untouched = !self.flags.touched.get_untracked();
        let (initial, settings, given) = options.into_parts();
        if untouched
            && self
                .runtime
                .with(|runtime| runtime.defaults != settings.defaults)
        {
            let defaults = settings.defaults.clone();
            self.state
                .with(|current| *current = FormState::new(defaults));
            self.note_baseline_move();
        }
        self.runtime.with(|runtime| runtime.take_settings(settings));
        if untouched && given {
            self.state
                .with(|current| current.replace_current(initial.values.clone()));
            self.restore_extras(&initial);
        }
        self.bump();
    }

    fn refresh_flags(&self) {
        let mut touched = false;
        let mut blurred = false;
        let mut changed = false;
        let mut mount_error = false;
        let mut fields_valid = true;
        let mut fields_validating = false;
        for field in self.registered() {
            let entry = field.entry();
            let effective = entry.effective();
            touched |= entry.touched;
            blurred |= entry.blurred;
            changed |= entry.dirty;
            fields_valid &= effective.is_empty();
            fields_validating |= entry.is_validating();
            mount_error |= effective.get(ValidationCause::Mount).is_some();
        }
        let errors = self.runtime.with(|runtime| runtime.errors.clone());
        let form_valid = errors.is_empty();
        let loose = self.loose_errors();
        fields_valid &= loose.is_empty();
        mount_error |= loose
            .iter()
            .any(|(_, errors)| errors.get(ValidationCause::Mount).is_some());
        mount_error |= errors.get(ValidationCause::Mount).is_some();
        let attempts = self.attempts.get_untracked();
        let submitting = self.submitting.get_untracked();
        let when_invalid = self.runtime.with(|runtime| runtime.can_submit_when_invalid);
        let valid = fields_valid && form_valid;
        let can_submit = (attempts == 0 && !touched && !mount_error)
            || (!fields_validating && !submitting && valid)
            || when_invalid;
        let form_pending = self
            .runtime
            .with(|runtime| runtime.pending.iter().any(|pending| *pending));
        let is_dirty = self.state.with(|state| state.is_dirty());
        let flags = &self.flags;
        flags.is_dirty.set(is_dirty);
        flags.touched.set(touched);
        flags.blurred.set(blurred);
        flags.changed.set(changed);
        flags.fields_valid.set(fields_valid);
        flags.fields_validating.set(fields_validating);
        flags.form_valid.set(form_valid);
        flags.can_submit.set(can_submit);
        flags.errors.set(errors);
        flags.loose.set(loose);
        flags.form_pending.set(form_pending);
    }

    pub(crate) fn signals_for(&self, path: &FieldPath) -> Signals {
        if let Some(sig) = self
            .entries
            .with(|entries| entries.get(path).map(|node| node.sig))
        {
            return sig;
        }
        let sig = self.owner.run(Signals::new);
        self.entries.with(|entries| {
            entries
                .entry(path.clone())
                .or_insert_with(|| Node {
                    entry: Entry::default(),
                    sig,
                })
                .sig
        })
    }

    fn loose_errors(&self) -> Vec<(String, ErrorMap)> {
        self.loose.with(|loose| {
            loose
                .iter()
                .map(|(path, errors)| (path.clone(), errors.clone()))
                .collect()
        })
    }

    pub(crate) fn registered(&self) -> Vec<Rc<dyn AnyField<H>>> {
        self.fields.with(|fields| fields.clone())
    }

    fn find(&self, path: &FieldPath) -> Option<Rc<dyn AnyField<H>>> {
        self.registered()
            .into_iter()
            .find(|field| field.path().as_ref() == Some(path))
    }

    pub(crate) fn async_debounce_default(&self) -> Duration {
        self.runtime.with(|runtime| runtime.async_debounce)
    }

    pub(crate) fn runs_async_always(&self) -> bool {
        self.runtime.with(|runtime| runtime.async_always)
    }

    fn causes(&self, event: Event) -> Vec<ValidationCause> {
        self.causes_at(event, self.attempts.get_untracked())
    }

    pub(crate) fn causes_at(&self, event: Event, attempts: u32) -> Vec<ValidationCause> {
        let logic = self.runtime.with(|runtime| runtime.logic);
        plan(event, logic, attempts)
    }

    pub fn values(&self) -> H {
        self.flags.root.get();
        self.values_untracked()
    }

    pub fn values_untracked(&self) -> H {
        self.state.with(|state| state.current().clone())
    }

    pub fn set_values(&self, values: H) {
        self.state.with(|state| state.replace_current(values));
        self.clear_feedback();
        self.bump();
    }

    pub fn is_dirty(&self) -> bool {
        self.flags.is_dirty.get()
    }

    pub fn is_default_value(&self) -> bool {
        !self.flags.is_dirty.get()
    }

    pub fn was_changed(&self) -> bool {
        self.flags.changed.get()
    }

    pub fn is_pristine(&self) -> bool {
        !self.was_changed()
    }

    pub fn is_touched(&self) -> bool {
        self.flags.touched.get()
    }

    pub fn is_blurred(&self) -> bool {
        self.flags.blurred.get()
    }

    pub fn is_valid(&self) -> bool {
        self.flags.fields_valid.get()
            && self.flags.form_valid.get()
            && !self.flags.fields_validating.get()
    }

    pub fn is_fields_valid(&self) -> bool {
        self.flags.fields_valid.get()
    }

    pub fn is_form_valid(&self) -> bool {
        self.flags.form_valid.get()
    }

    pub fn is_validating(&self) -> bool {
        self.flags.fields_validating.get()
    }

    pub fn is_fields_validating(&self) -> bool {
        self.flags.fields_validating.get()
    }

    pub fn is_form_validating(&self) -> bool {
        self.flags.form_pending.get()
    }

    pub fn can_submit(&self) -> bool {
        self.flags.can_submit.get()
    }

    pub fn is_submitting(&self) -> bool {
        self.submitting.get()
    }

    pub fn is_submitted(&self) -> bool {
        self.succeeded.get()
    }

    pub fn is_submit_successful(&self) -> bool {
        self.successful.get()
    }

    pub fn submission_attempts(&self) -> u32 {
        self.attempts.get()
    }

    pub fn submit_count(&self) -> u32 {
        self.submission_attempts()
    }

    pub fn error_map(&self) -> ErrorMap {
        self.flags.errors.get()
    }

    pub fn errors(&self) -> Vec<ValidationError> {
        self.error_map().messages()
    }

    pub fn error(&self) -> Option<String> {
        self.error_map().first()
    }

    pub fn get_field_info(&self, path: &FieldPath) -> Option<FieldInfo> {
        self.find(path).map(|field| FieldInfo {
            path: path.clone(),
            registered: true,
            validation: field.validation(),
        })
    }

    pub fn field_meta_base(&self, path: &FieldPath) -> Option<FieldMetaBase> {
        self.find(path).map(|field| field.meta_base())
    }

    pub fn field_meta(&self, path: &FieldPath) -> Option<FieldMeta> {
        self.find(path).map(|field| field.snapshot())
    }

    pub fn snapshot(&self) -> FormSnapshot<H> {
        FormSnapshot {
            values: self.values(),
            is_dirty: self.is_dirty(),
            was_changed: self.was_changed(),
            is_default_value: self.is_default_value(),
            is_valid: self.is_valid(),
            can_submit: self.can_submit(),
            is_submitting: self.submitting.get(),
            is_submitted: self.succeeded.get(),
            is_submit_successful: self.successful.get(),
            submission_attempts: self.attempts.get(),
            is_validating: self.is_validating(),
            is_touched: self.is_touched(),
            is_blurred: self.is_blurred(),
            is_form_valid: self.is_form_valid(),
            is_fields_valid: self.is_fields_valid(),
            errors: self.errors(),
        }
    }

    pub fn select<R: PartialEq + 'static>(
        &self,
        pick: impl Fn(&FormSnapshot<H>) -> R + 'static,
    ) -> Memo<R> {
        let form = *self;
        computed(move || pick(&form.snapshot()))
    }

    pub fn get_all_errors(&self) -> AllErrors {
        let fields = self
            .registered()
            .into_iter()
            .filter_map(|field| field.path().map(|path| (path, field.snapshot().error_map)))
            .collect();
        AllErrors {
            form: self.error_map(),
            fields,
            unmatched: self.flags.loose.get(),
        }
    }

    pub fn reset(&self) {
        self.note_baseline_move();
        self.state.with(FormState::reset_to_baseline);
        self.clear_feedback();
        self.attempts.set(0);
        self.bump();
    }

    pub fn mark_saved(&self) {
        self.note_baseline_move();
        self.state.with(FormState::sync_baseline);
        self.bump();
    }

    pub fn load(&self, values: H) {
        self.reset_with(values);
    }

    pub fn reset_with(&self, values: H) {
        self.note_baseline_move();
        self.state.with(|state| *state = FormState::new(values));
        self.clear_feedback();
        self.attempts.set(0);
        self.bump();
    }

    pub fn reset_field(&self, path: &FieldPath) {
        match self.find(path) {
            Some(field) => field.reset_value(),
            None => {
                self.entries.with(|entries| {
                    if let Some(node) = entries.get_mut(path) {
                        node.entry = Entry::default();
                    }
                });
                self.bump();
            }
        }
    }

    pub fn reset_field_meta(&self, path: &FieldPath) {
        if let Some(field) = self.find(path) {
            field.cancel_all();
        }
        self.entries.with(|entries| {
            if let Some(node) = entries.get_mut(path) {
                node.entry = Entry::default();
            }
        });
        self.bump();
    }

    pub fn set_field_meta(&self, path: &FieldPath, change: impl FnOnce(&mut FieldMeta)) {
        let mut meta = self
            .find(path)
            .map(|field| field.snapshot())
            .unwrap_or_else(default_meta);
        change(&mut meta);
        self.signals_for(path);
        self.entries.with(|entries| {
            if let Some(node) = entries.get_mut(path) {
                node.entry.touched = meta.is_touched;
                node.entry.blurred = meta.is_blurred;
                node.entry.dirty = meta.was_changed;
                node.entry.own = meta.error_map;
            }
        });
        self.bump();
    }

    pub fn delete_field(&self, path: &FieldPath) {
        let doomed: Vec<Rc<dyn AnyField<H>>> = self
            .registered()
            .into_iter()
            .filter(|field| field.path().is_some_and(|own| is_within(&own, path)))
            .collect();
        for field in &doomed {
            field.cancel_all();
        }
        self.fields.with(|fields| {
            fields.retain(|field| !doomed.iter().any(|gone| gone.key() == field.key()));
        });
        let gone = path.to_string();
        self.loose.with(|loose| {
            loose.retain(|key, _| key != &gone && !key.starts_with(&format!("{gone}.")));
        });
        self.entries.with(|entries| {
            for (own, node) in entries.iter_mut() {
                if is_within(own, path) {
                    node.entry = Entry::default();
                }
            }
        });
        self.bump();
    }

    pub fn set_error_map(&self, map: ErrorMap) {
        self.runtime.with(|runtime| runtime.errors = map);
        self.bump();
    }

    pub fn on_submit_invalid(&self, hook: impl Fn(&H) + 'static) {
        self.runtime
            .with(|runtime| runtime.on_submit_invalid = Some(Rc::new(hook)));
    }

    pub fn can_submit_when_invalid(&self, yes: bool) {
        self.runtime
            .with(|runtime| runtime.can_submit_when_invalid = yes);
        self.bump();
    }

    pub fn async_debounce(&self, delay: Duration) {
        self.runtime.with(|runtime| runtime.async_debounce = delay);
    }

    pub fn async_always(&self, yes: bool) {
        self.runtime.with(|runtime| runtime.async_always = yes);
    }

    pub fn mount(&self) {
        let targets = self.registered();
        self.run_event(Event::Mount, &targets, false);
        for group in self.live_groups() {
            group.mount();
        }
        let listener = self
            .runtime
            .with(|runtime| runtime.listeners.on_mount.clone());
        if let Some(listener) = listener {
            listener(&self.values_untracked());
        }
    }

    pub fn validate(&self) -> bool {
        self.submitted.set(true);
        self.mark_all_touched();
        let targets = self.registered();
        self.run_event(Event::Submit, &targets, false);
        if self.any_error_now() {
            focus_first_invalid(&targets);
            false
        } else {
            true
        }
    }

    pub fn validate_all_fields(&self, cause: ValidationCause) {
        self.submitted.set(true);
        self.mark_all_touched();
        let targets = self.registered();
        self.run_event(Event::of_cause(cause), &targets, true);
    }

    pub fn validate_field(&self, path: &FieldPath, cause: ValidationCause) -> Vec<ValidationError> {
        let Some(field) = self.find(path) else {
            return Vec::new();
        };
        field.mark_touched();
        self.run_event(Event::of_cause(cause), std::slice::from_ref(&field), true);
        field.snapshot().errors()
    }

    pub fn submit<F, Fut>(&self, save: F)
    where
        F: FnOnce(H) -> Fut + 'static,
        Fut: Future<Output = SubmitResult> + 'static,
    {
        self.submit_flow(Box::new(move |values: H| boxed(save(values))));
    }

    pub fn handle_submit<F, Fut>(&self, save: F)
    where
        F: FnOnce(H) -> Fut + 'static,
        Fut: Future<Output = SubmitResult> + 'static,
    {
        self.submit(save);
    }

    pub fn handle_submit_with_meta<M, F, Fut>(&self, meta: M, save: F)
    where
        M: 'static,
        F: FnOnce(H, M) -> Fut + 'static,
        Fut: Future<Output = SubmitResult> + 'static,
    {
        self.submit_flow(Box::new(move |values: H| boxed(save(values, meta))));
    }

    pub fn last_error(&self) -> Option<SubmitError> {
        self.flags.last_error.get()
    }

    pub fn take_last_error(&self) -> Option<SubmitError> {
        let error = self.flags.last_error.get_untracked();
        self.flags.last_error.set(None);
        error
    }

    pub fn set_error(&self, error: SubmitError) {
        self.apply_submit_error(error);
    }

    pub fn clear_error(&self) {
        self.flags.last_error.set(None);
        self.runtime
            .with(|runtime| runtime.errors.set(ValidationCause::Server, None));
        self.set_loose(ValidationCause::Server, &[]);
        self.bump();
    }

    pub fn changed_paths(&self) -> Vec<FieldPath> {
        self.registered()
            .into_iter()
            .filter(|field| !field.snapshot().is_default_value)
            .filter_map(|field| field.path())
            .collect()
    }

    pub fn is_field_dirty(&self, path: &FieldPath) -> bool {
        self.find(path)
            .is_some_and(|field| !field.snapshot().is_default_value)
    }

    pub fn diagnostics(&self) -> FormDiagnostics {
        let fields = self.registered();
        let field_paths = fields.iter().filter_map(|field| field.path()).collect();
        let error_count = fields
            .iter()
            .map(|field| field.snapshot().errors().len())
            .sum::<usize>()
            + self
                .flags
                .loose
                .get()
                .iter()
                .map(|(_, errors)| errors.messages().len())
                .sum::<usize>()
            + self.errors().len();
        let pending_validations = fields
            .iter()
            .filter(|field| field.snapshot().is_validating)
            .count()
            + usize::from(self.is_form_validating());
        FormDiagnostics {
            field_paths,
            changed_paths: self.changed_paths(),
            error_count,
            pending_validations,
            is_submitting: self.is_submitting(),
            submission_attempts: self.submission_attempts(),
            can_submit: self.can_submit(),
            persist_writes: self.runtime.with(|runtime| runtime.persist_writes),
        }
    }

    pub fn submit_with_options(&self) {
        let save = self.runtime.with(|runtime| runtime.on_submit.clone());
        if let Some(save) = save {
            self.submit_flow(Box::new(move |values: H| save(values)));
        }
    }

    pub fn parse_values_with_schema(
        &self,
        schema: &dyn crate::Schema<H>,
    ) -> Result<H, Vec<crate::SchemaIssue>> {
        let values = self.values_untracked();
        let issues = schema.check(&values);
        self.show_issues(&issues);
        if issues.is_empty() {
            Ok(values)
        } else {
            Err(issues)
        }
    }

    pub async fn parse_values_with_schema_async<S: crate::AsyncSchema<H>>(
        &self,
        schema: &S,
    ) -> Result<H, Vec<crate::SchemaIssue>> {
        let values = self.values_untracked();
        let issues = schema.check(values.clone()).await;
        self.show_issues(&issues);
        if issues.is_empty() {
            Ok(values)
        } else {
            Err(issues)
        }
    }

    fn show_issues(&self, issues: &[crate::SchemaIssue]) {
        self.submitted.set(true);
        self.apply_form_result(
            ValidationCause::Submit,
            crate::schema::to_result(issues.to_vec()),
        );
    }

    pub fn form_id(&self) -> String {
        self.runtime.with(|runtime| runtime.form_id.clone())
    }

    pub fn get_field_value<T: 'static>(&self, path: &FieldPath) -> Option<T> {
        self.find(path)?
            .value_any()
            .downcast::<T>()
            .ok()
            .map(|value| *value)
    }

    pub fn handle_submit_meta<M, F, Fut>(&self, save: F)
    where
        M: Clone + Default + 'static,
        F: FnOnce(H, M) -> Fut + 'static,
        Fut: Future<Output = SubmitResult> + 'static,
    {
        let meta = self
            .runtime
            .with(|runtime| {
                runtime
                    .default_meta
                    .as_ref()
                    .and_then(|meta| meta.downcast_ref::<M>())
                    .cloned()
            })
            .unwrap_or_default();
        self.submit_flow(Box::new(move |values: H| boxed(save(values, meta))));
    }

    fn submit_flow(&self, save: SaveFn<H>) {
        if self.submitting.get_untracked() {
            return;
        }
        self.mark_all_touched();
        self.attempts
            .update(|count| *count = count.saturating_add(1));
        self.submitted.set(true);
        self.succeeded.set(false);
        self.successful.set(false);
        self.bump();

        let targets = self.registered();
        let values = self.values_untracked();
        let baseline_moves = self.baseline_moves();
        let causes = self.causes(Event::Submit);
        let report = self.run_sync(&causes, &targets);
        let always = self.runs_async_always();
        let invalid = self.any_error_now();
        if invalid && !always {
            self.reject(&targets, &values);
            return;
        }
        let has_async = targets
            .iter()
            .any(|field| causes.iter().any(|cause| field.has_async(*cause)))
            || causes.iter().any(|cause| self.has_form_async(*cause));
        let form = *self;
        if !has_async {
            if invalid {
                self.reject(&targets, &values);
                return;
            }
            self.submitting.set(true);
            self.spawn_owned(
                async move { form.succeed(values, save, targets, baseline_moves).await },
            );
            return;
        }
        self.submitting.set(true);
        let any_failed = report.form_error || report.fields.iter().any(|failed| *failed);
        let failed = report.fields;
        self.spawn_owned(async move {
            let rejected = form
                .run_submit_checks(causes, &targets, failed, any_failed, &values)
                .await;
            if rejected || form.any_error_now() {
                form.submitting.set(false);
                form.reject(&targets, &values);
                return;
            }
            form.succeed(values, save, targets, baseline_moves).await;
        });
    }

    async fn run_submit_checks(
        self,
        causes: Vec<ValidationCause>,
        targets: &[Rc<dyn AnyField<H>>],
        failed: Vec<bool>,
        any_failed: bool,
        values: &H,
    ) -> bool {
        let always = self.runs_async_always();
        let rejected = Rc::new(Cell::new(false));
        let mut jobs = Vec::new();
        for (field, failed) in targets.iter().zip(failed) {
            for cause in &causes {
                if !field.has_async(*cause) {
                    continue;
                }
                if failed && !always {
                    field.cancel_async(*cause);
                    continue;
                }
                if let Some(job) = field.submit_job(*cause, values) {
                    let generation = field.begin_async(*cause);
                    let field = Rc::clone(field);
                    let cause = *cause;
                    let rejected = rejected.clone();
                    jobs.push(Box::pin(async move {
                        let answer = job.await;
                        rejected.set(rejected.get() || answer.is_some());
                        field.finish_async(cause, generation, answer);
                    }) as Pin<Box<dyn Future<Output = ()>>>);
                }
            }
        }
        for &cause in &causes {
            if !self.has_form_async(cause) {
                continue;
            }
            if any_failed && !always {
                self.cancel_form_async(cause);
                continue;
            }
            if let Some(job) = self.form_job(cause, values, true) {
                let generation = self.begin_form_async(cause);
                let form = self;
                let rejected = rejected.clone();
                jobs.push(Box::pin(async move {
                    let result = job.await;
                    let failed = result.form.is_some() || !result.fields.is_empty();
                    rejected.set(rejected.get() || failed);
                    form.finish_form_async(cause, generation, result);
                }) as Pin<Box<dyn Future<Output = ()>>>);
            }
        }
        let handles: Vec<Spawned<()>> = jobs.into_iter().map(|job| self.spawn_owned(job)).collect();
        for handle in handles {
            handle.await;
        }
        rejected.get()
    }

    async fn succeed(
        self,
        values: H,
        save: SaveFn<H>,
        targets: Vec<Rc<dyn AnyField<H>>>,
        baseline_moves: u64,
    ) {
        for field in &targets {
            field.fire_submit();
        }
        let listener = self
            .runtime
            .with(|runtime| runtime.listeners.on_submit.clone());
        if let Some(listener) = listener {
            listener(&values);
        }
        let outcome = save(values.clone()).await;
        match outcome {
            Ok(()) => {
                if self.baseline_moves() == baseline_moves {
                    self.save_baseline(values);
                }
                self.succeeded.set(true);
                self.successful.set(true);
            }
            Err(error) => {
                self.successful.set(false);
                self.apply_submit_error(error);
            }
        }
        self.bump();
        self.submitting.set(false);
    }

    fn baseline_moves(&self) -> u64 {
        self.runtime.with(|runtime| runtime.baseline_moves)
    }

    fn note_baseline_move(&self) {
        self.runtime.with(|runtime| runtime.baseline_moves += 1);
    }

    fn save_baseline(&self, saved: H) {
        self.state.with(|state| {
            let edited = state.current().clone();
            state.replace_current(saved);
            state.sync_baseline();
            state.replace_current(edited);
        });
    }

    fn apply_submit_error(&self, error: SubmitError) {
        self.flags.last_error.set(Some(error.clone()));
        if let Some(message) = error.form {
            self.runtime
                .with(|runtime| runtime.errors.set(ValidationCause::Server, Some(message)));
        }
        let records = self.registered();
        for (path, message) in error.fields {
            let path = normalized(&path);
            let target = records
                .iter()
                .find(|field| field.path().is_some_and(|own| own.to_string() == path));
            match target {
                Some(field) => field.set_server(message),
                None => {
                    self.loose.with(|loose| {
                        loose
                            .entry(path)
                            .or_default()
                            .set(ValidationCause::Server, Some(message));
                    });
                }
            }
        }
        self.bump();
    }

    fn reject(&self, targets: &[Rc<dyn AnyField<H>>], values: &H) {
        focus_first_invalid(targets);
        let hook = self
            .runtime
            .with(|runtime| runtime.on_submit_invalid.clone());
        if let Some(hook) = hook {
            hook(values);
        }
    }

    fn any_error_now(&self) -> bool {
        self.registered().iter().any(|field| field.invalid())
            || self.loose.with(|loose| !loose.is_empty())
            || self.runtime.with(|runtime| !runtime.errors.is_empty())
    }

    fn mark_all_touched(&self) {
        for field in self.registered() {
            field.mark_touched();
        }
        self.bump();
    }

    fn clear_feedback(&self) {
        for group in self.live_groups() {
            group.reset();
        }
        for field in self.registered() {
            field.cancel_all();
        }
        self.entries.with(|entries| {
            for node in entries.values_mut() {
                node.entry = Entry::default();
            }
        });
        self.loose.with(BTreeMap::clear);
        self.runtime.with(|runtime| {
            runtime.errors = ErrorMap::default();
            for slot in runtime.slots.iter_mut() {
                slot.cancel();
            }
            runtime.pending = [false; CAUSE_COUNT];
            runtime.listener_slot.cancel();
            runtime.blur_listener_slot.cancel();
        });
        self.submitted.set(false);
        self.succeeded.set(false);
        self.successful.set(false);
    }

    fn run_sync(&self, causes: &[ValidationCause], targets: &[Rc<dyn AnyField<H>>]) -> SyncReport {
        let values = self.values_untracked();
        let mut form_error = false;
        for cause in causes {
            let rules = self
                .runtime
                .with(|runtime| runtime.validators.sync[cause.index()].clone());
            let mut result = FormValidationResult::default();
            for rule in rules {
                let found = rule(&values);
                if result.form.is_none() {
                    result.form = found.form;
                }
                result.fields.extend(found.fields);
            }
            form_error |= result.form.is_some();
            self.apply_form_result(*cause, result);
        }
        let fields = targets
            .iter()
            .map(|field| field.sync(causes, &values))
            .collect();
        SyncReport { form_error, fields }
    }

    fn apply_form_result(&self, cause: ValidationCause, result: FormValidationResult) {
        self.runtime
            .with(|runtime| runtime.errors.set(cause, result.form.clone()));
        let mut messages: Vec<(String, String)> = result
            .fields
            .into_iter()
            .map(|(path, message)| (normalized(&path), message))
            .collect();
        let mut claimed = Vec::new();
        for field in self.registered() {
            let path = field.path().map(|path| path.to_string());
            let message = path.as_deref().and_then(|path| {
                messages
                    .iter()
                    .find(|(name, _)| name == path)
                    .map(|(_, message)| message.clone())
            });
            claimed.extend(path);
            field.set_from_form(cause, message);
        }
        messages.retain(|(path, _)| !claimed.contains(path));
        self.set_loose(cause, &messages);
        self.bump();
    }

    fn set_loose(&self, cause: ValidationCause, messages: &[(String, String)]) {
        self.loose.with(|loose| {
            for errors in loose.values_mut() {
                errors.set(cause, None);
            }
            for (path, message) in messages {
                let errors = loose.entry(path.clone()).or_default();
                if errors.get(cause).is_none() {
                    errors.set(cause, Some(message.clone()));
                }
            }
            loose.retain(|_, errors| !errors.is_empty());
        });
    }

    pub(crate) fn run_event(
        &self,
        event: Event,
        targets: &[Rc<dyn AnyField<H>>],
        with_async: bool,
    ) -> bool {
        let causes = self.causes(event);
        let report = self.run_sync(&causes, targets);
        let any_failed = report.form_error || report.fields.iter().any(|failed| *failed);
        if with_async {
            let values = self.values_untracked();
            let always = self.runs_async_always();
            for (field, failed) in targets.iter().zip(&report.fields) {
                for cause in &causes {
                    if !field.has_async(*cause) {
                        continue;
                    }
                    if *failed && !always {
                        field.cancel_async(*cause);
                    } else {
                        field.start_async_event(*cause, &values);
                    }
                }
            }
            for cause in &causes {
                if !self.has_form_async(*cause) {
                    continue;
                }
                if any_failed && !always {
                    self.cancel_form_async(*cause);
                } else {
                    self.start_form_async_event(*cause, &values);
                }
            }
        }
        any_failed
    }

    fn has_form_async(&self, cause: ValidationCause) -> bool {
        self.runtime
            .with(|runtime| !runtime.validators.asynch[cause.index()].is_empty())
    }

    fn form_job(&self, cause: ValidationCause, values: &H, immediate: bool) -> Option<FormJob> {
        let (rules, delay) = self.runtime.with(|runtime| {
            let rules = runtime.validators.asynch[cause.index()].clone();
            let delay =
                runtime.validators.debounce[cause.index()].unwrap_or(runtime.async_debounce);
            let delay = if immediate { Duration::ZERO } else { delay };
            (rules, delay)
        });
        if rules.is_empty() {
            return None;
        }
        let values = values.clone();
        let job: FormJob = Box::pin(async move {
            if !delay.is_zero() {
                timer(delay).await;
            }
            let mut merged = FormValidationResult::default();
            for rule in rules {
                let found = rule(values.clone()).await;
                if merged.form.is_none() {
                    merged.form = found.form;
                }
                merged.fields.extend(found.fields);
            }
            merged
        });
        Some(job)
    }

    fn begin_form_async(&self, cause: ValidationCause) -> u64 {
        let generation = self.runtime.with(|runtime| {
            runtime.pending[cause.index()] = true;
            runtime.slots[cause.index()].restart()
        });
        self.bump();
        generation
    }

    fn finish_form_async(
        &self,
        cause: ValidationCause,
        generation: u64,
        result: FormValidationResult,
    ) {
        let current = self
            .runtime
            .with(|runtime| runtime.slots[cause.index()].is_current(generation));
        if !current {
            return;
        }
        self.apply_form_result(cause, result);
        self.runtime
            .with(|runtime| runtime.pending[cause.index()] = false);
        self.bump();
    }

    fn cancel_form_async(&self, cause: ValidationCause) {
        self.runtime.with(|runtime| {
            runtime.slots[cause.index()].cancel();
            runtime.pending[cause.index()] = false;
        });
        self.bump();
    }

    fn start_form_async_event(&self, cause: ValidationCause, values: &H) {
        let Some(job) = self.form_job(cause, values, false) else {
            return;
        };
        let generation = self.begin_form_async(cause);
        let form = *self;
        let task = self.spawn_owned(async move {
            let result = job.await;
            form.finish_form_async(cause, generation, result);
        });
        self.runtime
            .with(|runtime| runtime.slots[cause.index()].set_task(task));
    }

    pub(crate) fn fire_form_change(&self) {
        let (listener, delay) = self.runtime.with(|runtime| {
            (
                runtime.listeners.on_change.clone(),
                runtime.listeners.on_change_debounce,
            )
        });
        let Some(listener) = listener else {
            return;
        };
        let values = self.values_untracked();
        if delay.is_zero() {
            listener(&values);
            return;
        }
        let generation = self.runtime.with(|runtime| runtime.listener_slot.restart());
        let form = *self;
        let task = self.spawn_owned(async move {
            timer(delay).await;
            if form
                .runtime
                .with(|runtime| runtime.listener_slot.is_current(generation))
            {
                listener(&values);
            }
        });
        self.runtime
            .with(|runtime| runtime.listener_slot.set_task(task));
    }

    pub(crate) fn fire_form_blur(&self) {
        let (listener, delay) = self.runtime.with(|runtime| {
            (
                runtime.listeners.on_blur.clone(),
                runtime.listeners.on_blur_debounce,
            )
        });
        let Some(listener) = listener else {
            return;
        };
        let values = self.values_untracked();
        if delay.is_zero() {
            listener(&values);
            return;
        }
        let generation = self
            .runtime
            .with(|runtime| runtime.blur_listener_slot.restart());
        let form = *self;
        let task = self.spawn_owned(async move {
            timer(delay).await;
            if form
                .runtime
                .with(|runtime| runtime.blur_listener_slot.is_current(generation))
            {
                listener(&values);
            }
        });
        self.runtime
            .with(|runtime| runtime.blur_listener_slot.set_task(task));
    }

    pub(crate) fn rows_from(&self, prefix: &FieldPath, from: usize) -> Vec<Rc<dyn AnyField<H>>> {
        let depth = prefix.segments().len();
        self.registered()
            .into_iter()
            .filter(|field| {
                field.path().is_some_and(|path| {
                    let segments = path.segments();
                    segments.len() > depth
                        && segments[..depth] == *prefix.segments()
                        && matches!(segments[depth], PathSegment::Index(row) if row >= from)
                })
            })
            .collect()
    }

    pub(crate) fn remap_rows(&self, prefix: &FieldPath, remap: impl Fn(usize) -> Option<usize>) {
        self.entries
            .with(|entries| crate::meta::remap_rows(entries, prefix, &remap));
        let head = format!("{prefix}.");
        self.loose.with(|loose| {
            *loose = std::mem::take(loose)
                .into_iter()
                .filter_map(|(path, errors)| {
                    let Some(rest) = path.strip_prefix(&head) else {
                        return Some((path, errors));
                    };
                    let (row, tail) = rest.split_at(rest.find('.').unwrap_or(rest.len()));
                    let Ok(row) = row.parse::<usize>() else {
                        return Some((path, errors));
                    };
                    remap(row).map(|row| (format!("{head}{row}{tail}"), errors))
                })
                .collect();
        });
    }
}
