---
title: Arrays, controls and drafts
summary: Repeating rows, bindings for nsh/base controls and saved drafts.
---

## Array fields

```tsx
import { computed, Text, View } from "nsh";
import { Input } from "nsh/base";
import { createForm, inputProps, useStore } from "nsh-form";

export function Tags() {
  const form = createForm(() => ({ defaultValues: { tags: [{ name: "first" }] } }));
  const count = useStore(form.store, (state) => state.values.tags.length);
  const rows = computed(() => Array.from({ length: count() }, (_, i) => i));

  return (
    <View class="gap-2 p-4">
      <Each of={rows()} key={(i) => i}>
        {(row) => (
          <form.Field name={`tags[${row()}].name`}>
            {(field) => <Input {...inputProps(field)} />}
          </form.Field>
        )}
      </Each>
      <Text role="button" onPress={() => form.pushFieldValue("tags", { name: "" })}>Add tag</Text>
    </View>
  );
}
```

```rust
use nsh_core::prelude::*;
use nsh_form::{array_field, use_form};

#[derive(Clone, Default, PartialEq)]
struct Post {
    tags: Vec<String>,
}

#[component]
pub fn Tags() -> impl IntoElement {
    let form = use_form(Post::default());
    let tags = array_field!(form, tags);

    view()
        .child(text(move || tags.items().join(", ")))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .label("Add tag")
                .on_press(move || tags.push_value("new".to_owned()))
                .child(text("Add tag")),
        )
}
```

For nested objects, TSX has `createFieldGroup` and `createFormGroup`. `createFormHook` binds your own field components to a form.

## Controls

| Control | TSX | Rust |
|---|---|---|
| Input | `inputProps` | `bind` |
| NumberInput | `numberInputProps` | `bind_number_input` |
| OtpInput | `otpInputProps` | `bind_otp_input` |
| Checkbox, Switch | `checkboxProps`, `switchProps` | `bind_checkbox`, `bind_switch` |
| Toggle | `toggleButtonProps` | `bind_toggle`, `bind_toggle_item` |
| Radio | `radioProps` | `bind_radio` |
| Select, Combobox | `selectProps`, `comboboxProps` | `bind_select`, `bind_combobox` |
| Slider | `sliderProps` | `bind_slider` |
| Calendar, DatePicker | `calendarProps`, `datePickerProps` | `bind_calendar`, `bind_date_picker` |
| TimeField | `timeFieldProps` | `bind_time_field` |
| ColorPicker | `colorPickerProps` | `bind_color_picker` |
| Editor, RichEditor | `editorProps`, `richEditorProps` | `bind_editor`, `bind_rich_editor` |

## Saved drafts

TSX has `saveForm(form, key)` and `restoreForm(form, key)`, which use NSH's `Storage`. `restoreForm` makes the saved values the new defaults, so the form reads clean. In Rust, enable the `persist` feature, pass `FormOptions::persist` and use `save_values` and `restore_values`.

```tsx
import { createForm, restoreForm, saveForm } from "nsh-form";

export function draft() {
  const form = createForm(() => ({ defaultValues: { note: "" } }));
  return {
    save: () => saveForm(form, "note-draft"),
    restore: () => restoreForm(form, "note-draft"),
  };
}
```

The full TypeScript guide is [docs/typescript.md](https://github.com/SuperNSH/form/blob/master/docs/typescript.md).