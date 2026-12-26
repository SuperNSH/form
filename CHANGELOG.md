# Changelog

## [0.5.0] - 2026-12-27

- Require NSH 0.11.1.

## [0.4.0] - 2026-12-24

- Require NSH 0.11.0.

## [0.3.1] - 2026-12-21

- `Form::submit`, `submit_with_options`, async validation and debounced listeners now run under the form's own owner. Before, a submit started from a handler whose owner was disposed before the task's first poll was cancelled and left `is_submitting()` true forever. Thanks to @DMouayad for the report and the analysis in [#3](https://github.com/SuperNSH/form/issues/3).

## [0.3.0] - 2026-12-18

- Require NSH 0.10.1.

## [0.2.1] - 2026-12-13

- The repository root is a TSX-only nshm for NSH 0.9.0, so `nsh add github:SuperNSH/form` works in TSX and mixed apps.
- TanStack Form is vendored in `tsx/vendor/` by `scripts/vendor.mjs`, so consumers need no `node_modules`. `package.json` no longer lists dependencies and `bun.lock` is gone.

## [0.2.0] - 2026-12-09

- The Rust crate and TSX package share the repository root. The TSX package is consumed from `tsx/` and requires NSH 0.9.0.
- `editorProps` passes back only texts the Editor did not report, so on NSH 0.9 a late echo no longer moves the caret while typing.
- CI run [48379231164](https://github.com/SuperNSH/form/actions/runs/48379231164) passed every Linux, Windows, Android and web job; with GitHub's macOS runners unavailable, the macOS and iOS jobs' commands passed locally on 2026-12-09.

## [0.1.0] - 2026-11-24

- First release on crates.io.