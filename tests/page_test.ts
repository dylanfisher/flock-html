/// <reference lib="deno.ns" />
// Drives the built page in Chrome, whose shader compiler refuses things that Deno's lets through.

import { check, equal } from "./check.ts";

const CHROME = Deno.env.get("CHROME") ??
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
/** The page is up in under a second on the Mac it was made on. */
const LONGEST_WAIT = 20_000;

/** Asks `find` until it gives something. */
async function until<T>(what: string, find: () => Promise<T | undefined | false>): Promise<T> {
  const start = performance.now();
  while (performance.now() - start < LONGEST_WAIT) {
    const found = await find();
    if (found) return found;
    await new Promise((done) => setTimeout(done, 50));
  }
  throw new Error(`waited too long for ${what}`);
}

/** The first line of a process's output that matches. */
async function line(stream: ReadableStream<Uint8Array>, pattern: RegExp): Promise<string> {
  const decoder = new TextDecoder();
  let text = "";
  for await (const part of stream) {
    text += decoder.decode(part, { stream: true });
    const found = pattern.exec(text);
    if (found) return found[1]!;
  }
  throw new Error(`the process ended without ${pattern}: ${text}`);
}

/** One page over Chrome's DevTools protocol. */
class Page {
  readonly problems: string[] = [];
  readonly #socket: WebSocket;
  readonly #waiting = new Map<number, (result: Record<string, unknown>) => void>();
  #sent = 0;

  private constructor(socket: WebSocket) {
    this.#socket = socket;
    socket.onmessage = ({ data }) => {
      const { id, method, params, result, error } = JSON.parse(data);
      if (id) this.#waiting.get(id)?.(result ?? { error });
      const isError = method === "Runtime.exceptionThrown" ||
        (method === "Runtime.consoleAPICalled" && params.type === "error");
      if (isError) this.problems.push(JSON.stringify(params));
    };
  }

  static async open(address: string): Promise<Page> {
    const socket = new WebSocket(address);
    await new Promise((done, fail) => {
      socket.onopen = done;
      socket.onerror = fail;
    });
    const page = new Page(socket);
    await page.send("Runtime.enable");
    return page;
  }

