use std::any::Any;
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::panic::Location;
use std::rc::Rc;
use std::time::Duration;

use gpui_form_core::FieldPath;
use nsh_core::prelude::*;

use crate::form::Form;
use crate::listeners::FieldListeners;
use crate::meta::{Entry, FieldInfo, FieldMeta, FieldMetaBase, Signals, Slot, ValidationMetaMap};
use crate::validation::{
    AsyncRule, CAUSE_COUNT, ErrorMap, Event, Job, Rule, ValidationCause, ValidationError, boxed,
};

pub(crate) type ReadFn<H, T> = Rc<dyn for<'a> Fn(&'a H) -> Option<&'a T>>;

pub(crate) type WriteFn<H, T> = Rc<dyn for<'a> Fn(&'a mut H) -> Option<&'a mut T>>;

pub(crate) struct Access<H, T> {
    pub get: ReadFn<H, T>,
    pub get_mut: WriteFn<H, T>,
}

impl<H, T> Access<H, T> {
    pub(crate) fn read_opt<'a>(&self, values: &'a H) -> Option<&'a T> {
        (self.get)(values)
    }

    pub(crate) fn write_opt<'a>(&self, values: &'a mut H) -> Option<&'a mut T> {
        (self.get_mut)(values)
    }
}

impl<H, T> Clone for Access<H, T> {
    fn clone(&self) -> Self {
        Self {
            get: self.get.clone(),
            get_mut: self.get_mut.clone(),
        }
    }
}

pub(crate) fn access<H: 'static, T: 'static>(
    get: impl Fn(&H) -> &T + 'static,
    get_mut: impl Fn(&mut H) -> &mut T + 'static,
) -> Access<H, T> {
    access_opt(
        move |values: &H| Some(get(values)),
        move |values: &mut H| Some(get_mut(values)),
    )
}

pub(crate) fn access_opt<H: 'static, T: 'static>(
    get: impl Fn(&H) -> Option<&T> + 'static,
    get_mut: impl Fn(&mut H) -> Option<&mut T> + 'static,
) -> Access<H, T> {
    Access {
        get: Rc::new(get),
        get_mut: Rc::new(get_mut),
    }
}

pub(crate) type Locate = Rc<dyn Fn() -> Option<FieldPath>>;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Part {
    Name(&'static str),
    Row(u64),
}

pub(crate) type Id = Vec<Part>;

pub struct FieldValidators<H, T> {
    pub(crate) sync: [Vec<Rule<H, T>>; CAUSE_COUNT],
    pub(crate) asynch: [Vec<AsyncRule<T>>; CAUSE_COUNT],
    pub(crate) debounce: [Option<Duration>; CAUSE_COUNT],
    pub(crate) listen_change: Vec<String>,
    pub(crate) listen_blur: Vec<String>,
}

impl<H, T> Default for FieldValidators<H, T> {
    fn default() -> Self {
        Self {
            sync: Default::default(),
            asynch: Default::default(),
            debounce: [None; CAUSE_COUNT],
            listen_change: Vec::new(),
            listen_blur: Vec::new(),
        }
    }
}

impl<H: 'static, T: 'static> FieldValidators<H, T> {
    pub fn new() -> Self {
        Self::default()
    }

    fn push_sync(&mut self, cause: ValidationCause, rule: Rule<H, T>) {
        self.sync[cause.index()].push(rule);
    }

    fn push_async<F, Fut>(&mut self, cause: ValidationCause, rule: F)
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        let rule: AsyncRule<T> = Rc::new(move |value| boxed(rule(value)));
        self.asynch[cause.index()].push(rule);
    }

    pub fn rule(mut self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        let rule: Rule<H, T> = Rc::new(rule);
        for cause in [
            ValidationCause::Change,
            ValidationCause::Blur,
            ValidationCause::Submit,
        ] {
            self.push_sync(cause, rule.clone());
        }
        self
    }

    pub fn on_mount(mut self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.push_sync(ValidationCause::Mount, Rc::new(rule));
        self
    }

    pub fn on_change(mut self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.push_sync(ValidationCause::Change, Rc::new(rule));
        self
    }

    pub fn on_blur(mut self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.push_sync(ValidationCause::Blur, Rc::new(rule));
        self
    }

    pub fn on_submit(mut self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.push_sync(ValidationCause::Submit, Rc::new(rule));
        self
    }

    pub fn on_dynamic(mut self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.push_sync(ValidationCause::Dynamic, Rc::new(rule));
        self
    }

    pub fn on_change_async<F, Fut>(mut self, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.push_async(ValidationCause::Change, rule);
        self
    }

    pub fn on_change_async_debounce(mut self, delay: Duration) -> Self {
        self.debounce[ValidationCause::Change.index()] = Some(delay);
        self
    }

    pub fn async_rule<F, Fut>(self, delay: Duration, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.on_change_async(rule).on_change_async_debounce(delay)
    }

    pub fn on_blur_async<F, Fut>(mut self, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.push_async(ValidationCause::Blur, rule);
        self
    }

    pub fn on_blur_async_debounce(mut self, delay: Duration) -> Self {
        self.debounce[ValidationCause::Blur.index()] = Some(delay);
        self
    }

    pub fn on_submit_async<F, Fut>(mut self, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.push_async(ValidationCause::Submit, rule);
        self
    }

    pub fn on_dynamic_async<F, Fut>(mut self, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.push_async(ValidationCause::Dynamic, rule);
        self
    }

    pub fn on_dynamic_async_debounce(mut self, delay: Duration) -> Self {
        self.debounce[ValidationCause::Dynamic.index()] = Some(delay);
        self
    }

    pub fn on_change_schema(mut self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.push_sync(ValidationCause::Change, schema_rule(schema));
        self
    }

    pub fn on_blur_schema(mut self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.push_sync(ValidationCause::Blur, schema_rule(schema));
        self
    }

    pub fn on_submit_schema(mut self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.push_sync(ValidationCause::Submit, schema_rule(schema));
        self
    }

    pub fn on_mount_schema(mut self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.push_sync(ValidationCause::Mount, schema_rule(schema));
        self
    }

    pub fn on_dynamic_schema(mut self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.push_sync(ValidationCause::Dynamic, schema_rule(schema));
        self
    }

    pub fn on_change_async_schema<S: crate::AsyncSchema<T> + 'static>(mut self, schema: S) -> Self {
        self.push_async(ValidationCause::Change, schema_job(schema));
        self
    }

    pub fn on_blur_async_schema<S: crate::AsyncSchema<T> + 'static>(mut self, schema: S) -> Self {
        self.push_async(ValidationCause::Blur, schema_job(schema));
        self
    }

    pub fn on_submit_async_schema<S: crate::AsyncSchema<T> + 'static>(mut self, schema: S) -> Self {
        self.push_async(ValidationCause::Submit, schema_job(schema));
        self
    }

    pub fn on_dynamic_async_schema<S: crate::AsyncSchema<T> + 'static>(
        mut self,
        schema: S,
    ) -> Self {
        self.push_async(ValidationCause::Dynamic, schema_job(schema));
        self
    }

    pub fn on_change_listen_to(mut self, paths: &[&str]) -> Self {
        self.listen_change
            .extend(paths.iter().map(|path| path.to_string()));
        self
    }

    pub fn on_blur_listen_to(mut self, paths: &[&str]) -> Self {
        self.listen_blur
            .extend(paths.iter().map(|path| path.to_string()));
        self
    }

    pub(crate) fn merged(mut self, other: Self) -> Self {
        for (mine, theirs) in self.sync.iter_mut().zip(other.sync) {
            mine.extend(theirs);
        }
        for (mine, theirs) in self.asynch.iter_mut().zip(other.asynch) {
            mine.extend(theirs);
        }
        for (mine, theirs) in self.debounce.iter_mut().zip(other.debounce) {
            if theirs.is_some() {
                *mine = theirs;
            }
        }
        self.listen_change.extend(other.listen_change);
        self.listen_blur.extend(other.listen_blur);
        self
    }
}

