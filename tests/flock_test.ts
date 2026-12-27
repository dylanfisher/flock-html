import { BRIGHT_PEAK } from "../src/renderer/pipelines.ts";
import { check, equal } from "./check.ts";
import { OffscreenFlock, openGpu, SEEDS } from "./offscreen.ts";

const gpu = await openGpu();
const problems: string[] = [];
gpu.device.addEventListener("uncapturederror", (event) => {
  problems.push(event.error.message);
});

/** A test that also fails on any error the GPU reports. */
function gpuTest(name: string, run: () => Promise<void>): void {
  // The device, which the tests share, keeps timers and handles of its own.
  Deno.test({ name, sanitizeOps: false, sanitizeResources: false }, async () => {
    await run();
    await gpu.device.queue.onSubmittedWorkDone();
    equal(problems.splice(0), []);
  });
}

function mean(values: ArrayLike<number>): number {
  return Array.prototype.reduce.call(values, (sum, x) => sum as number + x, 0) as number /
    values.length;
}

/** The particles' places and numbers in an order that doesn't go by where they lie in memory. */
function sorted(places: Float32Array): string[] {
  return Array.from(
    { length: places.length / 4 },
    (_, i) => places.subarray(i * 4, i * 4 + 4).join(),
  ).sort();
}

gpuTest("the flock comes up from black and moves", async () => {
  const flock = new OffscreenFlock(gpu, 5);
  await flock.draw(1);
  const start = await flock.light();
  check(start.every((x, i) => i % 4 === 3 || x < 20), "the first frame isn't black");
  await flock.draw(90);
  const first = await flock.light();
  check(first.filter((x, i) => i % 4 !== 3 && x > 40).length > 1000, "too little is lit");
  await flock.draw(30);
  const second = await flock.light();
  check(mean(first.map((x, i) => Math.abs(x - second[i]!))) > 0.5, "nothing moved");
});

gpuTest("a seed and its steps repeat the flock", async () => {
  const [one, again, other] = [5, 5, 6].map((seed) => new OffscreenFlock(gpu, seed));
  const run = async (flock: OffscreenFlock) => {
    await flock.draw(20);
    return sorted(await flock.places());
  };
  const first = await run(one!);
  check(first.join() === (await run(again!)).join(), "the same seed gave another flock");
  check(first.join() !== (await run(other!)).join(), "another seed gave the same flock");
});

gpuTest("a minute of any shape loses no particle", async () => {
  // All at once: the GPU takes turns, and no run waits for another to be read back.
  await Promise.all(
    Object.entries(SEEDS).map(async ([shape, seed]) => {
      const flock = new OffscreenFlock(gpu, seed);
      await flock.flock.form(60 * 30);
      const places = await flock.places();
      for (let i = 0; i < places.length; i += 4) {
        const far = Math.hypot(places[i]!, places[i + 1]!, places[i + 2]!);
        // Written so that a NaN fails too.
        check(far < 6, `${shape}: particle ${i / 4} is ${far} from the center`);
      }
    }),
  );
});

gpuTest("growing keeps the flock's place, light and older particles", async () => {
  const flock = new OffscreenFlock(gpu, 5);
  await flock.flock.form(200);
  await flock.draw(60);
  const [light, before] = [mean(await flock.light()), await flock.places()];

  flock.flock.resize(5);
  const after = await flock.places();
  equal(after.length, before.length * 5);
  check(after.subarray(0, before.length).every((x, i) => x === before[i]), "older ones changed");
  const numbers = new Set<number>();
  for (let i = 0; i < after.length; i += 4) {
    const from = i % before.length;
    const moved = Math.hypot(
      after[i]! - before[from]!,
      after[i + 1]! - before[from + 1]!,
      after[i + 2]! - before[from + 2]!,
    );
    // Copies of copies, three times over, each up to 0.004 from the last.
    check(moved < 0.0121, `a copy lies ${moved} from its original`);
    if (from === 0) numbers.add(after[i + 3]!);
  }
  // The noise goes by the number, so copies with the same one would never part.
  equal(numbers.size, 5);

  await flock.draw(1);
  const grown = mean(await flock.light());
  check(Math.abs(grown - light) < 0.15 * light, `the light went from ${light} to ${grown}`);
  flock.flock.resize(2);
  equal(flock.flock.count, before.length / 4 * 2);
  await flock.draw(1);
});

gpuTest("a new size of frame is drawn", async () => {
  const small = new OffscreenFlock(gpu, 5, 64, 64);
  await small.draw(70);
  check(mean(await small.light()) > 64, "the small frame is black");
});

gpuTest("a bright screen shows light past white, up to its peak", async () => {
  const flock = new OffscreenFlock(gpu, SEEDS.Clumps, 320, 200, true);
  flock.run.touch(0, 0, 0, true);
  await flock.draw(90);
  const light = new Float16Array((await flock.light()).buffer).filter((_, i) => i % 4 !== 3);
  const brightest = light.reduce((most, x) => Math.max(most, x), 0);
  // The frame's numbers are encoded, as sRGB is.
  const peak = 1.055 * BRIGHT_PEAK ** (1 / 2.4) - 0.055;
  check(brightest > 1 && brightest <= peak, `the brightest is ${brightest}, not in 1 to ${peak}`);
});