  send(method: string, params = {}): Promise<Record<string, unknown>> {
    const id = ++this.#sent;
    this.#socket.send(JSON.stringify({ id, method, params }));
    return new Promise((done) => this.#waiting.set(id, done));
  }

  async run<T>(expression: string): Promise<T> {
    const { result } = await this.send("Runtime.evaluate", { expression, returnByValue: true });
    return (result as { value: T }).value;
  }

  async hold(key: string, code = ""): Promise<void> {
    const text = key.length === 1 ? key : "";
    await this.send("Input.dispatchKeyEvent", { type: "keyDown", key, code, text });
  }

  async release(key: string, code = ""): Promise<void> {
    await this.send("Input.dispatchKeyEvent", { type: "keyUp", key, code });
  }

  async press(key: string, code = ""): Promise<void> {
    await this.hold(key, code);
    await this.release(key, code);
  }

  close(): void {
    this.#socket.close();
  }
}

async function withPage(drive: (page: Page) => Promise<void>): Promise<void> {
  const profile = await Deno.makeTempDir();
  const server = new Deno.Command("deno", {
    args: ["run", "--allow-net=127.0.0.1", "--allow-read=dist", "scripts/serve.ts", "0"],
    stdout: "piped",
    stderr: "inherit",
  }).spawn();
  const chrome = new Deno.Command(CHROME, {
    args: [
      "--headless=new",
      "--remote-debugging-port=0",
      `--user-data-dir=${profile}`,
      "--no-first-run",
      "--window-size=1000,700",
      "--mute-audio",
      // The test drops its song by script, which Chrome doesn't take for a gesture.
      "--autoplay-policy=no-user-gesture-required",
    ],
    stdout: "null",
    stderr: "piped",
  }).spawn();
  try {
    const [site, devtools] = await Promise.all([
      line(server.stdout, /(http:\/\/127\.0\.0\.1:\d+)/),
      line(chrome.stderr, /ws:\/\/(127\.0\.0\.1:\d+)/),
    ]);
    const made = await fetch(`http://${devtools}/json/new?${site}`, { method: "PUT" });
    const page = await Page.open((await made.json()).webSocketDebuggerUrl);
    await drive(page);
    equal(page.problems, []);
    page.close();
  } finally {
    for (const process of [chrome, server]) process.kill();
    await Promise.all([chrome.status, server.status]);
    await Deno.remove(profile, { recursive: true });
  }
}

Deno.test({
  name: "the page opens with its help box and draws, and its keys work",
  // Cancelling a killed process's output can finish after the test does.
  sanitizeOps: false,
  sanitizeResources: false,
}, async () => {
  await withPage(async (page) => {
    const stats = (pattern: RegExp) =>
      until(`stats like ${pattern}`, async () => {
        const text = await page.run<string>("document.getElementById('stats')?.textContent ?? ''");
        check(page.problems.length === 0, page.problems.join("\n"));
        return pattern.test(text) && text;
      });
    const shapeText = () => page.run<string>("document.getElementById('shape').textContent");
    const isHidden = () => page.run<boolean>("document.getElementById('help').hidden");

    await stats(/ particles · [1-9]\d* fps/);
    equal(await isHidden(), false);
    await until("the shape's name", () => page.run("document.getElementById('shape').textContent"));
    equal(await page.run("document.querySelectorAll('#bars [aria-valuenow]').length"), 5);
    await page.press("?");
    equal(await isHidden(), true);
    await page.press("?");
    equal(await isHidden(), false);

    await page.press(" ");
    await stats(/· still/);
    await page.press(" ");
    await stats(/ fps/);

    // The mouse plays the flock, and so sets a paused one off, in a wide window too.
    const mouse = (type: string, button: string, clickCount: number) =>
      page.send("Input.dispatchMouseEvent", { type, button, clickCount, x: 700, y: 350 });
    for (const button of ["left", "right"]) {
      await page.press(" ");
      await stats(/· still/);
      await mouse("mousePressed", button, 1);
      await mouse("mouseReleased", button, 1);
      await stats(/ fps/);
    }
    await until("the shape to be at rest", async () => !(await shapeText()).includes("→"));
    for (const count of [1, 2]) {
      await mouse("mousePressed", "left", count);
      await mouse("mouseReleased", "left", count);
    }
    await until("a new shape", async () => (await shapeText()).includes("→"));

    const pressed = () =>
      page.run("document.querySelector('#modes [aria-pressed=true]')?.textContent");
    equal(await pressed(), "Roaming 3");
    await page.press("5", "Digit5");
    equal(await pressed(), "Hunted 5");
    const shows = (id: string) => page.run<boolean>(`!document.getElementById("${id}").hidden`);
    // Playing a key opens the diagram in place of the help box, and the other way round.
    equal([await shows("keyboard"), await shows("help")], [true, false]);
    await page.press("?");
    equal([await shows("keyboard"), await shows("help")], [false, true]);
    await until(
      "a predator",
      () => page.run("document.getElementById('happenings').textContent.includes('predators')"),
    );

    const isShown = () =>
      page.run<boolean>(
        "getComputedStyle(document.getElementById('controls')).visibility === 'visible'",
      );
    equal(await isShown(), false);
    const move = (y: number) =>
      page.send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 500, y });
    // The header would cover the help box, so it waits until that is closed.
    await move(20);
    equal(await isShown(), false);
    await page.press("Escape");
    await move(21);
    await until("the header", isShown);
    await move(500);
    await until("the header to go", async () => !(await isShown()));

    const isDown = (part: string) =>
      page.run<boolean>(`document.querySelector('[data-part="${part}"]').matches(".down")`);
    await page.hold("k", "KeyK");
    await page.hold("r", "KeyR");
    equal([await isDown("Squeeze"), await isDown("Red"), await isDown("Kick")], [
      true,
      true,
      false,
    ]);
    await page.release("k", "KeyK");
    await page.release("r", "KeyR");
    equal([await isDown("Squeeze"), await isDown("Red")], [false, false]);

    const isAuto = () => page.run("document.getElementById('auto-camera').ariaPressed");
    equal(await isAuto(), "true");
    // Above the diagram, which is open.
    const scroll = () =>
      page.send("Input.dispatchMouseEvent", {
        type: "mouseWheel",
        x: 700,
        y: 200,
        deltaX: 0,
        deltaY: 100,
      });
    for (const move of [() => page.press("w", "KeyW"), scroll]) {
      await move();
      await until("the viewer to have the camera", async () => await isAuto() === "false");
      await page.press("z", "KeyZ");
      await until("the camera to go its own way", async () => await isAuto() === "true");
    }
    await page.press("?");

    // A quiet hum with ten seconds of kicks at the start and at the end.
    await page.run(`{
      const rate = 8000, seconds = 36;
      const wave = new DataView(new ArrayBuffer(44 + rate * seconds));
      const words = [0x52494646, 0, 0x57415645, 0x666d7420, 0, 0, 0, 0, 0, 0x64617461];
      words.forEach((word, i) => wave.setUint32(4 * i, word));
      wave.setUint32(4, 36 + rate * seconds, true);
      wave.setUint32(16, 16, true);
      wave.setUint16(20, 1, true);
      wave.setUint16(22, 1, true);
      wave.setUint32(24, rate, true);
      wave.setUint32(28, rate, true);
      wave.setUint16(32, 1, true);
      wave.setUint16(34, 8, true);
      wave.setUint32(40, rate * seconds, true);
      for (let i = 0; i < rate * seconds; i++) {
        const t = i / rate, since = t % 0.5, isFull = t < 12 || t >= 24;
        const kick = isFull ? Math.sin(345 * since) * Math.exp(-14 * since) : 0;
        wave.setUint8(44 + i, 128 + 90 * kick + 6 * Math.sin(2764 * t));
      }
      const data = new DataTransfer();
      data.items.add(new File([wave], "A song.wav", { type: "audio/wav" }));
      dispatchEvent(new DragEvent("drop", { dataTransfer: data, cancelable: true }));
    }`);
    await until(
      "the song's drop",
      () =>
        page.run(
          "document.querySelectorAll('#timeline .part').length === 3 && " +
            "document.querySelectorAll('#timeline .drop').length === 1",
        ),
    );
    equal(await page.run("document.getElementById('music-name').textContent"), "A song");
    const seconds = () =>
      page.run<number>("Number(document.getElementById('timeline').ariaValueNow)");
    await until("the song to play", async () => await seconds() >= 1);
    await page.run("document.getElementById('music-stop').click()");
    equal(await page.run("document.getElementById('music-now').hidden"), true);

    await page.run(`{
      const menu = document.getElementById("particles");
      menu.value = "1";
      menu.dispatchEvent(new Event("change"));
    }`);
    await stats(/^250 thousand particles · [1-9]\d* fps/);
  });
});

