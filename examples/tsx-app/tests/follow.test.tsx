import { expect, open, test } from "nsh/test";
import type { App } from "nsh/test";
import { line, text } from "./support";

function follow(screen: string, control = "", platform: "ios" | "linux" = "ios"): Promise<App> {
  return open("../Follow.tsx", { platform, clock: {}, host: { params: { screen, control } } });
}

test("f1. every control takes focus on a failed submit and reports its blur", async () => {
  const failed: string[] = [];
  for (const control of ["checkbox", "switch", "toggle", "radio", "select", "combobox", "slider", "calendar", "date", "time", "color"]) {
    const app = await follow("blur", control);
    await app.press("role:button[Save]");
    await app.press("role:button[Leave]");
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
  await app.keyboard.press("Escape");
  await app.press("role:button[Reset]");
  await app.press("text:Pick");
  await app.press("role:option[Rust]");
  expect(line(app, "values ")).toContain('"picked":["rust"]');
});

test("f5. reset to null moves the slider back, blackens the colour and clears the time", async () => {
  const failed: string[] = [];
  const slider = await follow("empty");
  const before = JSON.stringify(slider.layout("label:Volume"));
  await slider.drag("label:Volume", { x: 60, y: 0 });
  await slider.press("role:button[Reset]");
  if (JSON.stringify(slider.layout("label:Volume")) !== before) failed.push("slider");
  const colour = await follow("empty");
  await colour.clear("label:Hex");
  await colour.type("label:Hex", "#ff0000");
  await colour.keyboard.press("Enter");
  expect(line(colour, "values ")).toContain('"swatch":"#ff0000');
  await colour.press("role:button[Reset]");
  if (colour.value("label:Hex") !== "#000000") failed.push("colour");
  const time = await follow("empty");
  await time.type("label:Time", "0930");
  await time.press("role:button[Reset]");
  if (time.texts().includes("09")) failed.push("time");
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

test("f7. an edit during the submit checks does not save an unchecked value", async () => {
  const app = await follow("race");
  await app.type("id:name", "take");
  await app.clock!.runFor(2000);
  await app.press("role:button[Save]");
  await app.clock!.runFor(10);
  await app.type("id:name", "n");
  await app.clock!.runFor(5000);
  expect(text(app)).toContain("submitting false");
  expect(text(app)).toContain("saved 0");
});

test("f8. a good value typed during the submit checks is checked before it is saved", async () => {
  const app = await follow("race");
  await app.type("id:name", "ada");
  await app.clock!.runFor(2000);
  await app.press("role:button[Save]");
  await app.clock!.runFor(10);
  await app.type("id:name", "x");
  await app.clock!.runFor(500);
  expect(text(app)).toContain("saved 0");
  await app.clock!.runFor(5000);
  expect(text(app)).toContain("saved 1");
});

test("f9. the rules agree with the Rust rules", async () => {
  const app = await follow("rules");
  expect(line(app, "email ")).toBe("email []");
  expect(line(app, "url ")).toBe("url []");
  expect(line(app, "numbers ")).toBe('numbers ["low","high",null,"high"]');
  expect(line(app, "signed ")).toBe("signed []");
  expect(line(app, "unsigned ")).toBe("unsigned []");
  expect(line(app, "matches ")).toBe('matches ["differ"]');
  expect(line(app, "requiredWhen ")).toBe('requiredWhen ["needed"]');
  expect(line(app, "range ")).toBe('range ["range"]');
});

test("f10. the rich editor follows a reset", async () => {
  const app = await follow("rich");
  await app.type("id:rich", "old");
  expect(line(app, "doc ")).toContain("old");
  await app.press("role:button[Reset]");
  await app.clock!.runFor(500);
  expect(line(app, "doc ")).not.toContain("old");
  expect(line(app, "dirty ")).toBe("dirty false");
  await app.type("id:rich", "new");
  expect(line(app, "doc ")).toContain("new");
  expect(line(app, "doc ")).not.toContain("old");
});

test("f11. a failed step submit focuses its first invalid field", async () => {
  const app = await follow("step");
  await app.press("role:button[Next]");
  await app.keyboard.press("7");
  expect(line(app, "step ")).toBe('step {"name":"7"}');
});

test("f12. a shortcut input follows the form", async () => {
  const app = await follow("shortcut", "", "linux");
  await app.press("label:Shortcut");
  await app.keyboard.press("Control+k");
  expect(line(app, "keys ")).toBe("keys ctrl+k");
  await app.press("role:button[Reset]");
  expect(line(app, "keys ")).toBe("keys ");
  expect(app.texts().join(" ")).not.toContain("Ctrl+K");
});

test("f13. a saved draft leaves out the secrets", async () => {
  const app = await follow("draft");
  await app.press("role:button[Fill]");
  await app.press("role:button[Save]");
  await app.waitUntil(() => (app.storage().secret ?? "").includes("visa"), { timeout: 2000 });
  expect(JSON.parse(app.storage().secret ?? "")).toEqual({
    user: "ada",
    password: "",
    cards: [{ name: "visa", cvv: "" }],
  });
});

test("f14. an old draft loses its secrets when it is restored", async () => {
  const app = await open("../Follow.tsx", {
    clock: {},
    host: { params: { screen: "draft" } },
    storage: { secret: JSON.stringify({ user: "bo", password: "hunter2", cards: [{ name: "visa", cvv: "999" }] }) },
  });
  const clean = { user: "bo", password: "", cards: [{ name: "visa", cvv: "" }] };
  await app.press("role:button[Restore]");
  await app.waitUntil(() => (line(app, "values ") ?? "").includes("visa"), { timeout: 2000 });
  expect(JSON.parse((line(app, "values ") ?? "").slice("values ".length))).toEqual(clean);
  expect(JSON.parse(app.storage().secret ?? "")).toEqual(clean);
  await app.press("role:button[Save]");
  await app.clock!.runFor(500);
  expect(JSON.parse(app.storage().secret ?? "")).toEqual(clean);
});

test("f15. an edit during the save stays dirty", async () => {
  const app = await follow("save");
  await app.type("label:Name", "a");
  await app.press("role:button[Save]");
  await app.clock!.runFor(10);
  await app.type("label:Name", "b");
  await app.clock!.runFor(2000);
  expect(text(app)).toContain("done true");
  expect(text(app)).toContain("dirty true");
});
