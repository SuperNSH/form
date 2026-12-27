export type Rule<T = unknown> = (props: { value: T }) => string | undefined;

export function required(message: string): Rule<unknown> {
  return ({ value }) => (value === null || value === undefined || String(value).trim() === "" ? message : undefined);
}

export function email(message: string): Rule<string> {
  return ({ value }) => (value === "" || /^[^\s@]+@[^\s@.]+(?:\.[^\s@.]+)+$/.test(value) ? undefined : message);
}

function validPort(port: string): boolean {
  return port === "" || (/^[0-9]+$/.test(port) && Number(port) <= 65535);
}

function validAuthority(authority: string): boolean {
  const hostAndPort = authority.slice(authority.lastIndexOf("@") + 1);
  const bracketed = /^\[([0-9a-fA-F:.]+)\](?::(.*))?$/.exec(hostAndPort);
  if (hostAndPort.startsWith("[")) return bracketed !== null && bracketed[1]!.includes(":") && validPort(bracketed[2] ?? "");
  const colon = hostAndPort.indexOf(":");
  const host = colon < 0 ? hostAndPort : hostAndPort.slice(0, colon);
  return host !== "" && !host.startsWith(".") && !/[\[\]<>"\\^|%]/.test(host) && validPort(colon < 0 ? "" : hostAndPort.slice(colon + 1));
}

export function url(message: string): Rule<string> {
  return ({ value }) => {
    if (value === "") return undefined;
    const parts = /^https?:\/\/([^/?#]*)/i.exec(value);
    return !/\s/.test(value) && parts !== null && validAuthority(parts[1]!) ? undefined : message;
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

type FieldRule<T = unknown> = (props: {
  value: T;
  fieldApi: { form: { state: { values: any }; getFieldValue(name: any): unknown } };
}) => string | undefined;

function blank(value: unknown): boolean {
  if (value === null || value === undefined) return true;
  if (typeof value === "string") return value.trim() === "";
  return Array.isArray(value) && value.length === 0;
}

export function matches(other: string, message: string): FieldRule {
  return ({ value, fieldApi }) => (value === fieldApi.form.getFieldValue(other) ? undefined : message);
}

export function requiredWhen<TValues = any>(when: (values: TValues) => boolean, message: string): FieldRule {
  return ({ value, fieldApi }) => (when(fieldApi.form.state.values) && blank(value) ? message : undefined);
}

export function range(lowest: number, highest: number, message: string): Rule<number | string | null> {
  return ({ value }) =>
    value !== null && value !== "" && Number(value) >= lowest && Number(value) <= highest ? undefined : message;
}

export function signedNumber(message: string): Rule<string> {
  return ({ value }) => (value === "" || value === "-" || /^-?(?:0|[1-9][0-9]*)(?:\.[0-9]*)?$/.test(value) ? undefined : message);
}

export function unsignedNumber(message: string): Rule<string> {
  return ({ value }) => (value === "" || /^(?:0|[1-9][0-9]*)$/.test(value) ? undefined : message);
}
