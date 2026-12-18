# SJK Launcher

A small launcher for Jedi Academy that installs, updates and starts
[Sun JK](https://github.com/Sol-Vulpes/SJK) and
[JoF EternalJK](https://github.com/JediofFreedom/JoF_EJK), and downloads JoF content.

- **Games:** each card shows the version you play and the newest release on GitHub.
  Install, update or switch to any listed release, then hit the big **PLAY**. Archives
  are checked against GitHub's SHA-256 before they're extracted into `GameData`.
  Sun JK comes first in both launchers. Each page shows its game's logo (Sun JK's
  starburst; EternalJK's JK, from JoF EternalJK's own icon, with the clan's J o F
  beside it). Sun JK's page says it is in **Beta** and has **Join the SJK Discord**,
  where bugs and ideas go; JoF EternalJK's has **JoF forums**. Under each page, JoF
  content and the Sith cloud say how many files and how much is still to download;
  the pointer over one lists what is missing, group by group, and a click opens it.
- **JoF content:** JoF's maps, skins, hilts and packs from JoF Cloud (then jofhub.eu),
  using SJK's own `sjk-jof-content` crate. Files go in `GameData/SJK/jof`, the same
  folder SJK's JoF content card uses; SJK loads them with *Use JoF content* on. Files
  JoF's launcher already put in `GameData/base` are recognised and not fetched again.
- **Sith cloud:** our own content server (`sith-cloud/`, on the VPS). Same manifest
  format and checks; its files go straight into `GameData/base` so SJK and EternalJK
  both load them. Only files the launcher downloaded from it are ever removed. The
  optional SJK extras pack (`unofficial_sjk_extras.pk3`, in the `extras` group) also
  has a switch of its own at the top of the tab. SJK itself has the same server on its
  Sith cloud card (`sith.downloads`), sharing the launcher's record of what it fetched.
- **SJK chat:** *Chat* in the header (or *SJK chat* in the tray) opens SJK's chat in a
  window of its own, using SJK's `sjk-identity` crate. You are the same player as in
  SJK: the launcher reads `GameData/SJK/identity.key`, `cl_hubUrl` and your `name` from
  SJK's settings, and never makes or changes the key (start SJK once if you have
  none). It follows SJK's chat switch and your muted players (`chat-mutes.txt`). It
  reads the chat only while the window is open, and pauses while a game started from
  the launcher runs, since the game reads it then. Messages go out as
  `SJKLauncher/<version>`, which the hub marks `launcher` so SJK shows the launcher's
  icon beside them. Lines from one player a few minutes apart share one name row
  (name, tick, Staff, age); links open with a click; a right click copies the
  message, the link or the name; lines that name you are lit. Enter sends and the
  field keeps the cursor. The list stays on the newest line unless you scroll up,
  then *n new messages* brings you back down. Messages that came while the window
  was behind count on the header's *Chat* and in the window's title. It wears the
  launcher's look: SJK's chat gold in the SJK Launcher, the JoF look's light text in
  the JoF one.
- **PK3s:** every PK3 in `GameData` (each mod folder, SJK's folder and its JoF
  content), searched by name and by the files inside them: type `kyle` and see every
  PK3 with a file matching it. Each shows what it holds (maps, player models, sabers,
  sounds…), its safety scan, and which PK3s of its folder it replaces files of (the
  game uses the copy in the PK3 last by name). Turn PK3s off (renamed to
  `name.pk3.off`, which the games skip, and back with one click) or delete them, one
  or all those ticked. A file JoF content or the Sith cloud put there is unchosen there
  too, so it doesn't come back. Files inside a PK3 can be ticked (or all those a filter
  shows) and removed: the PK3 is written again without them, the original kept in the
  launcher's `pk3-backups` folder (Tools tab) and put back with one click. The games' own files (Jedi Academy's `assets0-3`,
  SJK's and EternalJK's folders) are listed but stay.
