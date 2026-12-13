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

export function saveForm(form: AnyFormApi, key: string, storage: StorageModule = Storage): Promise<void> {
  return storage.setItem(key, JSON.stringify(form.state.values));
}

export async function restoreForm(form: AnyFormApi, key: string, storage: StorageModule = Storage): Promise<boolean> {
  const saved = await storage.getItem(key);
  if (saved === null) return false;
  form.reset(JSON.parse(saved));
  return true;
}
