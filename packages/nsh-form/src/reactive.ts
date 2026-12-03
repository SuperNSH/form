import { type Accessor, computed, untracked } from "nsh";

export function reactiveState<T extends object>(source: Accessor<T>, nested: readonly string[] = []): T {
  const result: Record<string, unknown> = {};
  for (const key of Object.keys(untracked(source))) {
    const memo = computed(() => (source() as Record<string, unknown>)[key]);
    const child = nested.includes(key) ? reactiveState(memo as Accessor<object>) : undefined;
    Object.defineProperty(result, key, {
      enumerable: true,
      get: () => child ?? memo(),
    });
  }
  return result as T;
}