fn schema_rule<H: 'static, T: 'static>(schema: impl crate::Schema<T> + 'static) -> Rule<H, T> {
    let schema: Rc<dyn crate::Schema<T>> = Rc::new(schema);
    Rc::new(move |value: &T, _: &H| crate::schema::first_message(schema.as_ref(), value))
}

fn schema_job<T: 'static, S: crate::AsyncSchema<T> + 'static>(
    schema: S,
) -> impl Fn(T) -> Job + 'static {
    move |value| {
        let found = schema.check(value);
        Box::pin(async move { found.await.into_iter().next().map(|issue| issue.message) })
    }
}

pub(crate) type Shape<T> = fn(&T) -> usize;

pub(crate) struct Record<H, T> {
    id: Id,
    pub(crate) access: Access<H, T>,
    pub(crate) locate: Locate,
    pub(crate) shape: Cell<Option<Shape<T>>>,
    last: RefCell<Option<T>>,
    last_path: RefCell<Option<FieldPath>>,
    last_len: Cell<Option<usize>>,
    layers: RefCell<Vec<Rc<Layer<H, T>>>>,
    slots: RefCell<[Slot; CAUSE_COUNT]>,
    focus: RefCell<Vec<FocusTarget>>,
}

struct FocusTarget {
    retired: Rc<Cell<bool>>,
    focus: Rc<dyn Fn() -> bool>,
}

struct Layer<H, T> {
    site: &'static Location<'static>,
    retired: Rc<Cell<bool>>,
    validators: RefCell<FieldValidators<H, T>>,
    listeners: RefCell<FieldListeners<T>>,
    change_listener: RefCell<Slot>,
    blur_listener: RefCell<Slot>,
}

impl<H, T> Record<H, T> {
    pub(crate) fn new(id: Id, access: Access<H, T>, locate: Locate) -> Self {
        Self {
            id,
            access,
            locate,
            shape: Cell::new(None),
            last: RefCell::new(None),
            last_path: RefCell::new(None),
            last_len: Cell::new(None),
            layers: RefCell::new(Vec::new()),
            slots: RefCell::new(Default::default()),
            focus: RefCell::new(Vec::new()),
        }
    }

