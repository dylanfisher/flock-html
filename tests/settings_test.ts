import { DEFAULTS, parseSettings } from "../src/app/settings.ts";
import { equal } from "./check.ts";

Deno.test("settings come back as they were kept", () => {
  for (const slices of ["auto", 1, 16] as const) {
    const settings = { slices, savesPower: true, mood: { energy: 0.2, division: 1 } };
    equal(parseSettings(JSON.stringify(settings)), settings);
  }
});

Deno.test("anything in another shape gives the defaults", () => {
  const texts = [
    null,
    "",
    "{",
    "null",
    "[]",
    "{}",
    '{"slices":17,"savesPower":true}',
    '{"slices":1.5,"savesPower":true}',
    '{"slices":"auto","savesPower":1}',
    '{"slices":"auto","savesPower":true}',
    '{"slices":"auto","savesPower":true,"mood":{"energy":2,"division":0}}',
  ];
  for (const text of texts) equal(parseSettings(text), DEFAULTS);
});
