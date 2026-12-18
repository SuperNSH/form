# Decisions

Each entry says what was chosen and why. [goals.md](goals.md) holds the acceptance criteria; [parity.md](parity.md) indexes the detailed parity tables.

## Decided

### The TypeScript package reuses TanStack's core

`tsx/` is `@tanstack/form-core` 1.33.5 with a thin NSH adapter. TanStack's core does validation, async debouncing, array fields, submission and form state, so the adapter adds only NSH signals, components and bindings for `nsh/base` controls. The option names, state fields and behavior stay TanStack's. Reimplementing the core would drift from the documentation users already know.

### The Rust crate ports the behavior on a GPUI-free core

Rust apps cannot run the JavaScript core, so the crate ports its behavior in snake_case. It builds on `freeoxide-gpui-form-core` 0.11 for `FormState` (values and baseline) and `FieldPath` (names). The rest of `gpui-form` is GPUI-specific and is not reused. The port is deliberately a behavior port, not a second design.

### Parity is the contract

A name in the TanStack API either works the same way in both versions or is recorded as a deliberate difference with its reason in `docs/parity-rust.md` or `docs/parity-typescript.md`. A behavior change lands in both, with a test in both. The detailed parity tables name the test that covers each row.

### The TSX package is not on npm

It is consumed as a TSX nshm straight from the repository: `nsh add github:SuperNSH/form`, or `nsh add --path` on a checkout.

### TanStack is vendored in `tsx/vendor/`

NSH resolves an nshm's imports inside the nshm and has no `node_modules`, so a bare `@tanstack/...` import fails in a consumer's `nsh check` and `nsh build`. `scripts/vendor.mjs` copies the published ESM builds (`.js` and `.d.ts`) of `@tanstack/form-core` 1.33.5 with its dependencies `@tanstack/store`, `@tanstack/pacer-lite` and `@tanstack/devtools-event-client` into `tsx/vendor/`, rewrites their `@tanstack` imports to relative paths and writes `versions.json`. `@tanstack/pacer-lite`'s declarations import `AnyFunction` from `@tanstack/pacer`, which it does not depend on, so the script writes that one type into `pacer-lite/pacer-types.d.ts`. The adapter imports `./vendor/<package>/index.js`. The published builds are used instead of the sources because the sources do not type check under NSH's strict, DOM-free settings; the `.d.ts` files are skipped by `skipLibCheck`. To upgrade, change the pinned versions in the script, rerun it and commit the result.

### The repository root is the TSX nshm

The crate root has no `#[native_module]`, so NSH 0.9 reads the root `nsh.json` as a TSX-only nshm whose export is `tsx/index.ts`. A TSX or mixed app that adds it never compiles the Rust crate. Adding a `#[native_module]` would make every consumer build `nsh-form` and its Rust dependencies for nothing.

### NSH 0.10.1 is the pin

The crate and its examples use the NSH 0.10.1 runtime and platform crates. The TSX package's `nsh.json` requires 0.10.1. CI installs NSH with the official installer. This keeps the Rust and TypeScript versions on one runtime and one set of generated declarations. The pin moved from 0.9.0 to 0.10.0 on 2026-12-18, and to 0.10.1 on 2026-12-18.

### No native module, no platform code

Form state, validation, arrays and reactivity are pure Rust and TypeScript. There is no camera, sensor or OS service to call, so no `#[native_module]` and no per-platform bridges. Every NSH target that runs Rust or TSX can use the library.
