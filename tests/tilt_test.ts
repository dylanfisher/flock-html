import { weight } from "../src/app/tilt.ts";
import { check } from "./check.ts";

/** Whether the weight goes to the side that `x` and `y` point to. */
function goes([right, top]: [number, number], x: number, y: number): boolean {
  return Math.abs(right - x) < 0.01 && Math.abs(top - y) < 0.01;
}

Deno.test("a tipped device has its weight on the low side", () => {
  check(goes(weight(0, 0, 0), 0, 0), "flat on a table");
  check(goes(weight(90, 0, 0), 0, -1), "held upright");
  check(goes(weight(0, 30, 0), 0.5, 0), "right side down");
  check(goes(weight(-30, 0, 0), 0, 0.5), "top down");
});

Deno.test("the low side goes by how the screen is turned", () => {
  // On its left side, the device's own right side is up.
  check(goes(weight(0, -90, 90), 0, -1), "held upright, turned to the left");
  check(goes(weight(0, 90, 270), 0, -1), "held upright, turned to the right");
  check(goes(weight(30, 0, 90), 0.5, 0), "turned to the left, right side down");
});
