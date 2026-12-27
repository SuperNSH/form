---
title: Overview & Installation
summary: Typed forms for Native Shell apps in Rust and TSX, following TanStack Form.
---

## What it is

`nsh-form` keeps form state, runs validation and handles submission. It has no styled components: you bind fields to the controls in `nsh/base` and own the look.

- **TSX**: TanStack's `@tanstack/form-core`, vendored unchanged, with a thin NSH adapter. The [TanStack Form docs](https://tanstack.com/form/latest) apply.
- **Rust**: a hand-written port of the same behavior, in snake_case.

## Install

For a Rust app:

```bash
cargo add nsh-form
```

For a TSX app, including one that mixes TSX and Rust:

```bash
nsh add github:SuperNSH/form
```

The import is `nsh-form` and no `node_modules` is needed. The NSH release it needs is named in [nsh.json](https://github.com/SuperNSH/form/blob/master/nsh.json). Optional Rust features are `persist` (saved drafts) and `phone` (a phone number rule).

## Quick start

```tsx
import { mount, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createForm, email, inputProps, required } from "nsh-form";

function SignIn() {
  const form = createForm(() => ({
    defaultValues: { email: "" },
    onSubmit: ({ value }) => {
      console.log("signed in", value.email);
    },
  }));

  return (
    <View class="gap-2 p-4">
      <form.Field
        name="email"
        validators={{ onChange: ({ value }) => required("Enter your email")({ value }) ?? email("Not an email")({ value }) }}
      >
        {(field) => (
          <View class="gap-1">
            <Input placeholder="Email" {...inputProps(field)} />
            <If when={field().state.meta.errors[0]}>{(message) => <Text>{String(message())}</Text>}</If>
          </View>
        )}
      </form.Field>
      <Text role="button" onPress={() => form.handleSubmit()}>Sign in</Text>
    </View>
  );
}

mount(SignIn);
```

```rust
use nsh_base::input;
use nsh_core::prelude::*;
use nsh_form::{BindField, field, rules, use_form};

#[derive(Clone, Default, PartialEq)]
struct SignIn {
    email: String,
}

#[component]
pub fn SignInForm() -> impl IntoElement {
    let form = use_form(SignIn::default());
    let email = field!(form, email)
        .rule(rules::required("Enter your email"))
        .rule(rules::email("Not an email"));

    view()
        .child(email.bind(input().placeholder("Email")))
        .child(text(move || email.error().unwrap_or_default()))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .label("Sign in")
                .on_press(move || {
                    form.handle_submit(|values: SignIn| async move {
                        println!("signed in {}", values.email);
                        Ok(())
                    })
                })
                .child(text("Sign in")),
        )
}
```

## Platform support

The library is form state and validation with no platform calls and no native module. It targets macOS, iOS, Android, Windows, Linux and web. CI tests on Linux, macOS and Windows, and builds or cross-checks the rest.

## Limits

- `ColorField` in `nsh/base` holds no value. Bind the `ColorPicker` instead.
- TSX has no phone number rule.
- In TSX, array rows are keyed by index.
- A new form with required fields reads as valid until a validator has run.

Next: [Validation and submit](/form/latest/docs/guides/validation-and-submit/).
