import { expect, open, test } from "nsh/test";
import type { App } from "nsh/test";
import { line, text } from "./support";

function follow(screen: string, control = ""): Promise<App> {
  return open("../Follow.tsx", { clock: {}, host: { params: { screen, control } } });
}

test("f1. every control takes focus on a failed submit and reports its blur", async () => {
  const failed: string[] = [];
  for (const control of ["checkbox", "switch", "toggle", "radio", "select", "combobox", "slider", "calendar", "date", "time", "color"]) {
    const app = await follow("blur", control);
    await app.press("role:button[Save]");
    await app.press("id:other");
    if (!text(app).includes("blurred true")) failed.push(control);
  }
  expect(failed).toEqual([]);
});

test("f2. reset to null empties the code input", async () => {
  const app = await follow("empty");
  await app.type("label:Code", "12");
  await app.press("role:button[Reset]");
  await app.type("label:Code", "3");
  expect(line(app, "values ")).toContain('"otp":"3"');
});

test("f3. reset to null empties the editor", async () => {
  const app = await follow("empty");
  await app.type("id:editor", "12");
  await app.press("role:button[Reset]");
  await app.type("id:editor", "3");
  expect(line(app, "values ")).toContain('"code":"3"');
});

test("f4. reset to null clears the combobox choice", async () => {
  const app = await follow("empty");
  await app.press("text:Pick");
  await app.press("role:option[Swift]");
  await app.press("role:button[Reset]");
  await app.press("text:Pick");
  await app.press("role:option[Rust]");
  expect(line(app, "values ")).toContain('"picked":["rust"]');
});

test("f5. reset to null moves the slider and colour thumbs back and clears the time", async () => {
  const failed: string[] = [];
  for (const label of ["label:Volume", "label:Hue"]) {
    const app = await follow("empty");
    const before = JSON.stringify(app.layout(label));
    await app.drag(label, { x: 60, y: 0 });
    await app.press("role:button[Reset]");
    if (JSON.stringify(app.layout(label)) !== before) failed.push(label);
  }
  const app = await follow("empty");
  await app.type("label:Time", "0930");
  await app.press("role:button[Reset]");
  if (app.texts().includes("09")) failed.push("time");
  expect(failed).toEqual([]);
});

test("f6. reset after typing the default again shows the default", async () => {
  const app = await follow("editor");
  await app.type("id:editor", "!");
  await app.keyboard.press("Backspace");
  await app.type("id:editor", "?");
  expect(line(app, "value ")).not.toBe("value hello");
  await app.press("role:button[Reset]");
  expect(line(app, "value ")).toBe("value hello");
  expect(app.value("id:editor")).toBe("hello");
});

test("f7. an edit during the submit checks does not save the unchecked value", async () => {
  const app = await follow("race");
  await app.type("id:name", "taken");
  await app.press("role:button[Save]");
  await app.type("id:name", "x");
  await app.clock.runFor(3000);
  expect(text(app)).toContain("submitting false");
  expect(text(app)).toContain("saved 0");
});

test("f8. the rules agree with the Rust rules", async () => {
  const app = await follow("rules");
  expect(line(app, "email ")).toBe("email []");
  expect(line(app, "url ")).toBe("url []");
  expect(line(app, "numbers ")).toBe('numbers ["low","high",null,"high"]');
});
