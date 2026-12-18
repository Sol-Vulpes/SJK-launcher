# JoF Launcher

The Jedi of Freedom clan's launcher for Jedi Academy. It installs, updates and starts
[Sun JK](https://github.com/Sol-Vulpes/SJK) and
[JoF EternalJK](https://github.com/JediofFreedom/JoF_EJK), and downloads JoF's maps,
skins and packs.

- **Games:** each game's page shows the version you play and the newest release on
  GitHub. Install, update or switch to any listed release, then press the green
  button. Archives are checked against GitHub's SHA-256 before they are extracted
  into `GameData`. Sun JK is in beta: its page says so and has **Join the SJK
  Discord**, where bugs and ideas go; JoF EternalJK's has **JoF forums**. Under each
  page, JoF content and the Sith cloud say how many files are still to download; the
  pointer over one lists what is missing, group by group.
- **JoF content:** JoF's maps, skins, hilts and packs from JoF Cloud (then jofhub.eu).
  Pick the groups you want; files go in `GameData/SJK/jof`, the folder Sun JK's own JoF
  content card uses. Files already in `GameData/base` are recognised and not fetched
  again.
- **Sith cloud:** a second content server with its own maps and skins; its files go
  in `GameData/base`. Only files the launcher downloaded from it are ever removed.
- **PK3s:** every PK3 in `GameData`, searched by name and by the files inside. Each
  shows what it holds, its safety scan and which PK3s it replaces files of. Turn one
  off, delete it, or remove single files from it (the original is kept as a backup).
- **Servers:** Jedi Academy's servers from the usual masters, with map, game type,
  mod, players and ping. Star your favourites (shared with Sun JK's browser), see who
  plays, and **Join**.
- **SJK chat:** the chat Sun JK and JoF EternalJK players share, in a window of its
  own. You are the same player as in the game.
- **Doctor and Tools:** checks of the install with fixes, the folders and files the
  games keep, and a crash window with the last lines when a game goes down.
- **Tray and autostart:** closing the window keeps the launcher in the tray; *Start
  with my computer* runs it hidden at login. It checks for new versions every few
  hours and can install them by itself while no game runs.
- **Updates itself** from this repository's releases, checked against GitHub's
  SHA-256 before the new program replaces the running one.

`GameData` is found in Steam's libraries, or picked with **Change…** in Settings.
Settings live in the platform config folder (`%APPDATA%\SJK\JoF Launcher` on Windows).

## The look

The clan board's graphite ground and cool grey text, the logo's green for what is
chosen and the one main action. On a game's page the game's logo stands in a light of
its own with the clan's J o F at its side, green shafts crossing the window on the
J o F's diagonal. Corners are cut on that same diagonal instead of rounded. All of it
is one file, `src/look.rs`.

## Where the code comes from

The JoF Launcher and the [SJK Launcher](https://github.com/Sol-Vulpes/sjk-launcher) are
one code with two looks. This repository holds the JoF Launcher alone and is written
from that one by its `scripts/export_jof.py`: changes are made there and exported here,
so a fix reaches both. Issues about the JoF Launcher are welcome here.

## Build

```
./build.ps1          # Windows: build and pack into dist/
sh build.sh          # Linux and macOS
```

Add `-Test` / `--test` to run the tests first. If Windows refuses to run the script, use
`powershell -ExecutionPolicy Bypass -File build.ps1`. Linux needs
`libgtk-3-dev libxdo-dev libayatana-appindicator3-dev` for the tray.

To release, set the version in `Cargo.toml`, then push a tag `v<version>` (or use
*Run workflow* on the Build action and type the version). The action tests and builds on
all three OSes and publishes a GitHub release with the archives.

Debug builds take screenshots with `SJK_LAUNCHER_SHOT=<file.bmp>` (and
`SJK_LAUNCHER_TAB`, `SJK_LAUNCHER_WAIT`): such a run draws off the screen, with no tray
icon, and saves and installs nothing.

## Licence

GPL-2.0-only (`LICENSE`). The fonts, Rajdhani and Exo 2, are under the SIL Open Font
License (`assets/fonts/*-OFL.txt`).