    fn layers(&self) -> Vec<Rc<Layer<H, T>>> {
        let mut layers = self.layers.borrow_mut();
        let live: Vec<&Location> = layers
            .iter()
            .filter(|layer| !layer.retired.get())
            .map(|layer| layer.site)
            .collect();
        layers.retain(|layer| !layer.retired.get() || !live.contains(&layer.site));
        layers.clone()
    }

    fn sync_rules(&self, cause: ValidationCause) -> Vec<Rule<H, T>> {
        self.layers()
            .iter()
            .flat_map(|layer| layer.validators.borrow().sync[cause.index()].clone())
            .collect()
    }

    fn async_rules(&self, cause: ValidationCause) -> Vec<AsyncRule<T>> {
        self.layers()
            .iter()
            .flat_map(|layer| layer.validators.borrow().asynch[cause.index()].clone())
            .collect()
    }

    fn debounce(&self, cause: ValidationCause) -> Option<Duration> {
        self.layers()
            .iter()
            .rev()
            .find_map(|layer| layer.validators.borrow().debounce[cause.index()])
    }
}

struct Inner<H, T> {
    record: Rc<Record<H, T>>,
    site: &'static Location<'static>,
    layer: RefCell<Option<Rc<Layer<H, T>>>>,
}

pub struct Field<H: 'static, T: 'static> {
    pub(crate) form: Form<H>,
    inner: Stored<Rc<Inner<H, T>>>,
}

impl<H, T> Clone for Field<H, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H, T> Copy for Field<H, T> {}

pub(crate) trait AnyField<H: 'static> {
    fn key(&self) -> usize;
    fn id(&self) -> Id;
    fn record_any(&self) -> Rc<dyn Any>;
    fn path(&self) -> Option<FieldPath>;
    fn entry(&self) -> Entry;
    fn value_any(&self) -> Box<dyn std::any::Any>;
    fn publish(&self);
    fn sync(&self, causes: &[ValidationCause], values: &H) -> bool;
    fn has_async(&self, cause: ValidationCause) -> bool;
    fn submit_job(&self, cause: ValidationCause, values: &H) -> Option<Job>;
    fn begin_async(&self, cause: ValidationCause) -> u64;
    fn finish_async(
        &self,
        cause: ValidationCause,
        generation: u64,
        answer: Option<ValidationError>,
    );
    fn cancel_async(&self, cause: ValidationCause);
    fn start_async_event(&self, cause: ValidationCause, values: &H);
    fn listens_to(&self, cause: ValidationCause, source: &str) -> bool;
    fn invalid(&self) -> bool;
    fn focus(&self) -> bool;
    fn set_from_form(&self, cause: ValidationCause, message: Option<ValidationError>);
    fn set_from_group(&self, cause: ValidationCause, message: Option<ValidationError>);
    fn set_server(&self, message: ValidationError);
    fn mark_touched(&self);
    fn mark_blurred(&self);
    fn snapshot(&self) -> FieldMeta;
    fn fire_submit(&self);
    fn reset_value(&self);
    fn cancel_all(&self);
    fn validation(&self) -> ValidationMetaMap;
    fn meta_base(&self) -> FieldMetaBase;
}

impl<H: Clone + PartialEq + 'static, T: Clone + PartialEq + 'static> Field<H, T> {
    pub(crate) fn handle(
        form: Form<H>,
        record: Rc<Record<H, T>>,
        site: &'static Location<'static>,
    ) -> Self {
        let inner = Rc::new(Inner {
            record,
            site,
            layer: RefCell::new(None),
        });
        Self {
            form,
            inner: stored(inner),
        }
    }

    pub(crate) fn record(&self) -> Rc<Record<H, T>> {
        self.inner.with(|inner| inner.record.clone())
    }

    fn layer(&self) -> Rc<Layer<H, T>> {
        let inner = self.inner.get();
        if let Some(layer) = inner.layer.borrow().clone() {
            return layer;
        }
        let layer = Rc::new(Layer {
            site: inner.site,
            retired: Rc::new(Cell::new(false)),
            validators: RefCell::new(FieldValidators::default()),
            listeners: RefCell::new(FieldListeners::default()),
            change_listener: RefCell::new(Slot::default()),
            blur_listener: RefCell::new(Slot::default()),
        });
        let retired = layer.retired.clone();
        cleanup(move || retired.set(true));
        inner.record.layers.borrow_mut().push(layer.clone());
        *inner.layer.borrow_mut() = Some(layer.clone());
        layer
    }

    fn as_dyn(&self) -> Rc<dyn AnyField<H>> {
        Rc::new(*self)
    }

    fn sig(&self) -> Option<Signals> {
        self.try_path().map(|path| self.form.signals_for(&path))
    }

    pub fn path(&self) -> FieldPath {
        self.form.flags.moved.get();
        self.try_path()
            .or_else(|| self.record().last_path.borrow().clone())
            .expect("a field is published when it is registered")
    }

    pub(crate) fn try_path(&self) -> Option<FieldPath> {
        (self.record().locate)()
    }

    pub fn value(&self) -> T {
        if let Some(sig) = self.sig() {
            sig.value.get();
        }
        self.value_untracked()
    }

    pub fn value_untracked(&self) -> T {
        self.current_value()
            .or_else(|| self.record().last.borrow().clone())
            .expect("a field is published when it is registered")
    }