- **Servers:** Jedi Academy's servers, from the same masters as SJK's browser
  (`master.jkhub.org`, `master.ouned.de`) and asked with SJK's own `sjk-network` crate:
  name, map, game type, mod, human players/slots (bots as `+n`) and ping, the most
  human players first. Empty servers are hidden unless *Empty servers* is ticked;
  *With SJK players* and *Favourites* narrow the list, and the search finds a
  name, map, mod or address. The star shares SJK's favourites
  (`GameData/SJK/favorites.json`, read and written as SJK's browser does). Click a
  server for its players (`getstatus`): SJK players carry their tick, emoji and
  picture, from the SJK hub's public `GET /v1/presence?server=` (the hub of SJK's
  `cl_hubUrl`). **Join** starts Sun JK with `--connect HOST:PORT`; it is greyed out
  while a game started from the launcher runs. The list asks by hand (*Refresh*, at
  most every 5 s) and by itself every minute, only while the tab is open and the
  window shows: never from the tray, never while a game started from here runs. The
  hub is asked only for servers with human players, at most 90 times a minute (it
  allows 120 per address).
- **Favourites beside the game pages** (Settings > Layout, on by default): the
  starred servers in a column at the right of Sun JK's and JoF EternalJK's pages,
  the busiest first, each with its map, players, SJK players and ping, and **Join**;
  a click elsewhere on one opens it in Servers. It shows once a server is starred.
  While only it shows, only the favourites are asked (every minute, never from the
  tray or while a game started from here runs), and their SJK players.
- **Layout** (Settings): the page the window opens on (either game, Servers, or the
  page it was left on), the favourites column, opening SJK chat with the
  launcher, and **Menu effects**.
- **Sun look:** the SJK Launcher wears the SJK UI's Solar theme, the game's default
  (an ember-brown ground, amber line-work, sun gold for the chosen and the main
  action, a warm white for text), and its game pages a sun rising behind the emblem,
  its rays across the sky and its light pooling on a gold horizon. Other pages keep a
  quieter sky with the sun's glow in a corner. A look is one file (`src/look/sun.rs`:
  its colours, its corners, its backdrop); the JoF Launcher has its own (below).
- **Settings** read as rows: what a setting does and a line about it on the left, its
  switch or menu on the right. Settings, Tools and Doctor keep to a centred column.
- **Menu effects** (Settings > Layout, on by default): Sun JK's menu touches
  (`src/fx.rs`, after SJK's `docs/sjk-ui.md` "Effects"). The chosen tab, row or file
  stands on a lit band (a gold wash in a faint gold edge, never a bar at its side);
  the tab or row under the pointer stands on a glass pill that slides from one to the
  next and sinks, flashes and ripples when clicked. Cards' and section cards' edges
  glow nearest the pointer, with a soft light under it. The gold button sinks and
  ripples when pressed, catches a sweeping light when the pointer arrives, and a
  light runs round it while it installs (or while the keys focus it). Page titles
  appear word by word, the game's name resolves letter by letter under a lamp.
  Nothing asks for frames once it is still; off, everything keeps its still look.
- **Tray and autostart:** closing the window keeps the launcher in the tray, and
  *Start with my computer* runs it hidden at login (`--minimized`). It checks GitHub
  every few hours and can install new versions by itself while the game is closed.
  Only one runs at a time: starting it again brings the running one up (the SJK and
  JoF launchers each have their own, on local ports 47613 and 47614).
- **Game logs and crashes:** what a game started from here prints goes to
  `logs/sjk.log` or `logs/jof.log` in the launcher's settings folder (the run before
  as `*-previous.log`). If the game ends with an error code, at start or later, the
  launcher comes up with the code in plain words, the last lines, and Copy / Open /
  Play again. For Sun JK it also makes sure SJK's team gets a crash report right
  away: it writes one into SJK's `crashes/` folder when the game could not (built
  from SJK's own `running-<pid>.json` marker when it left one, so no duplicate
  later), with chat and server messages left out, and sends what waits there with
  the player's SJK identity. `cl_crashReports 0` or `cl_identity 0` in SJK keeps it
  from sending.
- **Freezes:** while a game runs the launcher looks at its window every 2 s. One
  Windows marks as not responding for 15 s brings up *End it and report* / *Keep
  waiting* (asked again a minute later); *Not responding?* beside the Play button
  asks at once. Ending it from here sends Sun JK's crash report as "a freeze", so a
  game stuck on a white screen still reaches SJK's team.
