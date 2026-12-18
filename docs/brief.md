# nsh-form: brief

Typed forms for Native Shell apps, in Rust and TSX. The names, options, state fields and validation behavior follow [TanStack Form](https://tanstack.com/form/latest), so its documentation is the reference for the API. NSH has no styled components, so this library owns form behavior and the app's UI owns the look.

## Two implementations, one behavior

| Version | Where | What it is | For |
|---|---|---|---|
| TypeScript | `tsx/` | `@tanstack/form-core` 1.33.5, unchanged, with a thin NSH adapter | TSX apps |
| Rust | `src/` | A hand-written port of TanStack Form's behavior, in snake_case, on `freeoxide-gpui-form-core` | Rust and Rust-with-TSX apps |

TSX runs on NSH's prebuilt runtime in QuickJS, where TanStack's JavaScript core runs unmodified. The adapter adds NSH signals, components and bindings for `nsh/base` controls.

A Rust app cannot run that JavaScript core, so the crate ports its behavior. It builds on `freeoxide-gpui-form-core`'s GPUI-free core: `FormState` for values and baseline, and `FieldPath` for names. The rest of `gpui-form` could not be reused because `#[derive(GpuiForm)]` generates GPUI entities and widgets.

## Layout

- `src/` — the Rust crate.
- `tests/` — Rust integration tests, including the fine-grained reactivity tests.
- `tsx/` — the TypeScript package. `tsx/nsh.json` is its TSX nshm manifest; the repository root `nsh.json` is the Rust crate's package metadata.
- `examples/demo` — the user-facing demo.
- `examples/tsx-app` — the TSX test app and suite.
- `examples/rust-app` — the Rust example and headless test.

The Rust crate is a plain library, not an NSH native module. `nsh add` treats a path whose root has a `Cargo.toml` as an NSH module and requires a `#[native_module]` there. This library has no Rust-to-TSX bridge, so the TSX package is its own nshm in `tsx/`, and the root `nsh.json` stays as the crate's package metadata.

## Versions

NSH 0.10.0 or later. The TypeScript package depends on `@tanstack/form-core` 1.33.5. The Rust crate depends on `freeoxide-gpui-form-core` 0.11.

## Status

`docs/parity-rust.md` and `docs/parity-typescript.md` list every TanStack name and the test that covers it. `docs/parity.md` is the index. `docs/decisions.md` records the choices, and `docs/goals.md` the acceptance gates.

The older implementation briefs (`brief-common.md`, `brief-rust.md`, `brief-typescript.md`, the `brief-finish-*` files) are preserved as research records. They describe the worktree layout from before the unified root move; the current paths are the ones above.
