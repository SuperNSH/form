import { type Accessor, cleanup, computed, type JSX, signal } from "nsh";

export interface StoreLike<T> {
  readonly state: T;
  subscribe(listener: (value: T) => void): { unsubscribe(): void };
}

export function useStore<T, S = T>(store: StoreLike<T>, selector?: (state: T) => S): Accessor<S> {
  const snapshot = signal(store.state, { equals: false });
  const subscription = store.subscribe(() => snapshot.set(store.state));
  cleanup(() => subscription.unsubscribe());
  return computed(() => (selector ? selector(snapshot()) : (snapshot() as unknown as S)));
}

export interface SubscribeProps<TState, TSelected> {
  selector?: (state: TState) => TSelected;
  children: ((state: Accessor<TSelected>) => JSX.Element) | JSX.Element;
}

export function subscribe<TState, TSelected>(
  store: StoreLike<TState>,
  props: SubscribeProps<TState, TSelected>,
): JSX.Element {
  const data = useStore(store, props.selector);
  const children = props.children;
  return typeof children === "function" ? (children as (state: Accessor<TSelected>) => JSX.Element)(data) : children;
}