- **Tools** (header, beside Doctor): SJK's folders a click away (GameData, base,
  SJK, screenshots, demos, ghosts, chat logs, logs, crash reports, the launcher's
  own folder; greyed while one does not exist), its files in a text editor
  (`config.cfg`, `chat.log`, `session.log`, `last-crash.txt`, the launcher's
  `sjk.log`), **Back up my SJK setup** (a zip of the small files at the top of `SJK`
  and `map_edits`: identity, settings, lists, notes; logs and the big folders stay
  out; unzip it into another PC's GameData), Steam's *Verify the game's files* for
  a Steam install, and GameData's path to copy.
- **Doctor** (header, beside Settings; also from the crash window): checks what
  usually stops Sun JK from starting, with fixes where the launcher can make them:
  the game folder and Jedi Academy's base packs, Sun JK installed, the *Run this
  program as an administrator* mark on `sjk.exe` (Windows then refuses to start it
  from the launcher with error 740; the per-user mark is removed at once, the
  all-users one through Windows' permission prompt), SJK's folder writable, the SJK
  identity, a system-wide `WGPU_BACKEND`, and the last run's log (out of video
  memory, a graphics error, or stopped right after the main menu before drawing
  anything). It picks the graphics API for Sun JK only (*Automatic*, *Vulkan*,
  *DirectX 12*, passed as `WGPU_BACKEND`), resets SJK's settings (`config.cfg` kept
  as `config-before-reset-<time>.cfg`), and has **Send my logs**: the launcher's
  and SJK's logs (chat left out of the launcher's, the user folder as
  `%USERPROFILE%`; the last crash report keeps its head, kind, message and
  backtrace, and only its last lines are cut), build, system, graphics card and the checks, shown before they
  go, with an optional note, sent unasked to the SJK hub (`POST /v1/logs` without a
  request) and signed with the player's SJK identity, which the launcher makes and
  registers when SJK never started. The launcher waits 10 minutes between sends; the
  hub refuses the same logs twice a day, more than 3 an hour or 5 a day per person,
  10 a day per address and 100 a day in all. `cl_identity 0` keeps it from sending
  (Copy them still works). Staff read them in the Staff page's Logs tab, marked
  *unasked*.
- **Updates itself:** with every check it also looks at its own releases here. A
  newer one shows *Launcher x.y.z: update and restart* in the header; with *Install
  new versions by themselves* on, it does that alone once no game runs and nothing
  installs. The new program is checked against GitHub's SHA-256, swapped in for the
  running one (which becomes `<name>.old`, deleted at the next start) and started;
  if anything fails the running launcher stays as it was. A launcher built from
  source (debug, or run from a cargo `target*` folder) never updates itself.
