type Check = (cause: never, options?: never) => unknown;

interface Submittable {
  validateAllFields: (cause: never) => Promise<unknown>;
  validate: Check;
}

export function recheckAfterEdits(api: object, values: () => unknown): void {
  const target = api as Submittable;
  const fields = target.validateAllFields;
  const whole = target.validate;
  let checked: unknown;
  target.validateAllFields = (cause) => {
    checked = values();
    return fields(cause);
  };
  target.validate = (cause, options) => {
    if ((cause as string) !== "submit") return whole(cause, options);
    return (async () => {
      for (;;) {
        const result = await whole(cause, options);
        if (values() === checked) return result;
        checked = values();
        await fields(cause);
      }
    })();
  };
}
