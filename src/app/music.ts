import type { Core, Run, Score, Section } from "../core/core.ts";

/** What plays now, for the page to show. */
export interface Playing {
  readonly name: string;
  /** Undefined for sound that is only passing through. */
  readonly track?: {
    readonly length: number;
    /** Undefined until the whole track has been read. */
    readonly sections?: Section[];
  };
}

/** A longer track takes too much memory to read whole, and is heard live instead. */
const LONGEST_READ = 40 * 60;
/** How many seconds are read before the page gets to draw a frame. */
const PART_SECONDS = 4;

/** Lets the flock hear music: the computer's, a microphone's, or a file's. Nothing is sent on. */
export class Music {
  readonly #core: Core;
  readonly #show: (playing: Playing | undefined) => void;
  readonly #audio = new Audio();
  #context: AudioContext | undefined;
  #analyser: AnalyserNode | undefined;
  #fileSource: AudioNode | undefined;
  #liveSource: AudioNode | undefined;
  #stream: MediaStream | undefined;
  #playing: Playing | undefined;
  /** What the run hasn't been told of yet. */
  #change: { score?: Score } | undefined;
  /** Counts the changes, so what a slow one brings late is dropped. */
  #turn = 0;

  constructor(core: Core, show: (playing: Playing | undefined) => void) {
    this.#core = core;
    this.#show = show;
    this.#audio.addEventListener("ended", () => this.stop());
  }

  /** Listens to a tab or the whole computer, which the viewer picks in the browser's own box. */
  async listenToComputer(): Promise<void> {
    const controller = "CaptureController" in globalThis ? new CaptureController() : undefined;
    const options: DisplayMediaStreamOptions & Record<string, unknown> = {
      // Browsers give no sound without a picture.
      video: true,
      audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false },
      systemAudio: "include",
      selfBrowserSurface: "exclude",
      ...(controller && { controller }),
    };
    const stream = await navigator.mediaDevices.getDisplayMedia(options);
    const picture = stream.getVideoTracks()[0]!;
    // Or Chrome would go to a shared tab and leave the flock behind. It takes this only for a tab,
    // and only at once: asking for a small picture above is already too slow.
    if (picture.getSettings().displaySurface === "browser") {
      controller?.setFocusBehavior("no-focus-change");
    }
    // Nobody looks at the picture, so it is as little work as can be.
    picture.applyConstraints({ width: 160, height: 90, frameRate: 1 })
      .catch((error: unknown) => console.warn(error));
    if (stream.getAudioTracks().length === 0) {
      stopTracks(stream);
      throw new Error(
        "That share has no sound. In Chrome or Edge, pick a tab or the entire screen, and turn on its audio switch",
      );
    }
    this.#listen(stream, "Computer audio");
  }

  async listenToMicrophone(): Promise<void> {
    const stream = await navigator.mediaDevices.getUserMedia({
      audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false },
    });
    this.#listen(stream, stream.getAudioTracks()[0]!.label || "Microphone");
  }

  /** Plays a file, and reads it whole at the same time to see what is coming. */
  async play(file: File): Promise<void> {
    this.stop();
    const turn = this.#turn;
    const { context, analyser } = this.#open();
    this.#fileSource ??= context.createMediaElementSource(this.#audio);
    this.#fileSource.connect(analyser);
    analyser.connect(context.destination);
    this.#audio.src = URL.createObjectURL(file);
    const name = file.name.replace(/\.\w+$/, "");
    try {
      await this.#audio.play();
    } catch (error) {
      if (turn !== this.#turn) return;
      this.stop();
      throw new Error(`The browser can’t play ${file.name}`, { cause: error });
    }
    if (turn !== this.#turn) return;
    const length = this.#audio.duration;
    this.#set({ name, track: { length } });
    if (!(length < LONGEST_READ)) return;
    const score = await this.#read(await file.arrayBuffer(), () => turn === this.#turn);
    if (!score) return;
    this.#change = { score };
    this.#set({ name, track: { length, sections: score.sections } });
  }

  stop(): void {
    this.#turn++;
    this.#audio.pause();
    if (this.#audio.src) URL.revokeObjectURL(this.#audio.src);
    this.#audio.removeAttribute("src");
    if (this.#stream) stopTracks(this.#stream);
    this.#stream = undefined;
    this.#liveSource?.disconnect();
    this.#liveSource = undefined;
    this.#fileSource?.disconnect();
    this.#analyser?.disconnect();
    this.#change = {};
    this.#set(undefined);
  }

  /** Holds a file, or lets it go on. Other sound isn't the page's to stop. */
  hold(isHeld: boolean): void {
    if (!this.#playing?.track) return;
    if (isHeld) this.#audio.pause();
    else this.#audio.play().catch((error: unknown) => console.error(error));
  }

  get seconds(): number {
    return this.#audio.currentTime;
  }

  seek(seconds: number): void {
    this.#audio.currentTime = Math.min(Math.max(seconds, 0), this.#audio.duration || 0);
  }

  /** Has `run` hear what plays, `dt` seconds after the last time. */
  step(run: Run, dt: number): void {
    if (this.#change) {
      run.changeMusic(this.#change.score);
      this.#change = undefined;
    }
    const analyser = this.#analyser;
    if (!analyser || !this.#playing) return;
    if (this.#playing.track && this.#audio.paused) return run.hush();
    run.hear(
      (sound) => analyser.getFloatTimeDomainData(sound),
      analyser.context.sampleRate,
      dt,
      this.seconds,
    );
  }

  #listen(stream: MediaStream, name: string): void {
    this.stop();
    const { context, analyser } = this.#open();
    this.#stream = stream;
    this.#liveSource = context.createMediaStreamSource(stream);
    // Not on to the speakers: it is already playing there.
    this.#liveSource.connect(analyser);
    for (const track of stream.getTracks()) {
      track.addEventListener("ended", () => {
        if (this.#stream === stream) this.stop();
      });
    }
    this.#set({ name });
  }

  #open(): { context: AudioContext; analyser: AnalyserNode } {
    this.#context ??= new AudioContext();
    this.#analyser ??= new AnalyserNode(this.#context, {
      fftSize: this.#core.constants.soundLength,
    });
    this.#context.resume().catch((error: unknown) => console.error(error));
    return { context: this.#context, analyser: this.#analyser };
  }

  #set(playing: Playing | undefined): void {
    this.#playing = playing;
    this.#show(playing);
  }

  /** Reads a whole file, or gives up once `isWanted` says no. */
  async #read(bytes: ArrayBuffer, isWanted: () => boolean): Promise<Score | undefined> {
    const sound = await this.#open().context.decodeAudioData(bytes);
    const channels = Array.from(
      { length: sound.numberOfChannels },
      (_, i) => sound.getChannelData(i),
    );
    const length = PART_SECONDS * sound.sampleRate;
    const reading = this.#core.startScore(sound.sampleRate, length);
    for (let start = 0; start < sound.length && isWanted(); start += length) {
      reading.read(channels.map((channel) => channel.subarray(start, start + length)));
      await new Promise((done) => setTimeout(done));
    }
    // Finished even when unwanted, which is what frees it.
    const score = reading.finish();
    if (isWanted()) return score;
    this.#core.dropScore(score);
    return undefined;
  }
}

function stopTracks(stream: MediaStream): void {
  for (const track of stream.getTracks()) track.stop();
}
