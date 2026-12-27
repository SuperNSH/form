---
title: Rust & TSX API
summary: The public exports of nsh-form.
---

## TSX (`"nsh-form"`)

### NSH adapter

`Field`, `FormGroup`, `calendarProps`, `changedPaths`, `checkboxProps`, `colorPickerProps`, `comboboxProps`, `createField`, `createFieldGroup`, `createForm`, `createFormGroup`, `createFormHook`, `createFormHookContexts`, `datePickerProps`, `diagnostics`, `editorProps`, `email`, `focusFirstInvalid`, `inputProps`, `max`, `maxLength`, `min`, `minLength`, `numberInputProps`, `oneOf`, `otpInputProps`, `patch`, `pattern`, `radioProps`, `required`, `restoreForm`, `richEditorProps`, `saveForm`, `selectProps`, `sliderProps`, `slug`, `switchProps`, `timeFieldProps`, `toggleButtonProps`, `toggleProps`, `url`, `useField`, `useFieldGroup`, `useForm`, `useFormGroup`, `useSelector`, `useStore`, `uuid`

Types: `AppFormApi`, `FieldAccessor`, `FieldComponent`, `FieldComponentProps`, `FieldComponents`, `FieldGroupExtras`, `FieldGroupInit`, `FormExtras`, `FormGroupComponent`, `FormGroupProps`, `FormWithExtras`, `GroupApi`, `Rule`, `StoreLike`, `SubscribeProps`, `WithFieldGroupProps`, `WithFormProps`

### From @tanstack/form-core

`FieldApi`, `FieldGroupApi`, `FormApi`, `FormGroupApi`, `concatenatePaths`, `createFieldMap`, `deepCopy`, `defaultValidationLogic`, `deleteBy`, `determineFieldLevelErrorSourceAndValue`, `determineFormLevelErrorSourceAndValue`, `evaluate`, `formEventClient`, `formOptions`, `functionalUpdate`, `getAsyncValidatorArray`, `getBy`, `getDefaultFormGroupMeta`, `getSyncValidatorArray`, `isFieldInGroup`, `isGlobalFormValidationError`, `isNonEmptyArray`, `isStandardSchemaValidator`, `makePathArray`, `mergeAndUpdate`, `mergeForm`, `mergeOpts`, `mutateMergeDeep`, `revalidateLogic`, `setBy`, `standardSchemaValidators`, `throttleFormState`

Types: `AllObjectKeys`, `AllTupleKeys`, `AnyBaseFormState`, `AnyDeepKeyAndValue`, `AnyFieldApi`, `AnyFieldGroupApi`, `AnyFieldLikeMeta`, `AnyFieldLikeMetaBase`, `AnyFieldMeta`, `AnyFormApi`, `AnyFormGroupApi`, `AnyFormGroupMeta`, `AnyFormOptions`, `AnyFormState`, `ArrayAccessor`, `ArrayDeepKeyAndValue`, `AsyncValidator`, `BaseFormOptions`, `BaseFormState`, `BroadcastFormApi`, `BroadcastFormId`, `BroadcastFormState`, `BroadcastFormSubmissionState`, `DeepKeyAndValueArray`, `DeepKeyAndValueObject`, `DeepKeyAndValueTuple`, `DeepKeys`, `DeepKeysAndValues`, `DeepKeysAndValuesImpl`, `DeepKeysOfType`, `DeepRecord`, `DeepValue`, `DerivedFormState`, `EventClientEventMap`, `EventClientEventNames`, `ExtractGlobalFormError`, `FieldApiOptions`, `FieldAsyncValidateOrFn`, `FieldErrorMapFromValidator`, `FieldGroupOptions`, `FieldGroupState`, `FieldInfo`, `FieldLikeAPI`, `FieldLikeApiOptions`, `FieldLikeMeta`, `FieldLikeMetaBase`, `FieldLikeMetaDerived`, `FieldLikeOptions`, `FieldLikeState`, `FieldListenerFn`, `FieldListeners`, `FieldOptions`, `FieldValidateAsyncFn`, `FieldValidateFn`, `FieldValidateOrFn`, `FieldValidators`, `FieldsMap`, `FormAsyncValidateOrFn`, `FormGroupApiOptions`, `FormGroupAsyncValidateOrFn`, `FormGroupListenerFn`, `FormGroupListeners`, `FormGroupMeta`, `FormGroupOptions`, `FormGroupState`, `FormGroupStoreState`, `FormGroupValidateAsyncFn`, `FormGroupValidateFn`, `FormGroupValidateOrFn`, `FormGroupValidators`, `FormLikeAPI`, `FormListeners`, `FormListenersPropsField`, `FormListenersPropsGroup`, `FormOptions`, `FormState`, `FormTransform`, `FormValidateAsyncFn`, `FormValidateFn`, `FormValidateOrFn`, `FormValidationError`, `FormValidationErrorMap`, `FormValidator`, `FormValidators`, `GlobalFormValidationError`, `ListenerCause`, `Narrow`, `Nullable`, `ObjectAccessor`, `ObjectDeepKeyAndValue`, `ObjectValue`, `RejectPromiseValidator`, `StandardSchemaV1`, `StandardSchemaV1Issue`, `SyncValidator`, `TStandardSchemaValidatorIssue`, `TStandardSchemaValidatorValue`, `TupleAccessor`, `TupleDeepKeyAndValue`, `UnknownAccessor`, `UnknownDeepKeyAndValue`, `UnwrapFieldAsyncValidateOrFn`, `UnwrapFieldValidateOrFn`, `UnwrapFormAsyncValidateOrFn`, `UnwrapFormValidateOrFn`, `UnwrapOneLevelOfArray`, `UpdateMetaOptions`, `Updater`, `UpdaterFn`, `ValidationCause`, `ValidationError`, `ValidationErrorMap`, `ValidationErrorMapKeys`, `ValidationErrorMapSource`, `ValidationLogicFn`, `ValidationLogicProps`, `ValidationLogicValidatorsFn`, `ValidationMeta`, `ValidationSource`

## Rust (`nsh_form`)

- **Forms**: `use_form`, `use_form_with`, `form_options`, `Form`, `FormOptions`, `FormValidators`, `FormStateSnapshot`, `FormSnapshot`, `FormDiagnostics`, `AllErrors`, `SubmitError`, `SubmitResult`.
- **Fields**: `Field`, `FieldArray`, `FieldMeta`, `FieldPath`, `FieldValidators`, `BindField`, and the macros `field!` and `array_field!`.
- **Validation**: `ValidationCause`, `ValidationError`, `ValidationLogic`, `ValidationTrigger`, `ErrorMap`, `FormValidationResult`, `Schema`, `AsyncSchema`, `SchemaIssue`.
- **Listeners**: `Listeners`, `FieldListeners`, `FormListeners`.
- **`nsh_form::rules`**: `required`, `required_when`, `min_length`, `max_length`, `email`, `url`, `slug`, `uuid`, `pattern`, `matches`, `range`, `min`, `max`, `one_of`, `signed_number`, `unsigned_number`, `Blank`, and `phone` with the `phone` feature.
- **Control bindings**: methods on `Field`, listed in [Arrays, controls and drafts](/form/latest/docs/guides/arrays-and-controls/).

## Source

[src/lib.rs](https://github.com/SuperNSH/form/blob/master/src/lib.rs), [tsx/index.ts](https://github.com/SuperNSH/form/blob/master/tsx/index.ts), [docs/parity.md](https://github.com/SuperNSH/form/blob/master/docs/parity.md).
