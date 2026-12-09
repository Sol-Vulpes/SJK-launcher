//! The launcher's state shared by the window, the tray and the background
//! checker. The checker runs even while the window is hidden, when the window
//! itself draws nothing.

use crate::config::Config;
use crate::games::{GAMES, Game};
use crate::github::{self, Release};
use crate::install::Install;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Slot {
    /// The last answer from GitHub, newest first.
    pub releases: Mutex<Option<Result<Vec<Release>, String>>>,
    pub checking: AtomicBool,
    pub install: Install,
    /// The game started from here still runs (a thread waits on it).
    running: AtomicBool,
    /// Its process, while it runs.
    pid: AtomicU32,
    /// The player ended it from the launcher (a freeze): its exit is not a crash's.
    ended: AtomicBool,
}

/// A game that stopped answering Windows: the launcher offers to end it and report it.
#[derive(Clone, Copy, Debug)]
pub struct Freeze {
    pub game: Game,
    /// Since when it has not answered (since Keep waiting, once chosen).
    pub since: Instant,
    /// The player chose Keep waiting: asked again only after [`FREEZE_ASK_AGAIN`].
    pub waiting: bool,
    /// The player asked to end it (Not responding?), whatever Windows says.
    pub asked: bool,
}

/// Not answering this long is a freeze worth asking about.
const FREEZE_AFTER: Duration = Duration::from_secs(15);
/// After Keep waiting, the next ask.
const FREEZE_ASK_AGAIN: Duration = Duration::from_secs(60);
/// Between two looks at the game's window.
const FREEZE_LOOK: Duration = Duration::from_secs(2);

/// Where a game stands against its newest release.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    NotInstalled,
    /// Installed by hand or before the launcher: the version is not known.
    Unknown,
    UpToDate(String),
    Behind { installed: String, latest: String },
    /// Installed, the releases not known yet.
    Installed(String),
}

pub struct Inner {
    pub ctx: eframe::egui::Context,
    pub config: Mutex<Config>,
    slots: [Slot; 2],
    /// The window, for showing it from the tray (Windows).
    pub hwnd: AtomicIsize,
    pub hidden: AtomicBool,
    /// The tray asked for the SJK chat window.
    pub open_chat: AtomicBool,
    /// The last game that went down, for the crash window.
    pub exit: Mutex<Option<crate::game_log::Exit>>,
    /// Developer mode's build of Sun JK from source.
    pub build: crate::dev::Build,
    /// A game that stopped answering, for the freeze window.
    pub freeze: Mutex<Option<Freeze>>,
    /// A newer launcher, and its update.
    pub updater: crate::self_update::Updater,
}

#[derive(Clone)]
pub struct Core(Arc<Inner>);

