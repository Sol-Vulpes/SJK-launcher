//! Which launcher this is: the SJK Launcher, or the JoF Launcher built with
//! `--features jof` for the Jedi of Freedom clan. Both do the same; the JoF one
//! wears the clan's look and its green J o F beside every game's logo, and keeps
//! its own settings, tray entry and autostart, so both can live on one computer.

#[cfg(not(feature = "jof"))]
mod chosen {
    pub const NAME: &str = "SJK Launcher";
    /// The program's name in its release archives (`build.ps1`, `build.sh`).
    pub const PROGRAM: &str = "sjk-launcher";
    /// The settings folder's application name (`%APPDATA%\SJK\<this>`).
    pub const FOLDER: &str = "Launcher";
    /// The local port that keeps it to one launcher at a time (`instance.rs`).
    pub const INSTANCE_PORT: u16 = 47613;
    /// Whether the clan's mark stands beside every game's logo (else only beside the
    /// clan's own client).
    pub const CLAN: bool = false;
    pub const ICON: &[u8] = include_bytes!("../assets/launcher-icon.png");
    /// The GitHub repository whose releases this launcher updates itself from.
    pub const REPOSITORY: &str = "Sol-Vulpes/sjk-launcher";
}

#[cfg(feature = "jof")]
mod chosen {
    pub const NAME: &str = "JoF Launcher";
    pub const PROGRAM: &str = "jof-launcher";
    pub const FOLDER: &str = "JoF Launcher";
    pub const INSTANCE_PORT: u16 = 47614;
    pub const CLAN: bool = true;
    pub const ICON: &[u8] = include_bytes!("../assets/jof/launcher-icon.png");
    pub const REPOSITORY: &str = "Sol-Vulpes/sjk-launcher";
}

pub use chosen::*;