    fn current_value(&self) -> Option<T> {
        let record = self.record();
        self.form
            .state
            .with(|state| record.access.read_opt(state.current()).cloned())
    }

    pub fn get_value(&self) -> T {
        self.value()
    }

    pub(crate) fn len_with(&self, len: impl FnOnce(&T) -> usize) -> usize {
        let record = self.record();
        self.form
            .state
            .with(|state| record.access.read_opt(state.current()).map_or(0, len))
    }

    pub(crate) fn track_shape(&self) {
        if let Some(sig) = self.sig() {
            sig.shape.get();
        }
    }

    pub(crate) fn bump_shape(&self) {
        if let Some(sig) = self.sig() {
            sig.shape.update(|shape| *shape = shape.wrapping_add(1));
        }
    }

    pub(crate) fn write_value(&self, change: impl FnOnce(&mut T)) {
        let record = self.record();
        self.form.state.with(|state| {
            if let Some(slot) = record.access.write_opt(state.current_mut()) {
                change(slot);
            }
        });
    }

    pub(crate) fn update_value(&self, change: impl FnOnce(&mut T)) {
        self.write_value(change);
        self.form.bump();
        AnyField::publish(self);
    }

    pub fn set_value(&self, value: T) {
        self.update_value(|slot| *slot = value);
        self.changed(Vec::new());
    }

    pub fn handle_change(&self, value: T) {
        self.set_value(value);
    }

    pub fn set(&self, value: T) {
        if self.value_untracked() == value {
            return;
        }
        self.set_value(value);
    }

    pub(crate) fn changed(&self, extra: Vec<Rc<dyn AnyField<H>>>) {
        self.with_entry(|entry| {
            entry.touched = true;
            entry.dirty = true;
            entry.own.set(ValidationCause::Mount, None);
            entry.from_form.set(ValidationCause::Mount, None);
            entry.from_group.set(ValidationCause::Mount, None);
        });
        self.fire_change_listeners();
        self.form.fire_form_change();
        let targets = self.targets(ValidationCause::Change, extra);
        self.form.run_event(Event::Change, &targets, true);
        if let Some(path) = self.try_path() {
            self.form.group_event(&path, Event::Change);
        }
    }

    pub fn blur(&self) {
        self.handle_blur();
    }

    pub fn handle_blur(&self) {
        if self.try_path().is_none() {
            return;
        }
        self.with_entry(|entry| {
            entry.touched = true;
            entry.blurred = true;
        });
        let targets = self.targets(ValidationCause::Blur, Vec::new());
        self.form.run_event(Event::Blur, &targets, true);
        if let Some(path) = self.try_path() {
            self.form.group_event(&path, Event::Blur);
        }
        self.fire_blur_listeners();
        self.form.fire_form_blur();
    }

    pub fn mount(&self) {
        let targets = vec![self.as_dyn()];
        self.form.run_event(Event::Mount, &targets, false);
        self.mount_listeners();
    }

    pub fn validate(&self, cause: ValidationCause) -> Vec<ValidationError> {
        if cause != ValidationCause::Mount && !self.is_touched_untracked() {
            return Vec::new();
        }
        let targets = self.targets(cause, Vec::new());
        self.form.run_event(Event::of_cause(cause), &targets, true);
        self.messages()
    }

    pub fn validators(self, validators: FieldValidators<H, T>) -> Self {
        let mounts = !validators.sync[ValidationCause::Mount.index()].is_empty();
        let field = self.edit(|mine| mine.merged(validators));
        if mounts {
            field.check_mount_rules();
        }
        field
    }

    pub fn listeners(self, listeners: FieldListeners<T>) -> Self {
        let mounted = listeners.on_mount.clone();
        {
            let layer = self.layer();
            let mut current = layer.listeners.borrow_mut();
            if listeners.on_change.is_some() {
                current.on_change = listeners.on_change;
            }
            if listeners.on_blur.is_some() {
                current.on_blur = listeners.on_blur;
            }
            if listeners.on_mount.is_some() {
                current.on_mount = listeners.on_mount;
            }
            if listeners.on_submit.is_some() {
                current.on_submit = listeners.on_submit;
            }
            if listeners.on_change_debounce > Duration::ZERO {
                current.on_change_debounce = listeners.on_change_debounce;
            }
            if listeners.on_blur_debounce > Duration::ZERO {
                current.on_blur_debounce = listeners.on_blur_debounce;
            }
        }
        if let Some(listener) = mounted {
            listener(&self.value_untracked());
        }
        self
    }

    fn mount_listeners(&self) {
        for layer in self.record().layers() {
            let listener = layer.listeners.borrow().on_mount.clone();
            if let Some(listener) = listener {
                listener(&self.value_untracked());
            }
        }
    }

    fn edit(self, change: impl FnOnce(FieldValidators<H, T>) -> FieldValidators<H, T>) -> Self {
        let layer = self.layer();
        let current = std::mem::take(&mut *layer.validators.borrow_mut());
        *layer.validators.borrow_mut() = change(current);
        self
    }

    pub fn rule(self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.edit(|v| v.rule(rule))
    }

    pub fn async_rule<Fut>(self, debounce: Duration, rule: impl Fn(T) -> Fut + 'static) -> Self
    where
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.edit(|v| v.async_rule(debounce, rule))
    }

