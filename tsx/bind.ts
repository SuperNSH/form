import type { AnyFieldApi, AnyFormApi } from "./vendor/form-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";

export type FieldRef = Accessor<AnyFieldApi>;

export type FocusRef = { focus(): void };

const inputs = new WeakMap<object, FocusRef[]>();
const focused = new WeakMap<object, AnyFieldApi>();
const carried = new WeakMap<object, unknown>();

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

function recordRef(field: FieldRef, focusable: (node: FocusRef) => FocusRef = (node) => node) {
  let held: FocusRef | null = null;
  let store: object | null = null;
  const release = () => {
    if (!store || !held) return;
    const list = inputs.get(store);
    const at = list?.indexOf(held) ?? -1;
    if (at >= 0) list!.splice(at, 1);
    held = null;
  };
  cleanup(release);
  return (node: FocusRef | null) => {
    release();
    if (!node) return;
    store = untracked(field).store;
    held = focusable(node);
    const list = inputs.get(store);
    if (list) list.push(held);
    else inputs.set(store, [held]);
  };
}

function withinHandlers(field: FieldRef) {
  const { onFocus, onBlur } = focusHandlers(field);
  return { onFocusIn: onFocus, onFocusOut: onBlur };
}

function pressableProps(field: FieldRef) {
  return { ...withinHandlers(field), ref: recordRef(field) };
}

function compositeProps(field: FieldRef) {
  const reachable = signal(false);
  const { onFocusIn, onFocusOut } = withinHandlers(field);
  const ref = recordRef(field, (node) => ({
    focus() {
      reachable.set(true);
      node.focus();
    },
  }));
  return {
    get focusable(): boolean | undefined {
      return reachable() ? true : undefined;
    },
    onFocusIn,
    onFocusOut() {
      reachable.set(false);
      onFocusOut();
    },
    ref,
  };
}

function kept<T>(read: () => T | null, empty: (last: T) => T): () => T | null {
  let last: T | undefined;
  return () => {
    const value = read();
    if (value !== null && value !== undefined) {
      last = value;
      return value;
    }
    return last === undefined ? null : empty(last);
  };
}

function composite<T extends object>(field: FieldRef, props: T): T & ReturnType<typeof compositeProps> {
  return Object.defineProperties(props, Object.getOwnPropertyDescriptors(compositeProps(field))) as T &
    ReturnType<typeof compositeProps>;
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
  const value = kept(
    () => field().state.value as string | null,
    () => "",
  );
  return {
    get value(): string | null {
      return value();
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
    ...pressableProps(field),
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
    ...pressableProps(field),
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
    ...pressableProps(field),
  };
}

export function selectProps<T = string | null>(field: FieldRef) {
  return composite(field, {
    get value(): T {
      return field().state.value as T;
    },
    onChange(event: { value: T }) {
      field().handleChange(event.value as never);
    },
  });
}

export function comboboxProps(field: FieldRef) {
  const value = kept(
    () => field().state.value as string[] | null,
    () => [],
  );
  return {
    get value(): string[] | null {
      return value();
    },
    onChange(event: { value: string[] }) {
      field().handleChange(event.value);
    },
    ...pressableProps(field),
  };
}

export function sliderProps(field: FieldRef) {
  const value = kept(
    () => field().state.value as number | [number, number] | null,
    (last) => (Array.isArray(last) ? ([-Number.MAX_VALUE, -Number.MAX_VALUE] as [number, number]) : -Number.MAX_VALUE),
  );
  return {
    get value(): number | [number, number] | null {
      return value();
    },
    onChange(event: { value: number | [number, number] }) {
      field().handleChange(event.value as never);
    },
    ...pressableProps(field),
  };
}

export function shortcutInputProps(field: FieldRef) {
  const value = kept(
    () => field().state.value as string | null,
    () => "",
  );
  return {
    get value(): string | null {
      return value();
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
    ...focusHandlers(field),
    ref: recordRef(field),
  };
}

export function datePickerProps(field: FieldRef) {
  return composite(field, {
    get value(): string | [string | null, string | null] | null {
      return field().state.value as string | [string | null, string | null] | null;
    },
    onChange(event: { value: string | [string | null, string | null] | null }) {
      field().handleChange(event.value as never);
    },
  });
}

export function calendarProps(field: FieldRef) {
  return composite(field, {
    get value(): string | [string | null, string | null] | null {
      return field().state.value as string | [string | null, string | null] | null;
    },
    onChange(event: { value: string | [string | null, string | null] | null }) {
      field().handleChange(event.value as never);
    },
  });
}

export function timeFieldProps(field: FieldRef) {
  const value = kept(
    () => field().state.value as string | null,
    () => "00:00",
  );
  return composite(field, {
    get value(): string | null {
      return value();
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
  });
}

export function colorPickerProps(field: FieldRef) {
  const value = kept(
    () => field().state.value as string | null,
    () => "#000000",
  );
  return composite(field, {
    get value(): string | null {
      return value();
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
  });
}

export function editorProps(field: FieldRef) {
  const value = kept(
    () => field().state.value as string | null,
    () => "",
  );
  return {
    get value(): string | null {
      return value();
    },
    onChange(event: { value: string }) {
      field().handleChange(event.value);
    },
    ...focusHandlers(field),
    ref: recordRef(field),
  };
}

type RichEditorRef = FocusRef & { docJson(): Promise<unknown>; setDocJson(doc: unknown): Promise<unknown> };

const emptyDocument = { type: "doc", content: [{ type: "paragraph" }] };

export function richEditorProps(field: FieldRef) {
  let editor: RichEditorRef | null = null;
  let seen: { value: unknown } | undefined;
  let shownDoc: string | undefined;
  let revision = 0;
  const record = recordRef(field);
  effect(() => {
    const value = field().state.value as unknown;
    if (seen && seen.value === value) return;
    const first = seen === undefined;
    seen = { value };
    if (first || !editor) return;
    if (value !== null && value !== undefined && JSON.stringify(value) === shownDoc) return;
    const target = editor;
    revision += 1;
    void target.setDocJson(value ?? emptyDocument);
    void target.docJson().then((doc) => {
      shownDoc = JSON.stringify(doc);
    });
  });
  return {
    get content(): unknown {
      return field().state.value;
    },
    onChange() {
      if (!editor) return;
      const current = ++revision;
      void editor.docJson().then((doc) => {
        const text = JSON.stringify(doc);
        if (current !== revision || text === shownDoc) return;
        shownDoc = text;
        seen = { value: doc };
        untracked(field).handleChange(doc as never);
      });
    },
    ...focusHandlers(field),
    ref: (node: RichEditorRef | null) => {
      editor = node;
      record(node);
    },
  };
}

export function focusFirstInvalid(form: AnyFormApi, only?: AnyFieldApi[]): void {
  const fields = only ?? Object.values(form.fieldInfo).map((info) => info?.instance as AnyFieldApi | null | undefined);
  for (const field of fields) {
    if (!field || field.state.meta.isValid) continue;
    const node = inputs.get(field.store)?.[0];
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