Deno.test({
  name: "on a phone the page has a sheet and takes gestures",
  sanitizeOps: false,
  sanitizeResources: false,
}, async () => {
  await withPage(async (page) => {
    await page.send("Emulation.setDeviceMetricsOverride", {
      width: 390,
      height: 700,
      deviceScaleFactor: 2,
      mobile: true,
    });
    await page.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
    const isSeen = (id: string) =>
      page.run<boolean>(
        `document.getElementById("${id}").checkVisibility({ visibilityProperty: true })`,
      );
    const touch = (type: string, ...at: [number, number][]) =>
      page.send("Input.dispatchTouchEvent", {
        type,
        touchPoints: at.map(([x, y], id) => ({ x, y, id })),
      });
    const tap = async (id: string) => {
      const [x, y] = await page.run<[number, number]>(`{
        const { x, y, width, height } = document.getElementById("${id}").getBoundingClientRect();
        [x + width / 2, y + height / 2];
      }`);
      await touch("touchStart", [x, y]);
      await touch("touchEnd");
    };

    await until("the hint", () => isSeen("hint"));
    equal([await isSeen("loading"), await isSeen("help"), await isSeen("controls")], [
      false,
      false,
      false,
    ]);

    // Touching the flock plays it and brings nothing up.
    await touch("touchStart", [150, 300]);
    await touch("touchStart", [150, 300], [250, 300]);
    for (let i = 1; i <= 10; i++) {
      await touch("touchMove", [150 - 14 * i, 300], [250 + 13 * i, 300]);
    }
    await touch("touchEnd");
    equal(await isSeen("controls"), false);
    await until(
      "the split",
      () => page.run("document.getElementById('happenings').textContent.includes('splitting up')"),
    );

    await tap("menu");
    await until(
      "the sheet at the bottom",
      () => page.run("document.getElementById('controls').getBoundingClientRect().bottom === 700"),
    );
    const isAuto = () => page.run("document.getElementById('auto-camera').ariaPressed");
    equal([await isSeen("auto-camera"), await isAuto()], [true, "true"]);
    await tap("auto-camera");
    await until("the camera to stay", async () => await isAuto() === "false");
    await touch("touchStart", [195, 40]);
    await touch("touchEnd");
    await until("the sheet to go", async () => !(await isSeen("controls")));
  });
});
