//! Which launcher this is: the JoF Launcher, the Jedi of Freedom clan's. It wears the
//! clan's look and its green J o F beside every game's logo, and keeps its own
//! settings, tray entry and autostart.
//!
//! This repository is written from the SJK Launcher's (github.com/Sol-Vulpes/sjk-launcher),
//! which builds both launchers from one code; this file is the JoF Launcher's half of
//! that choice.

pub const NAME: &str = "JoF Launcher";
/// The program's name in its release archives (`build.ps1`, `build.sh`).
pub const PROGRAM: &str = "jof-launcher";
/// The settings folder's application name (`%APPDATA%\SJK\<this>`).
pub const FOLDER: &str = "JoF Launcher";
/// The local port that keeps it to one launcher at a time (`instance.rs`).
pub const INSTANCE_PORT: u16 = 47614;
/// Whether the clan's mark stands beside every game's logo.
pub const CLAN: bool = true;
pub const ICON: &[u8] = include_bytes!("../assets/jof/launcher-icon.png");
/// The GitHub repository whose releases this launcher updates itself from.
pub const REPOSITORY: &str = "JediofFreedom/JoF_Launcher";
