---
title: Validation and submit
summary: When validators run, async checks, server errors and form state.
---

## When errors show

Attach rules to the events that should run them: change, blur, submit and mount. In Rust, `Field::error()` returns a message only after a blur or a submit, except server and mount errors, which it returns at once. In TSX you decide what to render from `field().state.meta`.

A failed submit moves focus to the first invalid field that has a bound input.

## Async checks

An async validator returns a message or nothing. An edit cancels the check it replaces.

```tsx
import { Text } from "nsh";
import { Input } from "nsh/base";
import { createForm, inputProps } from "nsh-form";

export function Handle() {
  const form = createForm(() => ({ defaultValues: { handle: "" } }));

  return (
    <form.Field
      name="handle"
      validators={{
        onChangeAsyncDebounceMs: 300,
        onChangeAsync: async ({ value }) => (value === "admin" ? "Taken" : undefined),
      }}
    >
      {(field) => (
        <>
          <Input placeholder="Handle" {...inputProps(field)} />
          <Text>{field().state.meta.isValidating ? "Checking" : String(field().state.meta.errors[0] ?? "")}</Text>
        </>
      )}
    </form.Field>
  );
}
```

```rust
use std::time::Duration;

use nsh_base::input;
use nsh_core::prelude::*;
use nsh_form::{BindField, field, use_form};

#[derive(Clone, Default, PartialEq)]
struct Account {
    handle: String,
}

#[component]
pub fn Handle() -> impl IntoElement {
    let form = use_form(Account::default());
    let handle = field!(form, handle).async_rule(Duration::from_millis(300), |value: String| async move {
        (value == "admin").then(|| "Taken".to_owned())
    });

    view()
        .child(handle.bind(input().placeholder("Handle")))
        .child(text(move || handle.error().unwrap_or_default()))
}
```

## Server errors

In Rust the submit closure returns `Result<(), SubmitError>`. A `SubmitError` can name a field.

```rust
use nsh_form::{Form, SubmitError};

#[derive(Clone, PartialEq)]
pub struct SignUp {
    pub email: String,
}

pub fn save(form: Form<SignUp>) {
    form.handle_submit(|values: SignUp| async move {
        if values.email == "taken@example.com" {
            return Err(SubmitError::field("email", "That account already exists"));
        }
        Ok(())
    });
}
```

In TSX, use TanStack's `onSubmitAsync` validator, which may return errors per field.

```tsx
import { createForm } from "nsh-form";

export function signUpForm() {
  return createForm(() => ({
    defaultValues: { email: "" },
    validators: {
      onSubmitAsync: async ({ value }) =>
        value.email === "taken@example.com" ? { fields: { email: "That account already exists" } } : undefined,
    },
  }));
}
```

## Rules

Both sides ship `required`, `email`, `url`, `slug`, `uuid`, `pattern`, `min`, `max` and length rules. Rust has more, such as `matches`, `range` and `required_when`.

## Form state

In TSX `form.state` is a plain object and is not reactive. Read it with `form.useStore` or `form.Subscribe`. In Rust, methods such as `can_submit()`, `is_submitting()` and `was_changed()` are tracked.

In Rust, `is_dirty()` compares with the starting values, while `was_changed()` is TanStack's `isDirty`, which stays true once set.

## Who owns the work

A Rust form runs submits, async validation and debounced listeners under the owner that was current when the form was created. Create it under an owner that lives as long as you need it.
