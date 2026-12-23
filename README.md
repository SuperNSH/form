# nsh-form

Forms for [Native Shell](https://nsh.dev) apps, in Rust and in TSX, following [TanStack Form](https://tanstack.com/form/latest). If you know TanStack Form, you already know the names and how they behave, so its documentation is the main reference. NSH has no styled components, so this library owns behavior and your UI module owns the look.

What it does:

- Form state, validation, async validation, array fields, groups and submission, with TanStack Form's option and state names.
- Bindings for every value-holding control in `nsh/base`: input, number input, OTP, checkbox, switch, toggle, radio, select, combobox, slider, date picker, calendar, time field, color picker, editor and rich editor.
- Fine-grained reactivity: a binding reruns only when the value it reads changes.
- Rule helpers, Standard Schema validators, changed-value patches, diagnostics and saved drafts.

There are two versions:

| Version | Path | What it is | For |
|---|---|---|---|
| TypeScript | `tsx/` | `@tanstack/form-core` 1.33.5, unchanged, with a thin NSH adapter | TSX apps |
| Rust | `src/` | A hand-written port of TanStack Form's behavior, in snake_case | Rust and Rust-with-TSX apps |

## Install

Needs NSH 0.11.0 or later.

For Rust apps:

```sh
cargo add nsh-form
```

For TSX apps, including mixed TSX and Rust apps:

```sh
nsh add github:SuperNSH/form
```

The TypeScript import is `nsh-form`. TanStack Form's published builds are vendored in `tsx/vendor/`, so the app needs no `node_modules` and no package manager. From a local checkout, `nsh add --path path/to/form` does the same.

## Try the demo

The demo in `examples/demo` is a small sign-in form with live validation, reset and submit status. Open it on the web at https://supernsh.github.io/form/, or download a build of the latest `master`:

| Platform | Download |
|---|---|
| macOS (Apple silicon) | [form-demo-macos-arm64.zip](https://github.com/SuperNSH/form/releases/latest/download/form-demo-macos-arm64.zip) |
| macOS (Intel) | [form-demo-macos-x86_64.zip](https://github.com/SuperNSH/form/releases/latest/download/form-demo-macos-x86_64.zip) |
| Linux x86_64 | [form-demo-linux-x86_64.tar.gz](https://github.com/SuperNSH/form/releases/latest/download/form-demo-linux-x86_64.tar.gz) |
| Linux arm64 | [form-demo-linux-arm64.tar.gz](https://github.com/SuperNSH/form/releases/latest/download/form-demo-linux-arm64.tar.gz) |
| Windows x86_64 | [form-demo-windows-x86_64.zip](https://github.com/SuperNSH/form/releases/latest/download/form-demo-windows-x86_64.zip) |
| Windows arm64 | [form-demo-windows-arm64.zip](https://github.com/SuperNSH/form/releases/latest/download/form-demo-windows-arm64.zip) |
| iOS simulator | [form-demo-ios-simulator.zip](https://github.com/SuperNSH/form/releases/latest/download/form-demo-ios-simulator.zip) |
| Android (arm64) | [form-demo-android.apk](https://github.com/SuperNSH/form/releases/latest/download/form-demo-android.apk) |
| Web (static site) | [form-demo-web.tar.gz](https://github.com/SuperNSH/form/releases/latest/download/form-demo-web.tar.gz) |

- **macOS:** the app is signed ad hoc, not notarized, and needs macOS 14 or later. macOS quarantines what a browser downloads, so clear that before opening it: `xattr -dr com.apple.quarantine <the unzipped .app>`.
- **iOS simulator:** an arm64 simulator build, so it needs Xcode with an iOS simulator runtime on an Apple silicon Mac. Unzip it and install it on a booted simulator with `xcrun simctl install booted <the unzipped .app>`, or drag the `.app` onto the simulator window.

## Rust

Add the crate to `Cargo.toml`:

```toml
[dependencies]
nsh-form = "0.4"
```

```rust
use nsh_base::input;
use nsh_core::prelude::*;
use nsh_form::{BindField, field, rules, use_form};

#[derive(Clone, Default, PartialEq)]
struct SignIn {
    email: String,
    password: String,
}

#[component]
pub fn SignInForm() -> impl IntoElement {
    let form = use_form(SignIn::default());
    let email = field!(form, email)
        .rule(rules::required("Enter your email"))
        .rule(rules::email("That is not an email"));
    let password = field!(form, password).rule(rules::min_length(8, "Too short"));

    view()
        .child(email.bind(input().placeholder("Email")))
        .child(text(move || email.error().unwrap_or_default()))
        .child(password.bind(input().masked(true).placeholder("Password")))
        .child(text(move || password.error().unwrap_or_default()))
        .child(text("Sign in").on_press(move || {
            form.handle_submit(|values: SignIn| async move {
                // Save the values. Return SubmitError::field("email", "…") to show a server error.
                Ok(())
            })
        }))
        .child(text(move || if form.is_submit_successful() { "Signed in" } else { "Not submitted" }))
}
```

A form owns its work. `submit`, `submit_with_options`, async validation and debounced listeners run under the owner that was current when the form was created, not the owner current at the call site. Calling `submit` from a handler whose owner is later disposed, such as a tracked dynamic region that re-runs, still completes the submit. Create the form under an owner that lives as long as you need it.

For form-level options, use `use_form_with(FormOptions::new(values))` and its builder: validators, listeners, `on_submit`, `persist` (behind the `persist` feature) and the async debounce settings. Rules are in `nsh_form::rules`; `phone` is behind the `phone` feature. Bindings cover the rest of `nsh/base`: `bind_number_input`, `bind_switch`, `bind_checkbox`, `bind_select`, `bind_combobox`, `bind_radio`, `bind_otp_input`, `bind_slider`, `bind_calendar`, `bind_date_picker`, `bind_time_field`, `bind_color_picker`, `bind_editor` and `bind_rich_editor`.

## TSX

```tsx
import { mount, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createForm, inputProps } from "nsh-form";

function SignIn() {
  const form = createForm(() => ({
    defaultValues: { email: "", password: "" },
    onSubmit: ({ value }) => {
      console.log("signed in", value.email);
    },
  }));
  return (
    <View class="gap-2 p-4">
      <form.Field
        name="email"
        validators={{ onChange: ({ value }) => (value.includes("@") ? undefined : "That is not an email") }}
      >
        {(field) => (
          <View class="gap-1">
            <Input placeholder="Email" {...inputProps(field)} />
            <If when={field().state.meta.errors[0]}>{(message) => <Text>{String(message())}</Text>}</If>
          </View>
        )}
      </form.Field>
      <form.Field
        name="password"
        validators={{ onBlur: ({ value }) => (value.length < 8 ? "Too short" : undefined) }}
      >
        {(field) => <Input placeholder="Password" masked {...inputProps(field)} />}
      </form.Field>
      <Text role="button" onPress={() => form.handleSubmit()}>
        Sign in
      </Text>
    </View>
  );
}

mount(SignIn);
```

[`docs/typescript.md`](docs/typescript.md) covers async validation, array fields, groups, `createFormHook`, every control binding and the changes/diagnostics helpers.

## The same concepts in both

| TanStack Form | Rust | TypeScript |
|---|---|---|
| `validators.onChange`, `onBlur`, `onSubmit`, `onMount` | `.on_change(rule)`, `.on_blur`, `.on_submit`, `.on_mount` | The same names |
| `onChangeAsync`, `onChangeAsyncDebounceMs` | `.on_change_async(rule)`, `.on_change_async_debounce(delay)` | The same names |
| `onChangeListenTo` | `.on_change_listen_to(&["password"])` | The same name |
| Form-level validators | `use_form_with(FormOptions)` | `validators` on `createForm` |
| `handleSubmit` | `handle_submit`, `handle_submit_with_meta` | The same name |
| `canSubmit`, `isSubmitting`, `isDirty` and the rest | Tracked methods: `can_submit()`, `is_submitting()`, `was_changed()` | `form.state`, `useStore`, `form.Subscribe` |
| `form.Subscribe` | `form.select(selector)` | The same name |
| Array fields | `array_field!(form, tags)`, then `push_value`, `remove_value` and so on | `pushFieldValue`, `field().pushValue` and so on |
| Binding to controls (ours, not TanStack's) | `bind` and `bind_*` for number input, OTP, checkbox, switch, toggle, toggle item, radio, select, combobox, slider, date picker, calendar, time field, color picker, editor and rich editor | `inputProps` and `*Props` for the same controls |
| Standard Schema | The `Schema<T>` and `AsyncSchema<T>` traits, and `parse_values_with_schema` | TanStack's own |
| `update`, `mergeForm`, `formOptions` | `Form::update`, `Field::update`, `merge_form`, `form_options` | The same names |
| Changed fields and a patch (from `gpui-form`) | `changed_paths()`, `changed_value()` | `changedPaths(form)`, `patch(form)` |
| Data for a debug panel (from `gpui-form`) | `diagnostics()` | `diagnostics(form)` |
| Saved values (from `gpui-form`) | `persist`, `save_values()`, `restore_values()`, behind the `persist` feature | `saveForm`, `restoreForm` |
| Rule helpers (from `gpui-form`) | `rules::required`, `email`, `url`, `slug`, `uuid`, `pattern`, `one_of`, `min`, `max`, `required_when` and more, plus `phone` behind the `phone` feature | `required`, `email`, `url`, `slug`, `uuid`, `pattern`, `oneOf`, `min`, `max` and more |

A failed submit moves focus to the first invalid field that has a bound input, in both versions.

## Platforms

This library is form state and validation, with no platform calls and no native module. It runs wherever NSH runs.

| Platform | Status |
|---|---|
| macOS, Linux, Windows | Rust and TSX build and test in CI |
| iOS, Android | Rust cross-checks and the TSX app builds in the demo matrix |
| Web | The TSX demo builds and runs on the web; the Rust crate cross-checks for wasm |

## State

Both versions follow NSH's rule that only the bindings that read a changed value run again. Typing in one field does not rerun a binding on another, and a binding on a field's value does not rerun when the field loses focus. Tests with run counters prove this: `tests/fine_grained.rs` for Rust, and `examples/tsx-app/tests/fine_grained.test.tsx` for TypeScript.

## Where it differs from TanStack

**TypeScript:** an `nsh-form` form is TanStack's own code, so its behavior is TanStack's, with these additions and limits:

- A row of an array field is keyed by index, because a field's name is fixed when its options are read.
- `field()` is a view of the `FieldApi`, so `getInfo().instance` is not the same object as `field()`. Both share one `store`.
- NSH 0.8.1 limits one control: `ColorField` holds no value, so bind the `ColorPicker` instead. Checked against the 0.8.1 source (`nsh-base`'s `color_picker/mod.rs`).
- `restoreForm` makes the saved values the new defaults, so a restored draft doesn't read as changed.

**Rust:** these are deliberate:

- `is_dirty()` and `dirty()` compare with the baseline, as they did before this crate followed TanStack. `was_changed()` is TanStack's `isDirty`, which stays true once set.
- A first submit validates every field even when `can_submit()` is false, so all the errors show. TanStack returns early.
- Errors from `Field::error()` show after a blur or a submit. `errors()` and `error_map()` show the raw results at all times.
- `set()` with an equal value does nothing, so an effect can write back what it reads. `handle_change()` and `set_value()` follow TanStack and always count as a change.
- `delete_field` keeps the value, because a typed field cannot be absent. `Field::delete_value` puts the type's default in place.

A fresh form with required fields reads as valid until a validator has run, in both versions. This is TanStack's behavior, and it changed the Rust crate's earlier `is_valid()`, which checked the rules on every read.

## Docs

- [`docs/brief.md`](docs/brief.md) — what the library is and the two-language architecture.
- [`docs/decisions.md`](docs/decisions.md) — why the TypeScript package reuses TanStack, why the Rust crate ports it, and the layout choice.
- [`docs/goals.md`](docs/goals.md) — the acceptance gates CI enforces.
- [`docs/parity.md`](docs/parity.md) — the parity index, with links to the detailed Rust and TypeScript tables.
- [`docs/typescript.md`](docs/typescript.md) — the TypeScript guide: async validation, arrays, groups, hooks and every control binding.

## Development

Nothing builds on a developer's machine. Compile, test and package in CI, and read the results with `gh run`. `cargo fmt` is the only local command the repo expects.

CI runs:

- `cargo fmt --all -- --check`, Clippy with `-D warnings` over all targets and features, and the test suite on Linux, macOS and Windows.
- The Rust example's Clippy and headless test.
- `scripts/publish-crates.sh verify` and `scripts/check-nsh-add.sh`, which installs the packaged TSX nshm into a fresh app, type-checks it, builds it, and proves a misspelled import fails.
- Clippy for iOS, the iOS simulator, Android and wasm.
- `nsh check`, `nsh build` with no warnings and `nsh test` in `examples/tsx-app`, plus `nsh check` in `examples/demo`.
- The demo packaged for nine targets on `master`, the `latest` release replaced, and the web build deployed to Pages.

## License

MIT, as in `LICENSE`.