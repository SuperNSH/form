import type { AnyFormApi } from "./vendor/form-core/index.js";
import { type StorageModule, Storage } from "nsh";

export function changedPaths(form: AnyFormApi): string[] {
  return Object.keys(form.state.fieldMeta).filter((path) => form.getFieldMeta(path)?.isDirty === true);
}

export function patch(form: AnyFormApi): Record<string, unknown> {
  return Object.fromEntries(changedPaths(form).map((path) => [path, form.getFieldValue(path)]));
}

export function diagnostics(form: AnyFormApi): Record<string, unknown> {
  const state = form.state;
  const fields = Object.fromEntries(
    Object.keys(state.fieldMeta).map((path) => {
      const meta = form.getFieldMeta(path);
      return [
        path,
        {
          value: form.getFieldValue(path),
          isTouched: meta?.isTouched ?? false,
          isDirty: meta?.isDirty ?? false,
          isValid: meta?.isValid ?? true,
          errors: meta?.errors ?? [],
        },
      ];
    }),
  );
  return {
    values: state.values,
    isDirty: state.isDirty,
    isValid: state.isValid,
    isSubmitting: state.isSubmitting,
    isSubmitted: state.isSubmitted,
    submissionAttempts: state.submissionAttempts,
    errors: state.errors,
    fields,
  };
}

function blank(value: unknown): unknown {
  if (typeof value === "string") return "";
  if (typeof value === "number") return 0;
  if (typeof value === "boolean") return false;
  if (Array.isArray(value)) return [];
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, blank(entry)]));
}

function withoutPath(value: unknown, fallback: unknown, path: string[]): unknown {
  const [head, ...rest] = path;
  if (head === undefined) return fallback === undefined ? blank(value) : fallback;
  if (Array.isArray(value)) {
    const only = /^\d+$/.test(head) ? Number(head) : undefined;
    return value.map((item, index) => {
      const below = Array.isArray(fallback) ? fallback[index] : undefined;
      if (only === undefined) return withoutPath(item, below, path);
      return only === index ? withoutPath(item, below, rest) : item;
    });
  }
  if (typeof value !== "object" || value === null || !Object.hasOwn(value, head)) return value;
  const record = value as Record<string, unknown>;
  const below = (fallback as Record<string, unknown> | undefined)?.[head];
  return { ...record, [head]: withoutPath(record[head], below, rest) };
}

export function saveForm(
  form: AnyFormApi,
  key: string,
  storage: StorageModule = Storage,
  options: { omit?: string[] } = {},
): Promise<void> {
  const values = (options.omit ?? []).reduce<unknown>(
    (kept, path) => withoutPath(kept, form.options.defaultValues, path.split(/[.[\]]/).filter(Boolean)),
    form.state.values,
  );
  return storage.setItem(key, JSON.stringify(values));
}

export async function restoreForm(form: AnyFormApi, key: string, storage: StorageModule = Storage): Promise<boolean> {
  const saved = await storage.getItem(key);
  if (saved === null) return false;
  form.reset(JSON.parse(saved));
  return true;
}
