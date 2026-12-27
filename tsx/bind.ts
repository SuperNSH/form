import type { AnyFieldApi, AnyFormApi } from "./vendor/form-core/index.js";
import { type Accessor, cleanup, effect, signal, untracked } from "nsh";

export type FieldRef = Accessor<AnyFieldApi>;

export type FocusRef = { focus(): void };

const shared = new WeakMap<object, Map<string, unknown>>();
const inputs = new WeakMap<object, FocusRef[]>();
const focused = new WeakMap<object, AnyFieldApi>();
const carried = new WeakMap<object, unknown>();

// why: NSH calls the function behind a spread such as {...editorProps(field)} again on every prop read.
function perField<T>(field: FieldRef, name: string, make: () => T): T {
  const store = untracked(field).store;
  let held = shared.get(store);
  if (!held) shared.set(store, (held = new Map()));
  if (!held.has(name)) held.set(name, make());
  return held.get(name) as T;
}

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
  const reachable = perField(field, "reachable", () => signal(false));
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

function kept<T>(field: FieldRef, read: () => T | null, empty: (last: T) => T): () => T | null {
  const held = perField(field, "kept", () => ({ last: undefined as T | undefined }));
  return () => {
    const value = read();
    if (value !== null && value !== undefined) {
      held.last = value;
      return value;
    }
    return held.last === undefined ? null : empty(held.last);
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
    field,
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
      return field().state.value === true;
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
    field,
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
    field,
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
    field,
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
    field,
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
    field,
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
    field,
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
  const held = perField(field, "rich", () => ({
    editor: null as RichEditorRef | null,
    seen: undefined as unknown,
    shownDoc: undefined as string | undefined,
    revision: 0,
  }));
  const record = recordRef(field);
  const follow = () => {
    const value = field().state.value as unknown;
    const editor = held.editor;
    if (!editor || held.seen === value) return;
    held.seen = value;
    if (value !== null && value !== undefined && JSON.stringify(value) === held.shownDoc) return;
    held.revision += 1;
    void editor.setDocJson(value ?? emptyDocument);
    void editor.docJson().then((doc) => {
      held.shownDoc = JSON.stringify(doc);
    });
  };
  return {
    get content(): unknown {
      return field().state.value;
    },
    onChange() {
      const editor = held.editor;
      if (!editor) return;
      const current = ++held.revision;
      void editor.docJson().then((doc) => {
        const text = JSON.stringify(doc);
        if (current !== held.revision || text === held.shownDoc) return;
        held.shownDoc = text;
        held.seen = doc;
        untracked(field).handleChange(doc as never);
      });
    },
    ...focusHandlers(field),
    ref: (node: RichEditorRef | null) => {
      record(node);
      if (node !== held.editor) {
        held.editor = node;
        held.seen = untracked(() => field().state.value as unknown);
        held.shownDoc = undefined;
      }
      if (node) effect(follow);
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
