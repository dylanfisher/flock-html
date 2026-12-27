import { Core } from "../core/core.ts";
import { compact } from "./compact.ts";
import { Controls } from "./controls.ts";
import { element } from "./dom.ts";
import { HelpBox } from "./help_box.ts";
import { Hints } from "./hints.ts";
import { Keyboard } from "./keyboard.ts";
import { Music } from "./music.ts";
import { MusicBar } from "./music_bar.ts";
import { loadSettings, saveSettings } from "./settings.ts";
import { Stage } from "./stage.ts";
import { Tilt } from "./tilt.ts";
import { Touch } from "./touch.ts";

/** A browser that keeps taking the GPU away gets a message rather than another try. */
const MOST_STARTS = 3;

async function main(): Promise<void> {
  // Missing in browsers without WebGPU, and on pages that aren't served over https.
  if (!("gpu" in navigator)) {
    say(
      "Flock needs WebGPU. Open it over https in a current version of Chrome, Edge, Safari or Firefox.",
    );
    return;
  }
  const core = await Core.load(fetch("core.wasm"));
  const canvas = element("flock", HTMLCanvasElement);
  let settings = loadSettings();
  let stage: Stage | undefined;
  let starts = 0;
  const music = new Music(core, (playing) => musicBar.show(playing));
  const musicBar = new MusicBar(music);

  const help = new HelpBox(() => stage && { stats: stage.stats, glance: stage.run.glance });
  // One box at a time, so neither covers the other.
  const keyboard = new Keyboard({
    run: () => stage?.run,
    resume: () => controls.resume(),
    pickMode: (index) => controls.pickMode(index),
    onOpen: () => help.close(),
  });
  const controls = new Controls(
    {
      togglePause: () => {
        const isPaused = stage?.togglePause() ?? false;
        music.hold(isPaused);
        return isPaused;
      },
      change: (changed) => {
        settings = changed;
        saveSettings(settings);
        stage?.apply(settings);
      },
      toggleHelp: () => {
        if (compact.matches) return hints.tellGestures();
        help.toggle();
        if (help.isOpen) keyboard.close();
      },
      tellGestures: () => hints.tellGestures(),
      toggleKeyboard: () => keyboard.toggle(),
      closeBoxes: () => {
        help.close();
        keyboard.close();
      },
      isHelpOpen: () => help.isOpen,
      onMode: (name) => keyboard.showMode(name),
    },
    settings,
    core.constants.sliceLength,
  );

  const hints = new Hints();
  new Tilt(() => stage?.run, (text) => hints.say(text));
  new Touch(canvas, core.constants.fingers, () => stage?.run, () => controls.resume());

  // With no keys to fly by, the camera moves more by itself, unless the viewer wants less motion.
  const lessMotion = matchMedia("(prefers-reduced-motion: reduce)");
  const roam = () => stage?.run.roam(compact.matches && !lessMotion.matches);
  for (const media of [compact, lessMotion]) media.addEventListener("change", roam);

  const loading = element("loading", HTMLElement);
  const start = async (): Promise<void> => {
    starts++;
    loading.hidden = false;
    stage = await Stage.open(canvas, core, settings, (run, dt) => {
      music.step(run, dt);
      const { glance } = run;
      musicBar.pulse(glance.level, glance.kick);
      keyboard.showMomentum(glance.momentum);
    }, (reason) => {
      console.error("the GPU was lost,", reason);
      stage = undefined;
      if (starts < MOST_STARTS) start().catch(fail);
      else say("The browser keeps stopping the graphics. Reload the page to try again.");
    });
    // The viewer may have changed them while it started.
    stage.apply(settings);
    keyboard.start(stage.run);
    roam();
    loading.hidden = true;
    element("bar", HTMLElement).hidden = false;
  };
  await start();
  if (compact.matches) hints.tellGestures();
}

function fail(error: unknown): void {
  console.error(error);
  say(`Flock can’t draw here: ${error instanceof Error ? error.message : String(error)}.`);
}

/** Shows `text` in place of the flock. */
function say(text: string): void {
  const message = element("message", HTMLElement);
  message.textContent = text;
  message.hidden = false;
  for (const id of ["loading", "hint", "bar"]) element(id, HTMLElement).hidden = true;
  element("help", HTMLElement).hidden = true;
}

main().catch(fail);
