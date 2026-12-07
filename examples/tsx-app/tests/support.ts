import { open } from "nsh/test";
import type { App } from "nsh/test";

export function start(screen: string): Promise<App> {
  return open("../App.tsx", { clock: {}, host: { params: { screen } } });
}

export function text(app: App): string {
  return app.texts().join("\n");
}

export function line(app: App, prefix: string): string | undefined {
  return app.texts().find((entry) => entry.startsWith(prefix));
}

export function count(app: App, prefix: string, label: string): number {
  const found = line(app, prefix);
  const match = found?.match(new RegExp(`${label} (\\d+)`));
  if (!match) throw new Error(`no "${label} <n>" in "${found ?? "missing line"}"`);
  return Number(match[1]);
}
