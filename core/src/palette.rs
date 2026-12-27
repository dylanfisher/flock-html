/// How the flock's colors lie over its particles. The hues themselves come from the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Palette {
    /// Three hues a third of the wheel apart, which add up to near white where the flock is dense.
    Triad,
    /// Gray, with a few particles in one bright hue.
    Mono,
    /// One hue where the flock is loose and its opposite where it is crowded.
    Duotone,
    /// Neighboring hues, from the slow and loose to the quick and crowded.
    Neighbors,
}

impl Palette {
    pub const ALL: [Self; 4] = [Self::Triad, Self::Mono, Self::Duotone, Self::Neighbors];

    /// Whether it looks nearly gray over the whole flock.
    pub fn is_pale(self) -> bool {
        matches!(self, Self::Triad | Self::Mono)
    }
}