    pub fn on_mount(self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        let field = self.edit(|v| v.on_mount(rule));
        field.check_mount_rules();
        field
    }

    fn check_mount_rules(&self) {
        let values = self.form.values_untracked();
        self.sync_causes(&[ValidationCause::Mount], &values);
    }

    pub fn on_change(self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.edit(|v| v.on_change(rule))
    }

    pub fn on_blur(self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.edit(|v| v.on_blur(rule))
    }

    pub fn on_submit(self, rule: impl Fn(&T, &H) -> Option<String> + 'static) -> Self {
        self.edit(|v| v.on_submit(rule))
    }

    pub fn on_change_async<F, Fut>(self, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.edit(|v| v.on_change_async(rule))
    }

    pub fn on_change_async_debounce(self, delay: Duration) -> Self {
        self.edit(|v| v.on_change_async_debounce(delay))
    }

    pub fn on_blur_async<F, Fut>(self, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.edit(|v| v.on_blur_async(rule))
    }

    pub fn on_blur_async_debounce(self, delay: Duration) -> Self {
        self.edit(|v| v.on_blur_async_debounce(delay))
    }

    pub fn on_submit_async<F, Fut>(self, rule: F) -> Self
    where
        F: Fn(T) -> Fut + 'static,
        Fut: Future<Output = Option<ValidationError>> + 'static,
    {
        self.edit(|v| v.on_submit_async(rule))
    }

    pub fn on_change_schema(self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.edit(|v| v.on_change_schema(schema))
    }

    pub fn on_blur_schema(self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.edit(|v| v.on_blur_schema(schema))
    }

    pub fn on_submit_schema(self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.edit(|v| v.on_submit_schema(schema))
    }

    pub fn on_mount_schema(self, schema: impl crate::Schema<T> + 'static) -> Self {
        let field = self.edit(|v| v.on_mount_schema(schema));
        field.check_mount_rules();
        field
    }

    pub fn on_dynamic_schema(self, schema: impl crate::Schema<T> + 'static) -> Self {
        self.edit(|v| v.on_dynamic_schema(schema))
    }

    pub fn on_change_async_schema(self, schema: impl crate::AsyncSchema<T> + 'static) -> Self {
        self.edit(|v| v.on_change_async_schema(schema))
    }

    pub fn on_blur_async_schema(self, schema: impl crate::AsyncSchema<T> + 'static) -> Self {
        self.edit(|v| v.on_blur_async_schema(schema))
    }

    pub fn on_submit_async_schema(self, schema: impl crate::AsyncSchema<T> + 'static) -> Self {
        self.edit(|v| v.on_submit_async_schema(schema))
    }

    pub fn on_dynamic_async_schema(self, schema: impl crate::AsyncSchema<T> + 'static) -> Self {
        self.edit(|v| v.on_dynamic_async_schema(schema))
    }

    pub fn parse_value_with_schema(
        &self,
        schema: &dyn crate::Schema<T>,
    ) -> Result<T, Vec<crate::SchemaIssue>> {
        let value = self.value_untracked();
        let issues = schema.check(&value);
        self.apply_issues(&issues);
        if issues.is_empty() {
            Ok(value)
        } else {
            Err(issues)
        }
    }

    pub async fn parse_value_with_schema_async<S: crate::AsyncSchema<T>>(
        &self,
        schema: &S,
    ) -> Result<T, Vec<crate::SchemaIssue>> {
        let value = self.value_untracked();
        let issues = schema.check(value.clone()).await;
        self.apply_issues(&issues);
        if issues.is_empty() {
            Ok(value)
        } else {
            Err(issues)
        }
    }

    fn apply_issues(&self, issues: &[crate::SchemaIssue]) {
        let message = issues.first().map(|issue| issue.message.clone());
        self.with_entry(|entry| entry.own.set(ValidationCause::Submit, message));
    }

    pub fn on_change_listen_to(self, paths: &[&str]) -> Self {
        self.edit(|v| v.on_change_listen_to(paths))
    }

    pub fn on_blur_listen_to(self, paths: &[&str]) -> Self {
        self.edit(|v| v.on_blur_listen_to(paths))
    }

    pub fn is_touched(&self) -> bool {
        self.sig().is_some_and(|sig| sig.touched.get())
    }

    fn is_touched_untracked(&self) -> bool {
        self.read_entry().touched
    }

    pub fn is_blurred(&self) -> bool {
        self.sig().is_some_and(|sig| sig.blurred.get())
    }

    pub fn was_changed(&self) -> bool {
        self.sig().is_some_and(|sig| sig.dirty.get())
    }

    pub fn is_pristine(&self) -> bool {
        !self.was_changed()
    }

    pub fn is_default_value(&self) -> bool {
        self.sig().is_none_or(|sig| sig.default.get())
    }

    pub fn is_valid(&self) -> bool {
        self.sig().is_none_or(|sig| sig.effective.get().is_empty())
    }

    pub fn error_map(&self) -> ErrorMap {
        self.sig()
            .map(|sig| sig.effective.get())
            .unwrap_or_default()
    }

    pub fn errors(&self) -> Vec<ValidationError> {
        self.error_map().messages()
    }

