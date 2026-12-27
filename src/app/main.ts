import { Core } from "../core/core.ts";
import { Controls } from "./controls.ts";
import { element } from "./dom.ts";
import { Flight } from "./flight.ts";
import { HelpBox } from "./help_box.ts";
import { Music } from "./music.ts";
import { MusicBar } from "./music_bar.ts";
import { loadSettings, saveSettings } from "./settings.ts";
import { Stage } from "./stage.ts";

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

  const flight = new Flight(() => stage?.run, () => help.close());
  const help = new HelpBox(() => stage && { stats: stage.stats, glance: stage.run.glance });
  new Controls(
    {
      togglePause: () => {
        const isPaused = stage?.togglePause() ?? false;
        music.hold(isPaused);
        return isPaused;
      },
      skip: () => stage?.run.skip(),
      change: (changed) => {
        settings = changed;
        saveSettings(settings);
        stage?.apply(settings);
      },
      toggleHelp: () => help.toggle(),
      closeHelp: () => help.close(),
    },
    settings,
    core.constants.sliceLength,
  );

  const start = async (): Promise<void> => {
    starts++;
    stage = await Stage.open(canvas, core, settings, (run, dt) => {
      music.step(run, dt);
      const { glance } = run;
      musicBar.pulse(glance.level, glance.kick);
      flight.show(glance);
    }, (reason) => {
      console.error("the GPU was lost,", reason);
      stage = undefined;
      flight.stop();
      if (starts < MOST_STARTS) start().catch(fail);
      else say("The browser keeps stopping the graphics. Reload the page to try again.");
    });
    // The viewer may have changed them while it started.
    stage.apply(settings);
  };
  await start();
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
  element("help", HTMLElement).hidden = true;
}

main().catch(fail);
