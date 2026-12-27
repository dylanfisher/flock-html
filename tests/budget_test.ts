import { Budget, MOST_SLICES, openingSlices } from "../src/renderer/budget.ts";
import { check, equal } from "./check.ts";

const FRAME = 1000 / 60;

/** Has `budget` time frames on a GPU that takes `each` milliseconds a slice, until it settles. */
function settle(budget: Budget, each: number, fixed = 1): void {
  for (let frame = 0; frame < 3000; frame++) {
    budget.observe(fixed + each * budget.load.slices, FRAME);
  }
}

Deno.test("a fast GPU opens with everything and a slow one with the least", () => {
  equal(openingSlices(0.3, 4, 0.6), MOST_SLICES);
  equal(openingSlices(9, 4, 30), 1);
});

Deno.test("timings that make no sense still open with a count that can be drawn", () => {
  for (const [small, more] of [[1, 0.5], [0, 0], [100, 1]] as const) {
    const slices = openingSlices(small, 4, more);
    check(slices >= 1 && slices <= MOST_SLICES, `${slices}`);
  }
});

Deno.test("it grows to all a fast GPU can draw", () => {
  const budget = new Budget(1, MOST_SLICES);
  settle(budget, 0.1);
  equal(budget.load, { slices: MOST_SLICES, isCoarse: false });
});

Deno.test("it shrinks until the frames fit, then stays there", () => {
  const budget = new Budget(MOST_SLICES, MOST_SLICES);
  settle(budget, 2);
  const { slices } = budget.load;
  check(1 + 2 * slices <= 0.7 * FRAME, `${slices} slices are too slow`);
  check(slices > 1, "it gave up more than it had to");
  const settled = budget.load;
  settle(budget, 2);
  equal(budget.load, settled);
});

Deno.test("it draws coarser only once there is nothing left to leave out", () => {
  const budget = new Budget(4, MOST_SLICES);
  settle(budget, 30);
  equal(budget.load, { slices: 1, isCoarse: true });
});

Deno.test("a new size gets another chance", () => {
  const budget = new Budget(4, MOST_SLICES);
  settle(budget, 30);
  budget.reset(8);
  settle(budget, 0.1);
  equal(budget.load, { slices: 8, isCoarse: false });
});
