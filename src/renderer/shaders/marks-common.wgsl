// What the steering writes and the marks' pass reads.

// The pixel of a dot that isn't drawn, past any frame.
const noPixel = 0xffffffffu;

// One of the few particles drawn as a line, its ends in clip space.
struct Streak { head: vec4f, tail: vec4f, color: vec4f }
