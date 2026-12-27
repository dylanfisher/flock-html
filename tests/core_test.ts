import { check, equal } from "./check.ts";
import { loadCore, SEEDS } from "./offscreen.ts";

Deno.test("a glance names the shape and reads each value from its own place", async () => {
  const core = await loadCore();
  for (const [shape, seed] of Object.entries(SEEDS)) {
    const { glance } = core.createRun(seed, seed);
    equal([glance.shape, glance.from], [shape, undefined]);
    for (const value of [...Object.values(glance.bars), ...glance.colors.flat()]) {
      check(value >= 0 && value <= 1, `${shape} gives ${value}`);
    }
  }
});

Deno.test("a skip shows both shapes until the ease is over", async () => {
  const run = (await loadCore()).createRun(SEEDS.Haze, 1);
  const step = (seconds: number) => {
    for (let time = 0; time < seconds; time += 0.25) {
      run.step({ dt: 0.25, moves: true, width: 320, height: 200, slices: 1 });
    }
  };
  step(45);
  run.play("Shape", true);
  step(2);
  equal(run.glance.from, "Haze");
  check(run.glance.shape !== "Haze", "the shape is still the old one");
  step(8);
  equal(run.glance.from, undefined);
});
