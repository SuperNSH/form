# Changelog

## [0.2.0] - 2026-12-09

- The Rust crate and TSX package share the repository root. The TSX package is consumed from `tsx/` and requires NSH 0.9.0.
- `editorProps` passes back only texts the Editor did not report, so on NSH 0.9 a late echo no longer moves the caret while typing.
- CI run [48379231164](https://github.com/SuperNSH/form/actions/runs/48379231164) passed every Linux, Windows, Android and web job; with GitHub's macOS runners unavailable, the macOS and iOS jobs' commands passed locally on 2026-12-09.

## [0.1.0] - 2026-11-24

- First release on crates.io.
