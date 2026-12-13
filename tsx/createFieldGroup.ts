import {
  type DeepKeys,
  type DeepKeysOfType,
  type DeepValue,
  type FieldApi,
  FieldGroupApi,
  type FieldGroupState,
  type FormAsyncValidateOrFn,
  type FormValidateOrFn,
  type StandardSchemaV1,
} from "./vendor/form-core/index.js";
import { type Accessor, cleanup, type JSX } from "nsh";
import type { FormWithExtras } from "./createForm";
import { reactiveState } from "./reactive";
import { type SubscribeProps, subscribe, useStore } from "./store";

export type GroupData<TFormData, TFields> = TFields extends string
  ? NonNullable<DeepValue<TFormData, TFields>>
  : TFields extends object
    ? { [K in keyof TFields]: DeepValue<TFormData, TFields[K] & DeepKeys<TFormData>> }
    : unknown;

export type GroupField<V> = FieldApi<any, any, V, any, any, any, any, any, any, any, any, any, any, any, any, any, any, any, any, any, any, any, any>;

export interface GroupFieldValidators<TData, TName extends DeepKeys<TData>, V = DeepValue<TData, TName>> {
  onMount?: (props: { value: V; fieldApi: GroupField<V> }) => unknown;
  onChange?: (props: { value: V; fieldApi: GroupField<V> }) => unknown;
  onChangeAsync?: (props: { value: V; fieldApi: GroupField<V>; signal: AbortSignal }) => unknown;
  onChangeAsyncDebounceMs?: number;
  onBlur?: (props: { value: V; fieldApi: GroupField<V> }) => unknown;
  onBlurAsync?: (props: { value: V; fieldApi: GroupField<V>; signal: AbortSignal }) => unknown;
  onBlurAsyncDebounceMs?: number;
  onSubmit?: (props: { value: V; fieldApi: GroupField<V> }) => unknown;
  onSubmitAsync?: (props: { value: V; fieldApi: GroupField<V>; signal: AbortSignal }) => unknown;
  onDynamic?: (props: { value: V; fieldApi: GroupField<V> }) => unknown;
  onDynamicAsync?: (props: { value: V; fieldApi: GroupField<V>; signal: AbortSignal }) => unknown;
  onDynamicAsyncDebounceMs?: number;
  onChangeListenTo?: DeepKeys<TData>[];
  onBlurListenTo?: DeepKeys<TData>[];
  schema?: StandardSchemaV1<V, unknown>;
}

export interface GroupFieldProps<TData, TName extends DeepKeys<TData>> {
  name: TName;
  validators?: GroupFieldValidators<TData, TName>;
  children: (field: Accessor<GroupField<DeepValue<TData, TName>>> & Record<string, any>) => JSX.Element;
}

export interface FieldGroupExtras<TFieldGroupData> {
  AppForm: (props: { children?: JSX.Element }) => JSX.Element;
  AppField: <const TName extends DeepKeys<TFieldGroupData>>(props: GroupFieldProps<TFieldGroupData, TName>) => JSX.Element;
  Field: <const TName extends DeepKeys<TFieldGroupData>>(props: GroupFieldProps<TFieldGroupData, TName>) => JSX.Element;
  Subscribe: <TSelected = FieldGroupState<TFieldGroupData>>(
    props: SubscribeProps<FieldGroupState<TFieldGroupData>, TSelected>,
  ) => JSX.Element;
}

export interface FieldGroupInit<TFormData, TFields, TSubmitMeta> {
  form:
    | FormWithExtras<TFormData, any, any, any, any, any, any, any, any, any, any, any>
    | FieldGroupApi<any, any, any, any, any, any, any, any, any, any, any, any, any, any>;
  fields: TFields;
  defaultValues?: GroupData<TFormData, TFields>;
  onSubmitMeta?: TSubmitMeta;
  formComponents?: Record<string, unknown>;
}

export function createFieldGroup<
  TFormData,
  const TFields extends DeepKeysOfType<TFormData, object | null | undefined> | Record<string, DeepKeys<TFormData>>,
  TSubmitMeta = never,
>(
  opts: () => FieldGroupInit<TFormData, TFields, TSubmitMeta>,
): FieldGroupApi<any, any, any, any, any, any, any, any, any, any, any, any, any, any> &
  FieldGroupExtras<GroupData<TFormData, TFields>> {
  const options = opts();
  const api = new FieldGroupApi(options as never);
  const form = (options.form instanceof FieldGroupApi ? options.form.form : options.form) as Record<string, any>;
  const snapshot = useStore(api.store as never);
  const state = reactiveState(snapshot as never, ["meta"]);
  const extended = Object.create(api, { state: { enumerable: true, get: () => state } }) as Record<string, any>;
  extended.AppForm = (props: { children?: JSX.Element }) => form.AppForm(props);
  extended.AppField = (props: unknown) => form.AppField(api.getFormFieldOptions(props as never));
  extended.Field = (props: unknown) => form.Field(api.getFormFieldOptions(props as never));
  extended.Subscribe = (props: SubscribeProps<never, unknown>) => subscribe(api.store as never, props);
  cleanup(api.mount());
  return Object.assign(extended, options.formComponents ?? {}) as never;
}