    pub fn meta(&self) -> FieldMeta {
        self.snapshot_meta()
    }

    pub fn select<R: PartialEq + 'static>(
        &self,
        pick: impl Fn(&FieldMeta) -> R + 'static,
    ) -> Memo<R> {
        let field = *self;
        computed(move || pick(&field.meta()))
    }

    pub fn error(&self) -> Option<String> {
        let sig = self.sig()?;
        let effective = sig.effective.get();
        if self.form.submitted.get() || sig.blurred.get() {
            effective.first()
        } else {
            effective
                .get(ValidationCause::Server)
                .or(effective.get(ValidationCause::Mount))
                .map(str::to_owned)
        }
    }

    pub fn touched(&self) -> bool {
        self.is_blurred()
    }

    pub fn dirty(&self) -> bool {
        self.sig().is_some_and(|sig| !sig.default.get())
    }

    pub fn is_validating(&self) -> bool {
        self.sig().is_some_and(|sig| sig.validating.get())
    }

    pub fn set_error_map(&self, map: ErrorMap) {
        self.with_entry(|entry| entry.own = map);
    }

    pub fn set_meta(&self, change: impl FnOnce(&mut FieldMeta)) {
        let mut meta = self.meta();
        change(&mut meta);
        self.with_entry(|entry| {
            entry.touched = meta.is_touched;
            entry.blurred = meta.is_blurred;
            entry.dirty = meta.was_changed;
            entry.own = meta.error_map;
        });
    }

    pub fn delete_value(&self)
    where
        T: Default,
    {
        self.update_value(|slot| *slot = T::default());
        self.reset_meta();
    }

    pub fn update(&self, validators: FieldValidators<H, T>, listeners: FieldListeners<T>) {
        let layer = self.layer();
        *layer.validators.borrow_mut() = validators;
        *layer.listeners.borrow_mut() = listeners;
        *self.record().layers.borrow_mut() = vec![layer];
    }

    pub fn changed_value(&self) -> Option<T> {
        if self.is_default_value() {
            None
        } else {
            Some(self.value())
        }
    }

    pub fn get_info(&self) -> FieldInfo {
        FieldInfo {
            path: self.path(),
            registered: self.is_registered(),
            validation: self.validation_meta_map(),
        }
    }

    fn is_registered(&self) -> bool {
        let key = self.key();
        self.form
            .registered()
            .iter()
            .any(|field| field.key() == key)
    }

    pub fn validation_meta_map(&self) -> ValidationMetaMap {
        if let Some(sig) = self.sig() {
            sig.validating.get();
        }
        ValidationMetaMap::from_pending(self.read_entry().pending)
    }

    pub fn get_linked_fields(&self, cause: ValidationCause) -> Vec<FieldPath> {
        let Some(source) = self.try_path().map(|path| path.to_string()) else {
            return Vec::new();
        };
        self.form
            .registered()
            .into_iter()
            .filter(|field| field.listens_to(cause, &source))
            .filter_map(|field| field.path())
            .collect()
    }

    pub fn meta_base(&self) -> FieldMetaBase {
        let effective = match self.sig() {
            Some(sig) => {
                sig.effective.get();
                sig.touched.get();
                sig.blurred.get();
                sig.dirty.get();
                self.read_entry()
            }
            None => self.read_entry(),
        };
        FieldMetaBase {
            is_touched: effective.touched,
            is_blurred: effective.blurred,
            is_dirty: effective.dirty,
            own_errors: effective.own.clone(),
            form_errors: effective.from_form.over(&effective.from_group),
            validation: ValidationMetaMap::from_pending(effective.pending),
        }
    }

    pub fn focus(&self) {
        self.focus_control();
    }

    fn focus_control(&self) -> bool {
        let targets: Vec<Rc<dyn Fn() -> bool>> = self
            .record()
            .focus
            .borrow()
            .iter()
            .filter(|target| !target.retired.get())
            .map(|target| target.focus.clone())
            .collect();
        targets.iter().any(|focus| focus())
    }

    pub(crate) fn on_focus_request(&self, focus: impl Fn() -> bool + 'static) {
        let retired = Rc::new(Cell::new(false));
        let mark = retired.clone();
        cleanup(move || mark.set(true));
        let record = self.record();
        let mut targets = record.focus.borrow_mut();
        targets.retain(|target| !target.retired.get());
        targets.push(FocusTarget {
            retired,
            focus: Rc::new(focus),
        });
    }

    fn targets(
        &self,
        cause: ValidationCause,
        extra: Vec<Rc<dyn AnyField<H>>>,
    ) -> Vec<Rc<dyn AnyField<H>>> {
        let key = self.key();
        let source = self.try_path().map(|path| path.to_string());
        let mut out: Vec<Rc<dyn AnyField<H>>> = Vec::new();
        for field in self.form.registered() {
            let linked = source
                .as_deref()
                .is_some_and(|source| field.listens_to(cause, source));
            if (field.key() == key || linked) && !out.iter().any(|seen| seen.key() == field.key()) {
                out.push(field);
            }
        }
        if !out.iter().any(|seen| seen.key() == key) {
            out.push(self.as_dyn());
        }
        for field in extra {
            if !out.iter().any(|seen| seen.key() == field.key()) {
                out.push(field);
            }
        }
        out
    }

    pub(crate) fn read_entry(&self) -> Entry {
        match self.try_path() {
            Some(path) => self.form.entries.with(|entries| {
                entries
                    .get(&path)
                    .map(|node| node.entry.clone())
                    .unwrap_or_default()
            }),
            None => Entry::default(),
        }
    }

    fn with_entry(&self, change: impl FnOnce(&mut Entry)) {
        if let Some(path) = self.try_path() {
            self.form.signals_for(&path);
            self.form.entries.with(|entries| {
                if let Some(node) = entries.get_mut(&path) {
                    change(&mut node.entry);
                }
            });
            self.form.bump();
        }
    }

    fn reset_meta(&self) {
        self.cancel_all();
        self.with_entry(|entry| *entry = Entry::default());
    }

    fn messages(&self) -> Vec<ValidationError> {
        self.read_entry().effective().messages()
    }

    fn snapshot_meta(&self) -> FieldMeta {
        match self.sig() {
            Some(sig) => FieldMeta {
                is_touched: sig.touched.get(),
                is_blurred: sig.blurred.get(),
                was_changed: sig.dirty.get(),
                is_default_value: sig.default.get(),
                is_validating: sig.validating.get(),
                error_map: sig.effective.get(),
            },
            None => FieldMeta {
                is_touched: false,
                is_blurred: false,
                was_changed: false,
                is_default_value: true,
                is_validating: false,
                error_map: ErrorMap::default(),
            },
        }
    }

    fn fire_change_listeners(&self) {
        for layer in self.record().layers() {
            let (listener, delay) = {
                let listeners = layer.listeners.borrow();
                (listeners.on_change.clone(), listeners.on_change_debounce)
            };
            let Some(listener) = listener else {
                continue;
            };
            let value = self.value_untracked();
            if delay.is_zero() {
                listener(&value);
                continue;
            }
            let generation = layer.change_listener.borrow_mut().restart();
            let timed = layer.clone();
            let task = self.form.spawn_owned(async move {
                timer(delay).await;
                if timed.change_listener.borrow().is_current(generation) {
                    listener(&value);
                }
            });
            layer.change_listener.borrow_mut().set_task(task);
        }
    }

    fn fire_blur_listeners(&self) {
        for layer in self.record().layers() {
            let (listener, delay) = {
                let listeners = layer.listeners.borrow();
                (listeners.on_blur.clone(), listeners.on_blur_debounce)
            };
            let Some(listener) = listener else {
                continue;
            };
            let value = self.value_untracked();
            if delay.is_zero() {
                listener(&value);
                continue;
            }
            let generation = layer.blur_listener.borrow_mut().restart();
            let timed = layer.clone();
            let task = self.form.spawn_owned(async move {
                timer(delay).await;
                if timed.blur_listener.borrow().is_current(generation) {
                    listener(&value);
                }
            });
            layer.blur_listener.borrow_mut().set_task(task);
        }
    }

    fn sync_causes(&self, causes: &[ValidationCause], values: &H) -> bool {
        let record = self.record();
        let Some(value) = record.access.read_opt(values).cloned() else {
            return false;
        };
        let mut messages = Vec::with_capacity(causes.len());
        for cause in causes {
            let rules = record.sync_rules(*cause);
            let message = rules.iter().find_map(|rule| rule(&value, values));
            messages.push((*cause, message));
        }
        let mut failed = false;
        self.with_entry(|entry| {
            for (cause, message) in messages {
                entry.own.set(cause, message);
            }
            let effective = entry.effective();
            failed = causes.iter().any(|cause| effective.get(*cause).is_some());
        });
        failed
    }

    fn async_debounce(&self, cause: ValidationCause) -> Duration {
        self.record()
            .debounce(cause)
            .unwrap_or_else(|| self.form.async_debounce_default())
    }

    fn job_for(&self, cause: ValidationCause, values: &H, delay: Duration) -> Option<Job> {
        let record = self.record();
        let rules = record.async_rules(cause);
        if rules.is_empty() {
            return None;
        }
        let value = record.access.read_opt(values)?.clone();
        let job: Job = Box::pin(async move {
            if !delay.is_zero() {
                timer(delay).await;
            }
            for rule in rules {
                if let Some(message) = rule(value.clone()).await {
                    return Some(message);
                }
            }
            None
        });
        Some(job)
    }

    fn start_async(&self, cause: ValidationCause, values: &H) {
        let Some(job) = self.job_for(cause, values, self.async_debounce(cause)) else {
            return;
        };
        let generation = self.begin_async(cause);
        let field = *self;
        let task = self.form.spawn_owned(async move {
            let answer = job.await;
            field.finish_async(cause, generation, answer);
        });
        self.record().slots.borrow_mut()[cause.index()].set_task(task);
    }
}

