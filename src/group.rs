use std::cell::{Cell, RefCell};
use std::future::Future;
use std::panic::Location;
use std::pin::Pin;
use std::rc::Rc;

use gpui_form_core::FieldPath;
use nsh_core::prelude::*;

use crate::array::FieldArray;
use crate::field::{AnyField, Field, Locate, Part, access_opt};
use crate::form::{FormValidators, SubmitResult, focus_first_invalid, normalized};
use crate::meta::Slot;
use crate::validation::{CAUSE_COUNT, ErrorMap, Event, FormValidationResult, ValidationCause};

pub struct FieldGroup<H: 'static, G: 'static> {
    field: Field<H, G>,
}

impl<H: 'static, G: 'static> Clone for FieldGroup<H, G> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H: 'static, G: 'static> Copy for FieldGroup<H, G> {}

impl<H: Clone + PartialEq + 'static, G: Clone + PartialEq + 'static> FieldGroup<H, G> {
    pub(crate) fn new(field: Field<H, G>) -> Self {
        Self { field }
    }

    pub fn as_field(&self) -> Field<H, G> {
        self.field
    }

    pub fn path(&self) -> FieldPath {
        self.field.path()
    }

    pub fn value(&self) -> G {
        self.field.value()
    }

    pub fn set_value(&self, value: G) {
        self.field.set_value(value);
    }

