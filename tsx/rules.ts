export type Rule<T = unknown> = (props: { value: T }) => string | undefined;

export function required(message: string): Rule<unknown> {
  return ({ value }) => (value === null || value === undefined || String(value).trim() === "" ? message : undefined);
}

export function email(message: string): Rule<string> {
  return ({ value }) => (value === "" || /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value) ? undefined : message);
}

export function url(message: string): Rule<string> {
  return ({ value }) => {
    if (value === "") return undefined;
    try {
      const parsed = new URL(value);
      return parsed.protocol === "http:" || parsed.protocol === "https:" ? undefined : message;
    } catch {
      return message;
    }
  };
}

export function slug(message: string): Rule<string> {
  return ({ value }) => (value === "" || /^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(value) ? undefined : message);
}

export function uuid(message: string): Rule<string> {
  return ({ value }) =>
    value === "" || /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(value) ? undefined : message;
}

export function minLength(min: number, message: string): Rule<string> {
  return ({ value }) => (value === "" || [...value].length >= min ? undefined : message);
}

export function maxLength(max: number, message: string): Rule<string> {
  return ({ value }) => ([...value].length <= max ? undefined : message);
}

export function min(bound: number, message: string): Rule<number | string | null> {
  return ({ value }) => (value !== null && value !== "" && Number(value) >= bound ? undefined : message);
}

export function max(bound: number, message: string): Rule<number | string | null> {
  return ({ value }) => (value !== null && value !== "" && Number(value) <= bound ? undefined : message);
}

export function pattern(regex: RegExp, message: string): Rule<string> {
  return ({ value }) => (value === "" || new RegExp(regex.source, regex.flags.replace(/[gy]/g, "")).test(value) ? undefined : message);
}

export function oneOf<T>(choices: readonly T[], message: string): Rule<T> {
  return ({ value }) => (choices.includes(value) ? undefined : message);
}
