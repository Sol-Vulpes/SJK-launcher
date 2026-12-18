//! The look this launcher wears: its colours, its backdrop and the cut of its corners.
//! The SJK Launcher wears the sun look (`look/sun.rs`); the JoF Launcher, built with
//! `--features jof`, the JoF look (`look/jof.rs`). Everything else (`theme.rs`, `fx.rs`,
//! the pages) draws with what the chosen one gives, so a look is one file.

#[cfg(not(feature = "jof"))]
#[path = "look/sun.rs"]
mod chosen;

#[cfg(feature = "jof")]
#[path = "look/jof.rs"]
mod chosen;

pub use chosen::*;