    #[track_caller]
    pub fn field<T, Get, GetMut>(
        &self,
        path: &[&'static str],
        get: Get,
        get_mut: GetMut,
    ) -> Field<H, T>
    where
        T: Clone + PartialEq + 'static,
        Get: Fn(&G) -> &T + 'static,
        GetMut: Fn(&mut G) -> &mut T + 'static,
    {
        let record = self.field.record();
        let read = record.access.get.clone();
        let write = record.access.get_mut.clone();
        let access = access_opt(
            move |values: &H| read(values).map(&get),
            move |values: &mut H| write(values).map(&get_mut),
        );
        let base = record.locate.clone();
        let names = path.to_vec();
        let locate: Locate = Rc::new(move || {
            base().map(|base| names.iter().fold(base, |path, name| path.push_name(name)))
        });
        let mut id = self.field.id();
        id.extend(path.iter().copied().map(Part::Name));
        self.field
            .form
            .register(Location::caller(), id, access, locate)
    }

    #[track_caller]
    pub fn array_field<I, Get, GetMut>(
        &self,
        path: &[&'static str],
        get: Get,
        get_mut: GetMut,
    ) -> FieldArray<H, I>
    where
        I: Clone + PartialEq + 'static,
        Get: Fn(&G) -> &Vec<I> + 'static,
        GetMut: Fn(&mut G) -> &mut Vec<I> + 'static,
    {
        FieldArray::new(self.field(path, get, get_mut))
    }

    #[track_caller]
    pub fn field_group<T, Get, GetMut>(
        &self,
        path: &[&'static str],
        get: Get,
        get_mut: GetMut,
    ) -> FieldGroup<H, T>
    where
        T: Clone + PartialEq + 'static,
        Get: Fn(&G) -> &T + 'static,
        GetMut: Fn(&mut G) -> &mut T + 'static,
    {
        FieldGroup::new(self.field(path, get, get_mut))
    }
}

type Members<H> = Vec<Rc<dyn AnyField<H>>>;

type Hook<G> = Rc<dyn Fn(&G)>;

pub(crate) trait AnyGroup<H: 'static> {
    fn retired(&self) -> bool;
    fn mount(&self);
    fn reset(&self);
    fn event(self: Rc<Self>, path: &FieldPath, event: Event);
}

struct GroupState<H: 'static, G: 'static> {
    group: FieldGroup<H, G>,
    validators: RefCell<FormValidators<G>>,
    invalid_hook: RefCell<Option<Hook<G>>>,
    slots: RefCell<[Slot; CAUSE_COUNT]>,
    errors: Signal<ErrorMap>,
    attempts: Signal<u32>,
    submitting: Signal<bool>,
    successful: Signal<bool>,
    epoch: Cell<u64>,
    retired: Cell<bool>,
}

pub struct FormGroup<H: 'static, G: 'static> {
    group: FieldGroup<H, G>,
    state: Stored<Rc<GroupState<H, G>>>,
}

impl<H: 'static, G: 'static> Clone for FormGroup<H, G> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H: 'static, G: 'static> Copy for FormGroup<H, G> {}

impl<H: Clone + PartialEq + 'static, G: Clone + PartialEq + 'static> FormGroup<H, G> {
    pub(crate) fn new(group: FieldGroup<H, G>) -> Self {
        let form = group.field.form;
        let state = form.owner.run(|| {
            Rc::new(GroupState {
                group,
                validators: RefCell::new(FormValidators::default()),
                invalid_hook: RefCell::new(None),
                slots: RefCell::new(Default::default()),
                errors: signal(ErrorMap::default()),
                attempts: signal(0),
                submitting: signal(false),
                successful: signal(false),
                epoch: Cell::new(0),
                retired: Cell::new(false),
            })
        });
        let retired = state.clone();
        cleanup(move || retired.retired.set(true));
        form.add_group(state.clone());
        Self {
            group,
            state: form.owner.run(|| stored(state)),
        }
    }

    pub fn fields(&self) -> FieldGroup<H, G> {
        self.group
    }

    pub fn path(&self) -> FieldPath {
        self.group.path()
    }

    pub fn value(&self) -> G {
        self.group.value()
    }

    #[track_caller]
    pub fn field<T, Get, GetMut>(
        &self,
        path: &[&'static str],
        get: Get,
        get_mut: GetMut,
    ) -> Field<H, T>
    where
        T: Clone + PartialEq + 'static,
        Get: Fn(&G) -> &T + 'static,
        GetMut: Fn(&mut G) -> &mut T + 'static,
    {
        self.group.field(path, get, get_mut)
    }

    pub fn validators(self, validators: FormValidators<G>) -> Self {
        *self.state.get().validators.borrow_mut() = validators;
        self
    }

    pub fn on_group_submit_invalid(self, hook: impl Fn(&G) + 'static) -> Self {
        *self.state.get().invalid_hook.borrow_mut() = Some(Rc::new(hook));
        self
    }

    pub fn is_submitting(&self) -> bool {
        self.state.get().submitting.get()
    }

    pub fn is_submit_successful(&self) -> bool {
        self.state.get().successful.get()
    }

    pub fn submission_attempts(&self) -> u32 {
        self.state.get().attempts.get()
    }

    pub fn error_map(&self) -> ErrorMap {
        self.state.get().errors.get()
    }

    pub fn errors(&self) -> Vec<String> {
        self.error_map().messages()
    }

    pub fn is_valid(&self) -> bool {
        let state = self.state.get();
        let mut valid = state.errors.get().is_empty();
        for field in state.members() {
            if let Some(path) = field.path() {
                let signals = self.group.field.form.signals_for(&path);
                valid &= signals.effective.get().is_empty();
            }
        }
        valid
    }

    pub fn submit<F, Fut>(&self, save: F)
    where
        F: FnOnce(G) -> Fut + 'static,
        Fut: Future<Output = SubmitResult> + 'static,
    {
        self.handle_submit(save);
    }

    pub fn handle_submit<F, Fut>(&self, save: F)
    where
        F: FnOnce(G) -> Fut + 'static,
        Fut: Future<Output = SubmitResult> + 'static,
    {
        let state = self.state.get();
        if state.submitting.get_untracked() {
            return;
        }
        let form = self.group.field.form;
        state.submitting.set(true);
        state.successful.set(false);
        state
            .attempts
            .update(|count| *count = count.saturating_add(1));
        let members = state.members();
        for field in &members {
            field.mark_touched();
            field.mark_blurred();
            field.set_from_form(ValidationCause::Submit, None);
        }
        state.cancel();
        state.clear(&ValidationCause::DISPLAY_ORDER);
        let epoch = state.epoch.get();
        let causes = form.causes_at(Event::Submit, state.attempts.get_untracked());
        let group_failed = state.run_sync(&causes);
        let values = form.values_untracked();
        let failed: Vec<bool> = members
            .iter()
            .map(|field| field.sync(&causes, &values))
            .collect();
        form.bump();
        let value = state.group.field.value_untracked();
        form.spawn_owned(async move {
            let always = form.runs_async_always();
            if state.invalid(&members) && !always {
                state.reject(&members, &value);
                return;
            }
            let rejected = Rc::new(Cell::new(false));
            let mut jobs: Vec<Pin<Box<dyn Future<Output = ()>>>> = Vec::new();
            for (field, failed) in members.iter().zip(&failed) {
                for &cause in &causes {
                    if *failed && !always {
                        continue;
                    }
                    if let Some(job) = field.submit_job(cause, &values) {
                        let generation = field.begin_async(cause);
                        let field = Rc::clone(field);
                        let rejected = rejected.clone();
                        jobs.push(Box::pin(async move {
                            let answer = job.await;
                            rejected.set(rejected.get() || answer.is_some());
                            field.finish_async(cause, generation, answer);
                        }));
                    }
                }
            }
            for &cause in &causes {
                let rules = state.validators.borrow().asynch[cause.index()].clone();
                if rules.is_empty() || group_failed && !always {
                    continue;
                }
                let state = state.clone();
                let value = value.clone();
                let rejected = rejected.clone();
                jobs.push(Box::pin(async move {
                    let mut merged = FormValidationResult::default();
                    for rule in rules {
                        merged.merge(rule(value.clone()).await);
                    }
                    let failed = merged.form.is_some() || !merged.fields.is_empty();
                    rejected.set(rejected.get() || failed);
                    if state.epoch.get() == epoch {
                        state.apply(cause, merged);
                    }
                }));
            }
            let handles: Vec<Spawned<()>> =
                jobs.into_iter().map(|job| form.spawn_owned(job)).collect();
            for handle in handles {
                handle.await;
            }
            if state.epoch.get() != epoch {
                state.submitting.set(false);
                return;
            }
            if rejected.get() || state.invalid(&members) {
                state.reject(&members, &value);
                return;
            }
            match save(value).await {
                Ok(()) => state.successful.set(true),
                Err(error) => state.apply_server(error),
            }
            state.submitting.set(false);
        });
    }
}

impl<H: Clone + PartialEq + 'static, G: Clone + PartialEq + 'static> GroupState<H, G> {
    fn members(&self) -> Members<H> {
        let Some(prefix) = self.group.field.try_path() else {
            return Vec::new();
        };
        self.group
            .field
            .form
            .registered()
            .into_iter()
            .filter(|field| {
                field
                    .path()
                    .is_some_and(|path| path.segments().starts_with(prefix.segments()))
            })
            .collect()
    }

    fn cancel(&self) {
        for slot in self.slots.borrow_mut().iter_mut() {
            slot.cancel();
        }
    }

    fn clear(&self, causes: &[ValidationCause]) {
        let members = self.members();
        self.errors.update(|errors| {
            for &cause in causes {
                errors.set(cause, None);
            }
        });
        for field in &members {
            for &cause in causes {
                field.set_from_group(cause, None);
            }
        }
        self.group.field.form.bump();
    }

    fn invalid(&self, members: &Members<H>) -> bool {
        !self.errors.get_untracked().is_empty() || members.iter().any(|field| field.invalid())
    }

    fn reject(&self, members: &Members<H>, value: &G) {
        self.submitting.set(false);
        focus_first_invalid(members);
        let hook = self.invalid_hook.borrow().clone();
        if let Some(hook) = hook {
            hook(value);
        }
    }

    fn relative(&self, path: &str) -> String {
        format!("{}.{}", self.group.path(), normalized(path))
    }

    fn apply(&self, cause: ValidationCause, result: FormValidationResult) {
        let mut messages: Vec<(String, String)> = result
            .fields
            .into_iter()
            .map(|(path, message)| (self.relative(&path), message))
            .collect();
        for field in self.members() {
            let found = field.path().and_then(|path| {
                let path = path.to_string();
                messages.iter().position(|(name, _)| *name == path)
            });
            let message = found.map(|at| messages.swap_remove(at).1);
            field.set_from_group(cause, message);
        }
        let own = result
            .form
            .or_else(|| messages.into_iter().next().map(|(_, message)| message));
        self.errors.update(|errors| errors.set(cause, own));
        self.group.field.form.bump();
    }

    fn apply_server(&self, error: FormValidationResult) {
        let members = self.members();
        let mut own = error.form;
        for (path, message) in error.fields {
            let path = self.relative(&path);
            let target = members
                .iter()
                .find(|field| field.path().is_some_and(|own| own.to_string() == path));
            match target {
                Some(field) => field.set_server(message),
                None => own = own.or(Some(message)),
            }
        }
        self.errors
            .update(|errors| errors.set(ValidationCause::Server, own));
        self.group.field.form.bump();
    }

    fn run_sync(&self, causes: &[ValidationCause]) -> bool {
        let mut failed = false;
        for &cause in causes {
            let rules = self.validators.borrow().sync[cause.index()].clone();
            if rules.is_empty() {
                continue;
            }
            let value = self.group.field.value_untracked();
            let mut merged = FormValidationResult::default();
            for rule in rules {
                merged.merge(rule(&value));
            }
            failed |= merged.form.is_some() || !merged.fields.is_empty();
            self.apply(cause, merged);
        }
        failed
    }

    fn start_async(self: &Rc<Self>, cause: ValidationCause) {
        let (rules, debounce) = {
            let validators = self.validators.borrow();
            (
                validators.asynch[cause.index()].clone(),
                validators.debounce[cause.index()],
            )
        };
        if rules.is_empty() {
            return;
        }
        let form = self.group.field.form;
        let delay = debounce.unwrap_or_else(|| form.async_debounce_default());
        let generation = self.slots.borrow_mut()[cause.index()].restart();
        let value = self.group.field.value_untracked();
        let state = self.clone();
        let task = form.spawn_owned(async move {
            if !delay.is_zero() {
                timer(delay).await;
            }
            let mut merged = FormValidationResult::default();
            for rule in rules {
                merged.merge(rule(value.clone()).await);
            }
            if state.slots.borrow()[cause.index()].is_current(generation) {
                state.apply(cause, merged);
            }
        });
        self.slots.borrow_mut()[cause.index()].set_task(task);
    }
}

impl<H: Clone + PartialEq + 'static, G: Clone + PartialEq + 'static> AnyGroup<H>
    for GroupState<H, G>
{
    fn retired(&self) -> bool {
        self.retired.get()
    }

    fn mount(&self) {
        self.run_sync(&[ValidationCause::Mount]);
    }

    fn reset(&self) {
        self.epoch.set(self.epoch.get() + 1);
        self.cancel();
        self.errors.set(ErrorMap::default());
        self.attempts.set(0);
        self.successful.set(false);
    }

    fn event(self: Rc<Self>, path: &FieldPath, event: Event) {
        let inside = self
            .group
            .field
            .try_path()
            .is_some_and(|own| path.segments().starts_with(own.segments()));
        if !inside {
            return;
        }
        if event == Event::Change {
            self.clear(&[ValidationCause::Submit, ValidationCause::Server]);
        }
        let causes = self
            .group
            .field
            .form
            .causes_at(event, self.attempts.get_untracked());
        let failed = self.run_sync(&causes);
        if failed && !self.group.field.form.runs_async_always() {
            return;
        }
        for cause in causes {
            self.start_async(cause);
        }
    }
}
