import { type AnyFieldApi, type AnyFormApi, type DeepKeys, type DeepValue, FormGroupApi } from "./vendor/form-core/index.js";
import { type Accessor, cleanup, effect, type JSX, split } from "nsh";
import { focusFirstInvalid } from "./bind";
import type { FormWithExtras } from "./createForm";
import type { GroupFieldValidators } from "./createFieldGroup";
import { reactiveState } from "./reactive";
import { useStore } from "./store";
import { recheckAfterEdits } from "./submit";

type GroupInvalid = { groupApi: { form: AnyFormApi; getRelatedFields(): AnyFieldApi[] } };

export type GroupApi<TFormData, TName extends DeepKeys<TFormData>> = FormGroupApi<
  TFormData,
  TName,
  DeepValue<TFormData, TName>,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any,
  any
>;

export interface FormGroupInit<TFormData, TName extends DeepKeys<TFormData>> {
  form: FormWithExtras<TFormData, any, any, any, any, any, any, any, any, any, any, any>;
  name: TName;
  validators?: GroupFieldValidators<TFormData, TName>;
  onSubmitMeta?: unknown;
}

export interface FormGroupProps<TFormData, TName extends DeepKeys<TFormData>> {
  name: TName;
  validators?: GroupFieldValidators<TFormData, TName>;
  children: (group: Accessor<GroupApi<TFormData, TName>>) => JSX.Element;
}

export type FormGroupComponent<TFormData> = <const TName extends DeepKeys<TFormData>>(
  props: FormGroupProps<TFormData, TName>,
) => JSX.Element;

export function createFormGroup<TFormData, const TName extends DeepKeys<TFormData>>(
  opts: () => FormGroupInit<TFormData, TName>,
): Accessor<GroupApi<TFormData, TName>> {
  const withFocus = () => {
    const options = opts() as FormGroupInit<TFormData, TName> & { onGroupSubmitInvalid?: (args: GroupInvalid) => void };
    const onGroupSubmitInvalid = options.onGroupSubmitInvalid;
    return {
      ...options,
      onGroupSubmitInvalid(args: GroupInvalid) {
        focusFirstInvalid(args.groupApi.form, args.groupApi.getRelatedFields());
        onGroupSubmitInvalid?.(args);
      },
    };
  };
  const api = new FormGroupApi(withFocus() as never) as unknown as GroupApi<TFormData, TName>;
  recheckAfterEdits(api, () => (api as unknown as { form: AnyFormApi }).form.state.values);
  cleanup(api.mount());
  effect(() => {
    api.update(withFocus() as never);
  });
  const snapshot = useStore(api.store as never);
  const state = reactiveState(snapshot as never, ["meta"]);
  const group = Object.create(api, { state: { enumerable: true, get: () => state } }) as GroupApi<TFormData, TName>;
  return () => group;
}

export function FormGroup(props: { children: (group: Accessor<unknown>) => JSX.Element; [key: string]: unknown }): JSX.Element {
  const [, options] = split(props, ["children"]);
  const group = createFormGroup(() => options as never);
  return props.children(group as never);
}
