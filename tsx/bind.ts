import type { AnyFieldApi, AnyFormApi } from "./vendor/form-core/index.js";
import { type Accessor, untracked } from "nsh";

export type FieldRef = Accessor<AnyFieldApi>;

export type FocusRef = { focus(): void };

const inputs = new WeakMap<object, FocusRef>();
const focused = new WeakMap<object, AnyFieldApi>();
const carried = new WeakMap<object, unknown>();
const latest = new WeakMap<object, number>();

function focusHandlers(field: FieldRef) {
  return {
    onFocus() {
      const owner = untracked(field);
      focused.set(owner.form.store, owner);
    },
    onBlur() {
      const owner = untracked(field);
      if (focused.get(owner.form.store) === owner) focused.delete(owner.form.store);
      owner.handleBlur();
      if (carried.has(owner.store)) {
        owner.form.setErrorMap({ onSubmit: carried.get(owner.store) });
        carried.delete(owner.store);
      }
    },
  };
}

function recordRef(field: FieldRef) {
  return (node: FocusRef | null) => {
    const store = untracked(field).store;
    if (node) inputs.set(store, node);
    else inputs.delete(store);
  };
}

export function inputProps(field: FieldRef) {
  return {
    get value(): string {
      return field().state.value as string;
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
    ...focusHandlers(field),
    ref: recordRef(field),
  };
}

export function numberInputProps(field: FieldRef) {
  return {
    get value(): number | null {
      return field().state.value as number | null;
    },
    onChange(event: { value: number | null }) {
      field().handleChange(event.value);
    },
    ...focusHandlers(field),
    ref: recordRef(field),
  };
}

export function otpInputProps(field: FieldRef) {
  return {
    get value(): string | null {
      return field().state.value as string | null;
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
    ...focusHandlers(field),
    ref: recordRef(field),
  };
}

export function toggleProps(field: FieldRef) {
  return {
    get checked(): boolean {
      return field().state.value as boolean;
    },
    onChange(event: { checked: boolean }) {
      field().handleChange(event.checked);
    },
  };
}

export const checkboxProps = toggleProps;

export const switchProps = toggleProps;

export function toggleButtonProps<T = string>(field: FieldRef, item?: T) {
  return {
    get pressed(): boolean {
      const value = field().state.value as unknown;
      if (item === undefined) return value === true;
      return Array.isArray(value) && value.includes(item);
    },
    onChange(event: { pressed: boolean }) {
      const owner = untracked(field);
      if (item === undefined) {
        owner.handleChange(event.pressed);
        return;
      }
      const current = (owner.state.value as unknown[] | null) ?? [];
      const next = event.pressed ? [...current.filter((v) => v !== item), item] : current.filter((v) => v !== item);
      owner.handleChange(next);
    },
  };
}

export function radioProps<T = string>(field: FieldRef, option: T) {
  return {
    get checked(): boolean {
      return field().state.value === option;
    },
    onChange(event: { checked: boolean }) {
      if (event.checked) field().handleChange(option as never);
    },
  };
}

export function selectProps<T = string | null>(field: FieldRef) {
  return {
    get value(): T {
      return field().state.value as T;
    },
    onChange(event: { value: T }) {
      field().handleChange(event.value as never);
    },
  };
}

export function comboboxProps(field: FieldRef) {
  return {
    get value(): string[] | null {
      return field().state.value as string[] | null;
    },
    onChange(event: { value: string[] }) {
      field().handleChange(event.value);
    },
    ...focusHandlers(field),
  };
}

export function sliderProps(field: FieldRef) {
  return {
    get value(): number | [number, number] | null {
      return field().state.value as number | [number, number] | null;
    },
    onChange(event: { value: number | [number, number] }) {
      field().handleChange(event.value as never);
    },
  };
}

export function datePickerProps(field: FieldRef) {
  return {
    get value(): string | [string | null, string | null] | null {
      return field().state.value as string | [string | null, string | null] | null;
    },
    onChange(event: { value: string | [string | null, string | null] | null }) {
      field().handleChange(event.value as never);
    },
  };
}

export function calendarProps(field: FieldRef) {
  return {
    get value(): string | [string | null, string | null] | null {
      return field().state.value as string | [string | null, string | null] | null;
    },
    onChange(event: { value: string | [string | null, string | null] | null }) {
      field().handleChange(event.value as never);
    },
  };
}

export function timeFieldProps(field: FieldRef) {
  return {
    get value(): string | null {
      return field().state.value as string | null;
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
  };
}

export function colorPickerProps(field: FieldRef) {
  return {
    get value(): string | null {
      return field().state.value as string | null;
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
  };
}

export function editorProps(field: FieldRef) {
  // The Editor reads its own text, passed back after newer keystrokes, as an
  // edit, and the caret jumps. Pass back only texts it did not report (a
  // reset, setFieldValue); for its own it keeps the text it has.
  const reported = new Set<string>();
  return {
    get value(): string | null {
      const value = field().state.value as string | null;
      if (value !== null && reported.has(value)) return null;
      reported.clear();
      return value;
    },
    onChange(event: { value: string }) {
      reported.add(event.value);
      if (reported.size > 256) reported.delete(reported.values().next().value as string);
      field().handleChange(event.value);
    },
    ...focusHandlers(field),
    ref: recordRef(field),
  };
}

export function richEditorProps(field: FieldRef) {
  return {
    get content(): unknown {
      return field().state.value;
    },
    onChange() {
      const owner = untracked(field);
      const node = richEditors.get(owner.store);
      if (!node) return;
      const revision = (latest.get(owner.store) ?? 0) + 1;
      latest.set(owner.store, revision);
      void node.docJson().then((doc) => {
        if (latest.get(owner.store) === revision) owner.handleChange(doc as never);
      });
    },
    ...focusHandlers(field),
    ref: (node: (FocusRef & { docJson(): Promise<unknown> }) | null) => {
      const store = untracked(field).store;
      if (node) {
        richEditors.set(store, node);
        inputs.set(store, node);
      } else {
        richEditors.delete(store);
        inputs.delete(store);
      }
    },
  };
}

const richEditors = new WeakMap<object, FocusRef & { docJson(): Promise<unknown> }>();

export function focusFirstInvalid(form: AnyFormApi): void {
  for (const info of Object.values(form.fieldInfo)) {
    const field = info?.instance as AnyFieldApi | null | undefined;
    if (!field || field.state.meta.isValid) continue;
    const node = inputs.get(field.store);
    if (node) {
      const current = focused.get(form.store);
      if (current && current.store !== field.store && form.state.errorMap.onSubmit !== undefined) {
        carried.set(current.store, form.state.errorMap.onSubmit);
      }
      node.focus();
      return;
    }
  }
}