impl<H: Clone + PartialEq + 'static, T: Clone + PartialEq + 'static> AnyField<H> for Field<H, T> {
    fn key(&self) -> usize {
        Rc::as_ptr(&self.record()) as usize
    }

    fn id(&self) -> Id {
        self.record().id.clone()
    }

    fn record_any(&self) -> Rc<dyn Any> {
        self.record()
    }

    fn path(&self) -> Option<FieldPath> {
        self.try_path()
    }

    fn entry(&self) -> Entry {
        self.read_entry()
    }

    fn value_any(&self) -> Box<dyn std::any::Any> {
        Box::new(self.value())
    }

    fn publish(&self) {
        let Some(path) = self.try_path() else {
            return;
        };
        let sig = self.form.signals_for(&path);
        let record = self.record();
        let published = self.form.state.with(|state| {
            let current = record.access.read_opt(state.current())?;
            let default = record
                .access
                .read_opt(state.baseline())
                .is_some_and(|baseline| baseline == current);
            Some((
                current.clone(),
                default,
                record.shape.get().map(|shape| shape(current)),
            ))
        });
        let Some((value, default, len)) = published else {
            return;
        };
        let previous_path = record.last_path.replace(Some(path.clone()));
        if previous_path.is_some_and(|previous| previous != path) {
            self.form
                .flags
                .moved
                .update(|tick| *tick = tick.wrapping_add(1));
        }
        let changed = record.last.borrow().as_ref() != Some(&value);
        if changed {
            *record.last.borrow_mut() = Some(value);
            sig.value.update(|tick| *tick = tick.wrapping_add(1));
        }
        sig.default.set(default);
        if let Some(len) = len {
            let previous = record.last_len.replace(Some(len));
            if previous.is_some_and(|previous| previous != len) {
                sig.shape.update(|shape| *shape = shape.wrapping_add(1));
            }
        }
    }

