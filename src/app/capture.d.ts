// What TypeScript's own types lack of the Screen Capture API. Only some browsers have it.

declare class CaptureController extends EventTarget {
  setFocusBehavior(behavior: "focus-captured-surface" | "no-focus-change"): void;
}
