# Changelog

## [0.6.2] - 2026-12-31

- Require NSH 0.12.0.
- Fix the editor binding for NSH 0.12's `EditorChange` event.

## [0.6.1] - 2026-12-30

- Require NSH 0.12.0.

## [0.6.0] - 2026-12-28

### Added

- Rust: `Form::field_group` and `Form::form_group`, submitting one step at a time with checks for a group, and nested arrays with `FieldArray::item_group` and `FieldArray::array_of`.
- Rust: `on_mount_schema`, `on_dynamic_schema`, schema checks that run async, and `on_blur_debounce` for listeners.
- Rust: `bind_shortcut_input`, `rules::phone_for`, `Form::persist_error` and `FormOptions::omit`.
- TSX: `shortcutInputProps`, the rules `matches`, `range`, `requiredWhen`, `signedNumber` and `unsignedNumber`, and an `omit` list for `saveForm` and `restoreForm`.

### Changed

- Breaking: `email` refuses spaces, `url` checks the host and the port, and `max` and the number rules refuse an empty value and NaN.
- Breaking: a saved draft loads as the state of the form, not as its defaults. Restored edits count as changed, and `reset()` goes back to the app's defaults. `restore_values` still makes the draft the new default.
- Paths that are left out of a draft are replaced when it loads, so a value that an earlier version stored is neither shown nor saved again.
- `Form::update` applies the draft settings, so options without `persist` turn it off.

### Fixed

- Removing rows no longer panics. Errors of fields that are not shown yet are kept and stop the submit.
- Bound controls follow a reset to empty, report blur and take focus. A failed submit moves the focus to the first wrong field.
- A submit never saves a value that its async checks have not seen.
- Checks for mounting that are set on a built field run.
- Rust: `Field::path` updates when a row moves, a step submit shows the errors of its own fields, and `reset()` drops a waiting blur listener.
- A draft that could not be written is reported and tried again.

The macOS jobs' commands passed locally on 2026-12-28 while GitHub's macOS runners were busy.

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