    fn sync(&self, causes: &[ValidationCause], values: &H) -> bool {
        self.sync_causes(causes, values)
    }

    fn has_async(&self, cause: ValidationCause) -> bool {
        !self.record().async_rules(cause).is_empty()
    }

    fn submit_job(&self, cause: ValidationCause, values: &H) -> Option<Job> {
        self.job_for(cause, values, Duration::ZERO)
    }

    fn begin_async(&self, cause: ValidationCause) -> u64 {
        let generation = self.record().slots.borrow_mut()[cause.index()].restart();
        self.with_entry(|entry| entry.pending[cause.index()] = true);
        generation
    }

    fn finish_async(
        &self,
        cause: ValidationCause,
        generation: u64,
        answer: Option<ValidationError>,
    ) {
        if !self.record().slots.borrow()[cause.index()].is_current(generation) {
            return;
        }
        self.with_entry(|entry| {
            entry.own.set(cause, answer);
            entry.pending[cause.index()] = false;
        });
    }

    fn cancel_async(&self, cause: ValidationCause) {
        self.record().slots.borrow_mut()[cause.index()].cancel();
        self.with_entry(|entry| entry.pending[cause.index()] = false);
    }

    fn start_async_event(&self, cause: ValidationCause, values: &H) {
        self.start_async(cause, values);
    }

    fn listens_to(&self, cause: ValidationCause, source: &str) -> bool {
        self.record().layers().iter().any(|layer| {
            let validators = layer.validators.borrow();
            let paths = match cause {
                ValidationCause::Change => &validators.listen_change,
                ValidationCause::Blur => &validators.listen_blur,
                _ => return false,
            };
            paths.iter().any(|path| path == source)
        })
    }

    fn invalid(&self) -> bool {
        !self.read_entry().effective().is_empty()
    }

    fn focus(&self) -> bool {
        self.focus_control()
    }

    fn set_from_form(&self, cause: ValidationCause, message: Option<ValidationError>) {
        self.with_entry(|entry| entry.from_form.set(cause, message));
    }

    fn set_from_group(&self, cause: ValidationCause, message: Option<ValidationError>) {
        self.with_entry(|entry| entry.from_group.set(cause, message));
    }

    fn set_server(&self, message: ValidationError) {
        self.with_entry(|entry| entry.own.set(ValidationCause::Server, Some(message)));
    }

    fn mark_touched(&self) {
        self.with_entry(|entry| entry.touched = true);
    }

    fn mark_blurred(&self) {
        self.with_entry(|entry| entry.blurred = true);
    }

    fn snapshot(&self) -> FieldMeta {
        self.snapshot_meta()
    }

    fn fire_submit(&self) {
        let Some(value) = self.current_value() else {
            return;
        };
        for layer in self.record().layers() {
            let listener = layer.listeners.borrow().on_submit.clone();
            if let Some(listener) = listener {
                listener(&value);
            }
        }
    }

    fn reset_value(&self) {
        let record = self.record();
        self.form.state.with(|state| {
            let baseline = record.access.read_opt(state.baseline()).cloned();
            if let (Some(baseline), Some(slot)) =
                (baseline, record.access.write_opt(state.current_mut()))
            {
                *slot = baseline;
            }
        });
        self.reset_meta();
        self.form.bump();
    }

    fn validation(&self) -> ValidationMetaMap {
        self.validation_meta_map()
    }

    fn meta_base(&self) -> FieldMetaBase {
        Field::meta_base(self)
    }

    fn cancel_all(&self) {
        let record = self.record();
        for slot in record.slots.borrow_mut().iter_mut() {
            slot.cancel();
        }
        for layer in record.layers() {
            layer.change_listener.borrow_mut().cancel();
            layer.blur_listener.borrow_mut().cancel();
        }
    }
}
