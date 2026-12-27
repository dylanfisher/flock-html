import { element, onClick } from "./dom.ts";
import type { Music, Playing } from "./music.ts";

/** How far an arrow key moves the track, in seconds. */
const KEY_STEP = 5;
/** How often the playhead moves, in milliseconds. */
const MOVE_EVERY = 250;

/** The header's row for music: where to hear it from, what plays, and the track's timeline. */
export class MusicBar {
  readonly #music: Music;
  readonly #sources = element("music-sources", HTMLElement);
  readonly #now = element("music-now", HTMLElement);
  readonly #name = element("music-name", HTMLElement);
  readonly #note = element("music-note", HTMLElement);
  readonly #pulse = element("music-pulse", HTMLElement);
  readonly #timeline = element("timeline", HTMLElement);
  readonly #head = document.createElement("span");
  #length = 0;

  constructor(music: Music) {
    this.#music = music;
    this.#head.className = "head";
    const computer = element("listen-computer", HTMLButtonElement);
    // Missing on phones.
    computer.hidden = !navigator.mediaDevices?.getDisplayMedia;
    onClick(computer, () => this.#try(this.#music.listenToComputer()));
    onClick(
      element("listen-microphone", HTMLButtonElement),
      () => this.#try(this.#music.listenToMicrophone()),
    );
    const file = element("song-file", HTMLInputElement);
    onClick(element("open-song", HTMLButtonElement), () => file.click());
    file.addEventListener("change", () => {
      this.#open(file.files);
      // Or picking the same file again would not count as a change.
      file.value = "";
    });
    onClick(element("music-stop", HTMLButtonElement), () => this.#music.stop());

    addEventListener("dragover", (event) => event.preventDefault());
    addEventListener("drop", (event) => {
      event.preventDefault();
      this.#open(event.dataTransfer?.files);
    });
    this.#timeline.addEventListener("pointerdown", (event) => {
      const { left, width } = this.#timeline.getBoundingClientRect();
      this.#music.seek((event.clientX - left) / width * this.#length);
      this.#move();
    });
    this.#timeline.addEventListener("keydown", (event) => {
      const way = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
      if (!way) return;
      event.preventDefault();
      this.#music.seek(this.#music.seconds + way * KEY_STEP);
      this.#move();
    });
    setInterval(() => this.#move(), MOVE_EVERY);
  }

  show(playing: Playing | undefined): void {
    this.#sources.hidden = playing !== undefined;
    this.#now.hidden = playing === undefined;
    if (!playing) return;
    const { name, track } = playing;
    this.#name.textContent = name;
    this.#say(track ? track.sections ? "" : "reading ahead…" : "heard live");
    this.#length = track?.length ?? 0;
    this.#timeline.hidden = !track;
    this.#timeline.ariaValueMax = String(Math.round(this.#length));
    this.#timeline.replaceChildren(
      ...(track?.sections ?? []).map(({ start, end, energy, drop }) => {
        const part = document.createElement("span");
        part.className = drop > 0 ? "part drop" : "part";
        part.style.flexGrow = String(end - start);
        part.style.height = `${20 + 80 * Math.min(Math.max(energy, 0), 1)}%`;
        return part;
      }),
      this.#head,
    );
    this.#move();
  }

  #open(files: FileList | null | undefined): void {
    const file = files?.[0];
    if (file) this.#try(this.#music.play(file));
  }

  #try(start: Promise<void>): void {
    this.#say("");
    start.catch((error: unknown) => {
      // The viewer closed the browser's box or said no, and knows it.
      if (error instanceof DOMException && error.name === "NotAllowedError") return;
      console.warn(error);
      this.#say(error instanceof Error ? `${error.message}.` : String(error));
    });
  }

  #say(text: string): void {
    this.#note.textContent = text;
  }

  /** Shows that the music is heard. */
  pulse(level: number, kick: number): void {
    this.#pulse.style.opacity = String(0.2 + 0.8 * level);
    this.#pulse.style.scale = String(1 + kick);
  }

  #move(): void {
    if (this.#length === 0) return;
    const { seconds } = this.#music;
    this.#head.style.left = `${100 * Math.min(seconds / this.#length, 1)}%`;
    this.#timeline.ariaValueNow = String(Math.round(seconds));
  }
}