impl std::ops::Deref for Core {
    type Target = Inner;
    fn deref(&self) -> &Inner {
        &self.0
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

impl Core {
    pub fn new(ctx: eframe::egui::Context, config: Config) -> Self {
        Self(Arc::new(Inner {
            ctx,
            config: Mutex::new(config),
            slots: Default::default(),
            hwnd: AtomicIsize::new(0),
            hidden: AtomicBool::new(false),
            open_chat: AtomicBool::new(false),
            exit: Mutex::new(None),
            build: Default::default(),
            freeze: Mutex::new(None),
            updater: Default::default(),
        }))
    }

    /// Bring the window up: from the tray, a second start, or a game gone down. A
    /// hidden eframe window gets no frames on Windows, so the system shows it.
    pub fn show(&self) {
        self.hidden.store(false, Ordering::Relaxed);
        crate::system::show_window(self.hwnd.load(Ordering::Relaxed));
        self.ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Visible(true));
        self.ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Minimized(false));
        self.ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Focus);
        self.ctx.request_repaint();
    }

    pub fn slot(&self, game: Game) -> &Slot {
        &self.slots[game as usize]
    }

    pub fn config(&self) -> MutexGuard<'_, Config> {
        lock(&self.config)
    }

    /// Change the config and save it.
    pub fn edit(&self, change: impl FnOnce(&mut Config)) {
        let mut config = self.config();
        change(&mut config);
        config.save();
    }

    pub fn game_data(&self) -> Option<PathBuf> {
        self.config().game_data.clone()
    }

    pub fn releases(&self, game: Game) -> Option<Result<Vec<Release>, String>> {
        lock(&self.slot(game).releases).clone()
    }

    pub fn latest(&self, game: Game) -> Option<Release> {
        self.releases(game)?.ok()?.into_iter().next()
    }

    pub fn standing(&self, game: Game) -> Standing {
        let Some(game_data) = self.game_data() else { return Standing::NotInstalled };
        if !game.is_present(&game_data) {
            return Standing::NotInstalled;
        }
        let Some(installed) = self.config().installed.get(&game).cloned() else {
            return Standing::Unknown;
        };
        match self.latest(game) {
            None => Standing::Installed(installed),
            Some(latest) if latest.tag_name == installed => Standing::UpToDate(installed),
            Some(latest) => Standing::Behind { installed, latest: latest.tag_name },
        }
    }

    /// Ask GitHub for the game's releases, then install the newest by itself
    /// when the player wants that and the game is installed and closed.
    pub fn check(&self, game: Game) {
        if self.slot(game).checking.swap(true, Ordering::AcqRel) {
            return;
        }
        let core = self.clone();
        std::thread::spawn(move || {
            let prereleases = core.config().prereleases(game);
            let answer = github::releases(&github::agent(), game, prereleases);
            *lock(&core.slot(game).releases) = Some(answer);
            core.slot(game).checking.store(false, Ordering::Release);
            let auto = core.config().auto_update;
            if auto
                && let Standing::Behind { .. } | Standing::Unknown = core.standing(game)
                && !core.running(game)
                && let Some(latest) = core.latest(game)
            {
                core.install(game, latest);
            }
            core.ctx.request_repaint();
        });
    }

    pub fn check_all(&self) {
        for game in GAMES {
            self.check(game);
        }
    }

    /// Check now, then every `check_hours`, for the launcher's whole run.
    pub fn start_checker(&self) {
        let core = self.clone();
        std::thread::spawn(move || {
            loop {
                core.check_all();
                core.check_launcher();
                let hours = core.config().check_hours.max(1);
                std::thread::sleep(Duration::from_secs(u64::from(hours) * 3600));
            }
        });
    }

    /// Look for a newer launcher (on the caller's thread), and install it by itself
    /// when the player wants updates by themselves and nothing would be cut short.
    pub fn check_launcher(&self) {
        if !crate::self_update::allowed() {
            return;
        }
        self.updater.check();
        self.ctx.request_repaint();
        if self.config().auto_update && self.updater.available().is_some() && self.idle() {
            self.updater.apply(self.hidden.load(Ordering::Relaxed));
            self.ctx.request_repaint();
        }
    }

    /// No game runs from here and nothing installs or builds: the launcher may restart.
    pub fn idle(&self) -> bool {
        GAMES.iter().all(|&game| !self.running(game) && !self.slot(game).install.running()) && !self.build.running()
    }

    /// Update the launcher now, on its own thread.
    pub fn update_launcher(&self) {
        let core = self.clone();
        std::thread::spawn(move || {
            core.updater.apply(false);
            core.ctx.request_repaint();
        });
    }

    pub fn install(&self, game: Game, release: Release) {
        let Some(game_data) = self.game_data() else { return };
        let ctx = self.ctx.clone();
        let core = self.clone();
        self.slot(game).install.start(
            game,
            release,
            game_data,
            move || ctx.request_repaint(),
            move |game, tag| core.edit(|config| _ = config.installed.insert(game, tag)),
        );
    }

    pub fn running(&self, game: Game) -> bool {
        self.slot(game).running.load(Ordering::Acquire)
    }

    pub fn play(&self, game: Game) -> Result<(), String> {
        let game_data = self.game_data().ok_or("choose the GameData folder first")?;
        if self.running(game) {
            return Ok(());
        }
        if self.slot(game).install.running() {
            return Err(format!("{} is installing", game.name()));
        }
        let program = game.executable_in(&game_data).ok_or("no build for this computer")?;
        self.run(game, &program, &game_data, game_data.clone(), false, &[])
    }

    /// Start Sun JK straight onto `server` (the Servers tab's Join); refused while a
    /// game started from here runs, since there is no way to hand a running SJK a server.
    pub fn join(&self, server: std::net::SocketAddr) -> Result<(), String> {
        let game = Game::Sjk;
        let game_data = self.game_data().ok_or("choose the GameData folder first")?;
        if GAMES.iter().any(|&game| self.running(game)) {
            return Err("A game is running: leave it first".to_owned());
        }
        if self.slot(game).install.running() {
            return Err(format!("{} is installing", game.name()));
        }
        let program = game.executable_in(&game_data).filter(|program| program.exists()).ok_or("install Sun JK first")?;
        self.run(game, &program, &game_data, game_data.clone(), false, &["--connect".to_owned(), server.to_string()])
    }

    /// Developer mode: build the picked branch of SJK's source, then start it.
    pub fn build_and_play(&self) -> Result<(), String> {
        let game = Game::Sjk;
        let (source, branch) = {
            let config = self.config();
            (config.dev_source.clone(), config.dev_branch.clone())
        };
        let source = source.filter(|source| crate::dev::is_source(source)).ok_or("choose SJK's source folder in Settings first")?;
        let game_data = self.game_data().ok_or("choose the GameData folder first")?;
        if self.running(game) {
            return Err(format!("{} is running", game.name()));
        }
        let ctx = self.ctx.clone();
        let core = self.clone();
        self.build.start(
            source,
            branch,
            move || ctx.request_repaint(),
            move |built| {
                core.run(game, &built.client, &built.folder, game_data, true, &[])?;
                Ok(format!("Running the build of {}", built.label))
            },
        );
        Ok(())
    }

    /// Start `program` from `folder` and watch it; `dev` builds send no crash
    /// report of the launcher's (SJK's own reports still go, with the right build).
    fn run(&self, game: Game, program: &std::path::Path, folder: &std::path::Path, game_data: PathBuf, dev: bool, args: &[String]) -> Result<(), String> {
        let log = crate::game_log::create(game);
        let graphics = self.config().graphics;
        let mut child = game
            .start(program, folder, &game_data, graphics, log.as_ref().map(|(file, _)| file), args)
            .map_err(|error| start_error(game, &error))?;
        let slot = self.slot(game);
        slot.running.store(true, Ordering::Release);
        slot.pid.store(child.id(), Ordering::Release);
        slot.ended.store(false, Ordering::Release);
        self.watch_freezes(game, child.id());
        let started = Instant::now();
        let core = self.clone();
        let log = log.map(|(_, path)| path);
        std::thread::spawn(move || {
            let status = child.wait();
            core.slot(game).running.store(false, Ordering::Release);
            *lock(&core.freeze) = None;
            if dev {
                core.build.clear();
            }
            let ended = core.slot(game).ended.swap(false, Ordering::AcqRel);
            if let (Ok(status), Some(log)) = (status, log)
                && let Some(what) = crate::game_log::bad_exit(status)
            {
                let what = if ended { crate::game_log::FROZEN.to_owned() } else { what };
                // A developer's build leaves reports to SJK itself, which knows its build.
                let report_into = (!dev).then(|| game_data.join("SJK"));
                core.went_down(game, child.id(), what, started.elapsed(), log, report_into.as_deref());
            }
            core.ctx.request_repaint();
        });
        Ok(())
    }

    /// Look at `game`'s window (process `pid`) while it runs: one Windows says has not
    /// answered for [`FREEZE_AFTER`] is a freeze, offered to end and report.
    fn watch_freezes(&self, game: Game, pid: u32) {
        let core = self.clone();
        std::thread::spawn(move || {
            let mut hung_since: Option<Instant> = None;
            while core.running(game) && core.slot(game).pid.load(Ordering::Acquire) == pid {
                std::thread::sleep(FREEZE_LOOK);
                if crate::system::window_hung(pid) == Some(true) {
                    let since = *hung_since.get_or_insert_with(Instant::now);
                    if since.elapsed() >= FREEZE_AFTER {
                        core.offer_freeze(game, since);
                    }
                } else {
                    // Answering again, or no window yet.
                    hung_since = None;
                    core.clear_freeze(game);
                }
            }
        });
    }

    fn offer_freeze(&self, game: Game, since: Instant) {
        let mut freeze = lock(&self.freeze);
        let ask = match *freeze {
            Some(Freeze { waiting: true, since: asked, .. }) => asked.elapsed() >= FREEZE_ASK_AGAIN,
            Some(_) => false,
            None => true,
        };
        if ask {
            *freeze = Some(Freeze { game, since, waiting: false, asked: false });
            drop(freeze);
            self.show();
        }
    }

    fn clear_freeze(&self, game: Game) {
        let mut freeze = lock(&self.freeze);
        if freeze.is_some_and(|freeze| freeze.game == game && !freeze.asked) {
            *freeze = None;
            self.ctx.request_repaint();
        }
    }

    /// The player says `game` is stuck (Not responding?): offer to end it now.
    pub fn ask_end(&self, game: Game) {
        if self.running(game) {
            *lock(&self.freeze) = Some(Freeze { game, since: Instant::now(), waiting: false, asked: true });
        }
    }

    /// The player chose Keep waiting: asked again a minute later if it still hangs.
    pub fn keep_waiting(&self) {
        let mut freeze = lock(&self.freeze);
        match freeze.as_mut() {
            Some(asked) if asked.asked => *freeze = None,
            Some(hung) => {
                hung.waiting = true;
                hung.since = Instant::now();
            }
            None => {}
        }
    }

    /// End `game` from the launcher (a freeze, or the player's Stuck?): its exit then
    /// reads as a freeze, and Sun JK's report says so.
    pub fn end(&self, game: Game) -> Result<(), String> {
        if !self.running(game) {
            return Err(format!("{} is not running", game.name()));
        }
        let slot = self.slot(game);
        slot.ended.store(true, Ordering::Release);
        *lock(&self.freeze) = None;
        crate::system::kill(slot.pid.load(Ordering::Acquire)).map_err(|error| {
            slot.ended.store(false, Ordering::Release);
            format!("cannot end {}: {error}", game.name())
        })
    }

    /// `game` (process `pid`) went down: report it for Sun JK, and show the window
    /// with what happened. `sjk` is SJK's folder for the report, `None` for no report.
    fn went_down(&self, game: Game, pid: u32, what: String, ran: Duration, log: PathBuf, sjk: Option<&std::path::Path>) {
        use crate::game_log::{self, Report};
        let report = match (game, sjk) {
            (Game::Sjk, Some(sjk)) => {
                let build = self.config().installed.get(&game).map(|tag| game.version_of(tag)).unwrap_or_default();
                game_log::report_sjk(sjk, pid, &what, ran, &game_log::report_output(&log), &build)
            }
            _ => Report::None,
        };
        let mut exit = game_log::exit(game, what, ran, log, report);
        exit.dev = game == Game::Sjk && sjk.is_none();
        *lock(&self.exit) = Some(exit);
        self.show();
    }

    /// The tray's tooltip: updates waiting, or what is installed.
    pub fn summary(&self) -> String {
        let mut lines = vec![crate::brand::NAME.to_owned()];
        for game in GAMES {
            let line = match self.standing(game) {
                Standing::Behind { latest, .. } => format!("{}: {} available", game.name(), game.version_of(&latest)),
                Standing::UpToDate(tag) | Standing::Installed(tag) => format!("{} {}", game.name(), game.version_of(&tag)),
                Standing::Unknown => format!("{}: installed", game.name()),
                Standing::NotInstalled => format!("{}: not installed", game.name()),
            };
            lines.push(line);
        }
        lines.join("\n")
    }
}

/// Why `game` could not start, in the player's words: Windows' "requires elevation"
/// (740) is a "Run as administrator" mark on the game, which Doctor clears.
fn start_error(game: Game, error: &std::io::Error) -> String {
    match error.raw_os_error() {
        Some(740) => format!(
            "Windows wants {} to run as administrator (error 740), which the launcher cannot do: open Doctor to fix it",
            game.name()
        ),
        Some(5) => format!("cannot start {}: Windows or an antivirus refused it (access denied); open Doctor", game.name()),
        _ => format!("cannot start {}: {error}", game.name()),
    }
}
