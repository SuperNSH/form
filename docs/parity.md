# Parity

The API is TanStack Form's. These files record how every name maps here, its status, and the test that covers it:

- [parity-typescript.md](parity-typescript.md) — `@tanstack/form-core` 1.33.5, the React and Solid adapter names, and `gpui-form`'s names in TypeScript. Tests are in `examples/tsx-app/tests/`.
- [parity-rust.md](parity-rust.md) — the same TanStack and `gpui-form` names in the Rust port. Tests are in `tests/`.

Status words in both tables:

- **done**: works and a named test covers it.
- **not applicable**: the concept cannot exist on NSH, or it is a type-only name. The note says why.
- **not done**: no row remains in this state.

## Verified by CI

Both suites run on every push and pull request. The Rust job runs `cargo test -p nsh-form --all-features`; the TypeScript job runs `nsh test` in `examples/tsx-app`; the Rust example runs its headless test. Every `done` row's named test is part of one of those runs. The package job also installs the packaged TSX nshm into a consumer app and checks the generated declarations.

The library is pure form state: there are no platform bridges, so there is no device-only half to leave unverified. The demo packaging job proves the nine targets compile; it does not add runtime behavior beyond what the tests exercise.