- **Developer mode** (Settings, for SJK's developers): builds Sun JK from a source
  checkout and plays that build, like a `play` script. The source folder is found by
  itself (`SJK_SOURCE`, beside the launcher's own source, then the usual clone places
  such as `~/Git/SJK` or `X:\Git\SJK`) or picked by hand. Sun JK's page then shows
  *Developer build*: pick a branch (local ones, then `origin`'s; *Fetch* updates them)
  and **Build and play** runs `cargo build --release -p sjk-viewer -p sjk-dedicated`
  and starts the client from that folder with `GameData` set. The checked-out branch
  builds in place; any other builds in `<source>-wt/test`, checked out detached and
  forced. Each folder keeps its own `target`. Cargo's output goes to
  `logs/sjk-build.log`. A developer's build that goes down gets the crash window but
  no launcher crash report (SJK sends its own, with the right build). Needs git and
  Rust on `PATH`.

Words in the window are not picked up by a drag (a drag on the header moves the
window); a crash's last lines and the logs Doctor would send still select.
Debug builds take screenshots with `SJK_LAUNCHER_SHOT=<file.bmp>` (and
`SJK_LAUNCHER_TAB`, `SJK_LAUNCHER_WAIT`): such a run draws off the screen beside a
running launcher, with no tray icon, and saves and installs nothing.

`GameData` is found in Steam's libraries, or picked with **Change…**. Settings live in
the platform config folder (`%APPDATA%\SJK\Launcher\config\launcher.json` on Windows).

## The JoF Launcher

The same launcher for the Jedi of Freedom clan, built with `--features jof`
(`src/brand.rs`): the clan's green J o F (drawn from its shapes by
`python scripts/jof_art.py assets/jof`) beside every game's logo, and its own settings
folder (`%APPDATA%\SJK\JoF Launcher`), tray entry and autostart, so both can be
installed side by side. It packs as `jof-launcher-<os>-<arch>`.

It has a look of its own (`src/look/jof.rs`): the clan board's graphite ground and cool
grey text, the logo's green for what is chosen and the one main action, each game's
logo standing in a light of its own (Sun JK's gold, the clan's green) with green
shafts crossing the window on the J o F's diagonal, and corners cut on that diagonal
instead of rounded (the chosen tab is a filled green plate).

Its own repository, [JediofFreedom/JoF_Launcher](https://github.com/JediofFreedom/JoF_Launcher),
holds the JoF Launcher alone. It is written from this one, never edited there:
`python scripts/export_jof.py <its checkout>` copies the shared code and lays the
files of `jof-repo/` over it (its brand, build scripts, workflow and README).

## Build

```
./build.ps1          # Windows: build and pack both launchers into dist/
sh build.sh          # Linux and macOS
```

Add `-Test` / `--test` to run the tests first. If Windows refuses to run the script, use
`powershell -ExecutionPolicy Bypass -File build.ps1`.

To release, set the version in `Cargo.toml`, then push a tag `v<version>` (or use
*Run workflow* on the Build action and type the version). The action tests and builds on
all three OSes and publishes a GitHub release with the archives; a version with a `-`,
like `0.2.0-beta.1`, becomes a pre-release.

Linux needs `libgtk-3-dev libxdo-dev libayatana-appindicator3-dev` for the tray.

`cargo test -- --ignored` also asks GitHub for both games' releases and installs both
into a temporary folder.

## Sith cloud server

`sith-cloud` serves a folder as a JoF-style repository on port 8080:

```
C:\ProgramData\SithCloud\
  sith-cloud.exe
  groups.json           names, descriptions and types (REQUIRED/RECOMMENDED/OPTIONAL) per folder
  repository\maps\      one folder per group, PK3s inside
  repository\skins\
  repository\extras\    unofficial_sjk_extras.pk3 (OPTIONAL)
```

Upload a big PK3 under another name outside `repository` first and move it in once
it's whole, so the server never lists a half-copied file.

Add or replace PK3s with scp; the server picks them up within 10 seconds:

```
scp mymap.pk3 sith-cloud:C:/ProgramData/SithCloud/repository/maps/
```

`GET /manifest.json` lists every PK3 with its size and MD5 (cached in
`.sith-cloud-md5.json`); `GET /repository/<group>/<file>` serves it, with `Range` for
resumed downloads. Build it with `cargo build --release -p sith-cloud` (the Windows exe
links the C runtime statically, see `.cargo/config.toml`).

### Model sync

JoF- and Sith-verified players, SJK's staff and its creator upload models straight to the server
(SJK's `docs/model-sync.md`, "Wire"). The SJK hub signs a short upload ticket; the
server checks it against the hub's public key and checks the pack with SJK's
`sjk-model-sync` crate, the same checks the game runs.

- **Config:** the hub's model sync public key (base64, 32 bytes), either
  `--hub-key <base64>` or the file `hub-model-sync.pub` in the root. Without it the
  upload and rollback endpoints answer 404; downloads and the index still work.
- **Storage:** `models\<name>\<n>.pk3` and `models\<name>\versions.json` (every version
  with the sender's key, tick group and time, and which one is current), plus
  `models\uploads.json` for the rate limits. Outside `repository`, so the manifest
  never lists them. Versions are never deleted.
- `GET /models/index.json`: each synced model's current version, and `packs`, the
  `models/players/<name>/` folders the hosts' own PK3s hold (read from each PK3's
  directory once per MD5, kept in `.sith-cloud-md5.json`).
- `PUT /models/<name>` with `Authorization: SJK-Ticket <ticket>` and the PK3 as body:
  `{"version":n,"linked":bool}`. Refused with `bad_ticket` (401), `rejected` and `why`
  (400), `too_large` (413, over 25 MB) or `rate_limited` (429: 5 uploads a day a key, one an hour a name). Content the
  current version already has is linked: nothing stored, not counted. A name the
  hosts' PK3s hold may be uploaded too (since 11/11/2026): it is a newer version of
  their model, which SJK saves after their packs (`zzz_sjk-model-<name>.pk3`), so it
  wins for the players who fetch it; the hosts' PK3 is never touched.
- `GET /models/<name>/<n>.pk3`: a version, with `Range`.
- `POST /models/<name>/rollback` with a staff rollback ticket: `{"version":n}`.

Staff can also list and roll back on the host:

```
sith-cloud --root C:\ProgramData\SithCloud versions <name>
sith-cloud --root C:\ProgramData\SithCloud rollback <name> <n>
```

A rollback from the command line takes effect at once (the server reads
`versions.json` on every request).