//! The Servers tab's list: the same masters and queries as SJK's own browser
//! (`sjk-network`), the SJK players on each server from the SJK hub's public
//! `GET /v1/presence?server=`, and SJK's favourites (`GameData/SJK/favorites.json`).
//!
//! It asks only while the tab is open and the window shows (never from the tray) and no
//! game started from here runs: by hand, and every [`EVERY`] on its own. While only the
//! favourites beside the game pages show, it asks those servers alone, as often. The hub allows
//! 120 presence reads a minute per address; the launcher keeps to [`PRESENCE_PER_MINUTE`]
//! and asks only for servers that have human players.

use sjk_identity::{HttpHub, Hub, HubError, Presence};
use sjk_network::{StatusPlayer, query_master, query_server_infos, query_server_status};
use sjk_protocol::InfoString;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// SJK's own masters (`cl_master`, `cl_master2`).
pub const MASTERS: [&str; 2] = ["master.jkhub.org:29060", "master.ouned.de:29060"];
/// SJK's browser waits as long.
const MASTER_TIMEOUT: Duration = Duration::from_secs(2);
const INFO_TIMEOUT: Duration = Duration::from_millis(900);
const STATUS_TIMEOUT: Duration = Duration::from_millis(1500);
/// The most servers asked, as many as SJK's browser lists.
const MAX_SERVERS: usize = 1024;
/// The list asks again on its own this long after its last answer.
pub const EVERY: Duration = Duration::from_secs(60);
/// Refresh waits at least this long after the last one.
pub const REFRESH_GAP: Duration = Duration::from_secs(5);
/// The hub's allowance is 120 a minute per address; the rest is left for the open
/// server's own read and anything else on the same address.
const PRESENCE_PER_MINUTE: usize = 90;
/// The tab counts as open this long after the window last drew it.
const SEEN_FOR: Duration = Duration::from_secs(3);

/// One server as its `getinfo` answer describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub address: SocketAddr,
    /// Colour codes kept, as the game shows it.
    pub name: String,
    pub map: String,
    /// The game type in words (FFA, Duel, CTF…).
    pub mode: &'static str,
    /// The mod folder it runs (`fs_game`), `base` for none.
    pub game: String,
    pub players: u16,
    pub humans: u16,
    pub capacity: u16,
    pub ping: u32,
    pub password: bool,
}

impl Server {
    pub fn from_info(address: SocketAddr, info: &InfoString, round_trip: Duration) -> Self {
        let number = |key: &str| info.get(key).and_then(|value| value.trim().parse::<u32>().ok());
        let players = number("clients").unwrap_or(0).min(u32::from(u16::MAX)) as u16;
        // `g_humanplayers` is what a stock server sends; some mods send `bots` instead.
        let humans = match (number("g_humanplayers"), number("bots")) {
            (Some(humans), _) => humans.min(u32::from(players)) as u16,
            (None, Some(bots)) => players.saturating_sub(bots.min(u32::from(u16::MAX)) as u16),
            (None, None) => players,
        };
        let game = info.get("game").or_else(|| info.get("fs_game")).map(str::trim).filter(|game| !game.is_empty());
        Self {
            address,
            name: info.get("hostname").map(str::trim).filter(|name| !name.is_empty()).unwrap_or("Unnamed server").to_owned(),
            map: info.get("mapname").unwrap_or("?").to_owned(),
            mode: mode_name(info.get_i32("g_gametype").or_else(|| info.get_i32("gametype"))),
            game: game.unwrap_or("base").to_owned(),
            players,
            humans,
            capacity: number("sv_maxclients").unwrap_or(0).min(u32::from(u16::MAX)) as u16,
            ping: round_trip.as_millis().min(9999) as u32,
            password: info.get_i32("needpass").is_some_and(|value| value != 0),
        }
    }

    pub fn bots(&self) -> u16 {
        self.players.saturating_sub(self.humans)
    }
}

/// SJK's browser's names for the game types.
fn mode_name(value: Option<i32>) -> &'static str {
    match value {
        Some(0) => "FFA",
        Some(1) => "Holocron",
        Some(2) => "Jedi Master",
        Some(3) => "Duel",
        Some(4) => "Power Duel",
        Some(5) => "Single Player",
        Some(6) => "Team FFA",
        Some(7) => "Siege",
        Some(8) => "CTF",
        Some(9) => "CTY",
        _ => "?",
    }
}

/// What the list shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub query: String,
    /// Only servers with SJK players on.
    pub sjk_only: bool,
    pub favourites_only: bool,
    /// Servers without human players too.
    pub empty: bool,
}

/// The servers `filter` lets through, by index, the most human players first (then
/// the most players, the lowest ping, the name). Favourites show even when empty.
pub fn rows(servers: &[Server], sjk: &HashMap<SocketAddr, Vec<Presence>>, favourites: &BTreeSet<SocketAddr>, filter: &Filter) -> Vec<usize> {
    let query = filter.query.trim().to_lowercase();
    let mut rows: Vec<usize> = (0..servers.len())
        .filter(|&at| {
            let server = &servers[at];
            let favourite = favourites.contains(&server.address);
            (filter.empty || server.humans > 0 || favourite)
                && (!filter.favourites_only || favourite)
                && (!filter.sjk_only || sjk.get(&server.address).is_some_and(|players| !players.is_empty()))
                && (query.is_empty()
                    || crate::chat::without_colours(&server.name).to_lowercase().contains(&query)
                    || server.map.to_lowercase().contains(&query)
                    || server.game.to_lowercase().contains(&query)
                    || server.address.to_string().contains(&query))
        })
        .collect();
    rows.sort_by(|&a, &b| {
        let (a, b) = (&servers[a], &servers[b]);
        b.humans
            .cmp(&a.humans)
            .then(b.players.cmp(&a.players))
            .then(a.ping.cmp(&b.ping))
            .then_with(|| crate::chat::without_colours(&a.name).to_lowercase().cmp(&crate::chat::without_colours(&b.name).to_lowercase()))
    });
    rows
}

/// The SJK player among `presence` that a `getstatus` name is, if any.
pub fn sjk_player<'a>(name: &str, presence: &'a [Presence]) -> Option<&'a Presence> {
    presence.iter().find(|player| sjk_identity::names_match(&player.claimed_name, name))
}

/// SJK's favourites: `favorites.json` in its settings folder, addresses as text.
pub fn read_favourites(path: &Path) -> BTreeSet<SocketAddr> {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<String>>(&bytes).ok())
        .into_iter()
        .flatten()
        .filter_map(|value| value.trim().parse().ok())
        .collect()
}

/// Written as SJK writes it, so either may change it.
pub fn write_favourites(path: &Path, favourites: &BTreeSet<SocketAddr>) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let values: Vec<String> = favourites.iter().map(ToString::to_string).collect();
    std::fs::write(path, serde_json::to_vec_pretty(&values).map_err(std::io::Error::other)?)
}

/// Requests within the last minute, kept under `limit`.
struct Allowance {
    sent: VecDeque<Instant>,
    limit: usize,
}

impl Allowance {
    fn new(limit: usize) -> Self {
        Self { sent: VecDeque::new(), limit }
    }

    /// Whether one more may go `now`; counted when it may.
    fn take(&mut self, now: Instant) -> bool {
        while self.sent.front().is_some_and(|&at| now.duration_since(at) >= Duration::from_secs(60)) {
            self.sent.pop_front();
        }
        if self.sent.len() >= self.limit {
            return false;
        }
        self.sent.push_back(now);
        true
    }
}

/// The open server's `getstatus`.
#[derive(Clone, Debug)]
pub enum Status {
    Asking,
    Players(Vec<StatusPlayer>),
    Failed(String),
}

/// What the tab shows.
#[derive(Default)]
pub struct View {
    pub servers: Vec<Server>,
    /// SJK players on each server, from the hub; absent while not asked.
    pub sjk: HashMap<SocketAddr, Vec<Presence>>,
    pub refreshing: bool,
    /// The last time the whole list was asked.
    pub refreshed: Option<Instant>,
    /// The last time only the favourites were asked (the side list).
    pub favourites_at: Option<Instant>,
    /// Why the last refresh failed, or why SJK players are not shown.
    pub error: Option<String>,
    pub hub_note: Option<String>,
    /// The open server and its status.
    pub open: Option<(SocketAddr, Status)>,
    /// SJK players' pictures, by key id and version, decoded (`None`: none could be read).
    pub pictures: HashMap<(String, String), Option<eframe::egui::ColorImage>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Shared {
    view: Mutex<View>,
    /// When the window last drew the tab with asking allowed.
    seen: Mutex<Option<Instant>>,
    /// When the window last drew the favourites beside a game page, asking allowed.
    beside_seen: Mutex<Option<Instant>>,
    refresh: AtomicBool,
    /// SJK's settings folder, for the hub's address and the favourites.
    folder: Mutex<Option<PathBuf>>,
    allowance: Mutex<Allowance>,
    /// Bumped each time another server opens, so a late answer is dropped.
    opened: AtomicU64,
    ctx: eframe::egui::Context,
}

impl Shared {
    fn wanted(&self) -> bool {
        lock(&self.seen).is_some_and(|seen| seen.elapsed() < SEEN_FOR)
    }

    fn beside_wanted(&self) -> bool {
        lock(&self.beside_seen).is_some_and(|seen| seen.elapsed() < SEEN_FOR)
    }

    fn favourites(&self) -> BTreeSet<SocketAddr> {
        lock(&self.folder).as_ref().map(|folder| read_favourites(&folder.join("favorites.json"))).unwrap_or_default()
    }

    fn hub(&self) -> Result<HttpHub, String> {
        let folder = lock(&self.folder).clone().ok_or("Choose the GameData folder in Settings")?;
        let url = crate::chat::hub_url(&folder);
        if url.is_empty() {
            return Err("SJK has no hub set (cl_hubUrl is empty): SJK players are not shown".to_owned());
        }
        if !sjk_identity::valid_base_url(&url) {
            return Err(format!("SJK's hub address is not one the launcher can use: {url}"));
        }
        HttpHub::with_timeout(&url, crate::chat::AGENT, Duration::from_secs(8)).map_err(|error| error.to_string())
    }

    /// The SJK players on `server`, within the allowance; `None` when it is spent.
    fn presence(&self, hub: &mut HttpHub, server: SocketAddr) -> Option<Result<Vec<Presence>, HubError>> {
        if !lock(&self.allowance).take(Instant::now()) {
            return None;
        }
        Some(hub.presence(&server.to_string()))
    }
}

pub struct Servers {
    shared: Arc<Shared>,
    started: AtomicBool,
}

impl Servers {
    pub fn new(ctx: eframe::egui::Context) -> Self {
        Self {
            shared: Arc::new(Shared {
                view: Default::default(),
                seen: Default::default(),
                beside_seen: Default::default(),
                refresh: AtomicBool::new(true),
                folder: Default::default(),
                allowance: Mutex::new(Allowance::new(PRESENCE_PER_MINUTE)),
                opened: AtomicU64::new(0),
                ctx,
            }),
            started: AtomicBool::new(false),
        }
    }

    pub fn view(&self) -> MutexGuard<'_, View> {
        lock(&self.shared.view)
    }

    /// Called each frame the tab shows: `allowed` is false while a game started from
    /// here runs. The worker starts the first time.
    pub fn shown(&self, allowed: bool, folder: Option<PathBuf>) {
        *lock(&self.shared.folder) = folder;
        *lock(&self.shared.seen) = allowed.then(Instant::now);
        self.start(allowed);
    }

    /// Called each frame the favourites show beside a game page: only they are asked.
    pub fn beside(&self, allowed: bool, folder: Option<PathBuf>) {
        *lock(&self.shared.folder) = folder;
        *lock(&self.shared.beside_seen) = allowed.then(Instant::now);
        self.start(allowed);
    }

    fn start(&self, allowed: bool) {
        if allowed && !self.started.swap(true, Ordering::Relaxed) {
            let shared = Arc::clone(&self.shared);
            let _ = std::thread::Builder::new().name("servers".into()).spawn(move || run(&shared));
        }
    }

    /// Ask again now (the Refresh button), unless the last refresh is too recent.
    pub fn refresh(&self) {
        self.shared.refresh.store(true, Ordering::Relaxed);
    }

    /// Show `server`'s players: its `getstatus`, its SJK players again and their pictures.
    pub fn open(&self, server: SocketAddr) {
        let token = self.shared.opened.fetch_add(1, Ordering::Relaxed) + 1;
        lock(&self.shared.view).open = Some((server, Status::Asking));
        let shared = Arc::clone(&self.shared);
        let _ = std::thread::Builder::new().name("server-status".into()).spawn(move || details(&shared, server, token));
    }

    pub fn close(&self) {
        self.shared.opened.fetch_add(1, Ordering::Relaxed);
        lock(&self.shared.view).open = None;
    }
}

fn run(shared: &Shared) {
    loop {
        std::thread::sleep(Duration::from_millis(250));
        if !shared.wanted() {
            if shared.beside_wanted() {
                // The whole list's answer is fresh enough for the favourites too.
                let view = lock(&shared.view);
                let last = view.refreshed.into_iter().chain(view.favourites_at).max();
                drop(view);
                if last.is_none_or(|at| at.elapsed() >= EVERY) {
                    refresh_favourites(shared);
                }
            }
            continue;
        }
        let last = lock(&shared.view).refreshed;
        let asked = shared.refresh.load(Ordering::Relaxed);
        let due = match last {
            None => true,
            Some(at) if asked => at.elapsed() >= REFRESH_GAP,
            Some(at) => at.elapsed() >= EVERY,
        };
        if !due {
            continue;
        }
        shared.refresh.store(false, Ordering::Relaxed);
        refresh(shared);
    }
}

/// Ask the masters, every server they list and SJK's favourites, then the hub for
/// the SJK players on the servers with human players.
fn refresh(shared: &Shared) {
    lock(&shared.view).refreshing = true;
    shared.ctx.request_repaint();
    let favourites = shared.favourites();
    let answers: Vec<_> = std::thread::scope(|scope| {
        let asking: Vec<_> = MASTERS.iter().map(|master| scope.spawn(move || query_master(*master, MASTER_TIMEOUT))).collect();
        asking.into_iter().map(|asked| asked.join().ok().and_then(Result::ok)).collect()
    });
    let answered = answers.iter().any(Option::is_some);
    let mut addresses: Vec<SocketAddr> = Vec::new();
    for address in answers.into_iter().flatten().flatten() {
        if !addresses.contains(&address) {
            addresses.push(address);
        }
    }
    addresses.truncate(MAX_SERVERS);
    for favourite in &favourites {
        if !addresses.contains(favourite) {
            addresses.push(*favourite);
        }
    }
    let mut servers = Vec::new();
    let asked = query_server_infos(&addresses, INFO_TIMEOUT, |address, info, round_trip| {
        servers.push(Server::from_info(address, &info, round_trip));
    });
    let error = match (answered, asked) {
        (_, Err(error)) => Some(format!("The servers could not be asked: {error}")),
        (false, _) => Some("No master server answered".to_owned()),
        _ => None,
    };
    {
        let mut view = lock(&shared.view);
        // Nothing at all answered: keep what was there rather than an empty list.
        if !servers.is_empty() || error.is_none() {
            view.sjk.retain(|address, _| servers.iter().any(|server| server.address == *address && server.humans > 0));
            view.servers = servers.clone();
        }
        view.error = error;
        view.refreshed = Some(Instant::now());
    }
    shared.ctx.request_repaint();

    // The SJK players, the busiest servers first, while the tab stays open.
    let mut busy: Vec<&Server> = servers.iter().filter(|server| server.humans > 0).collect();
    busy.sort_by_key(|server| std::cmp::Reverse(server.humans));
    match shared.hub() {
        Ok(mut hub) => {
            let mut note = None;
            for server in busy {
                if !shared.wanted() {
                    break;
                }
                match shared.presence(&mut hub, server.address) {
                    None => {
                        note = Some("Not every server's SJK players could be asked this minute".to_owned());
                        break;
                    }
                    Some(Ok(players)) => {
                        lock(&shared.view).sjk.insert(server.address, players);
                        shared.ctx.request_repaint();
                    }
                    Some(Err(HubError::Network(_))) => {
                        note = Some("Cannot reach the SJK hub: SJK players are not shown".to_owned());
                        break;
                    }
                    Some(Err(HubError::Rejected { status: 429, .. })) => {
                        note = Some("The SJK hub asks to slow down: SJK players are shown again later".to_owned());
                        break;
                    }
                    // One server's answer that failed: the others still come.
                    Some(Err(_)) => {}
                }
            }
            lock(&shared.view).hub_note = note;
        }
        Err(why) => lock(&shared.view).hub_note = Some(why),
    }
    lock(&shared.view).refreshing = false;
    shared.ctx.request_repaint();
}

/// Ask SJK's favourites alone, for the list beside the game pages: what they answer
/// replaces their line in the list, one that does not answer leaves it; then their
/// SJK players.
fn refresh_favourites(shared: &Shared) {
    let favourites: Vec<SocketAddr> = shared.favourites().into_iter().collect();
    let mut answered = Vec::new();
    if !favourites.is_empty() {
        let _ = query_server_infos(&favourites, INFO_TIMEOUT, |address, info, round_trip| {
            answered.push(Server::from_info(address, &info, round_trip));
        });
    }
    {
        let mut view = lock(&shared.view);
        view.servers.retain(|server| !favourites.contains(&server.address));
        view.servers.extend(answered.iter().cloned());
        view.sjk.retain(|address, _| !favourites.contains(address) || answered.iter().any(|server| server.address == *address && server.humans > 0));
        view.favourites_at = Some(Instant::now());
    }
    shared.ctx.request_repaint();
    let Ok(mut hub) = shared.hub() else { return };
    for server in answered.iter().filter(|server| server.humans > 0) {
        if !shared.beside_wanted() {
            break;
        }
        match shared.presence(&mut hub, server.address) {
            Some(Ok(players)) => {
                lock(&shared.view).sjk.insert(server.address, players);
                shared.ctx.request_repaint();
            }
            Some(Err(_)) => {}
            None => break,
        }
    }
}

/// The open server's players, its SJK players and their pictures; dropped when
/// another server opened meanwhile.
fn details(shared: &Shared, server: SocketAddr, token: u64) {
    let current = || shared.opened.load(Ordering::Relaxed) == token;
    // One more try: a busy server drops some `getstatus` requests.
    let status = query_server_status(server, STATUS_TIMEOUT).or_else(|_| query_server_status(server, STATUS_TIMEOUT));
    if !current() {
        return;
    }
    let humans = match &status {
        Ok(status) => status.players.iter().any(|player| player.ping > 0),
        Err(_) => false,
    };
    {
        let mut view = lock(&shared.view);
        view.open = Some((
            server,
            match status {
                Ok(status) => Status::Players(status.players),
                Err(_) => Status::Failed("The server did not answer".to_owned()),
            },
        ));
    }
    shared.ctx.request_repaint();
    if !humans {
        return;
    }
    let Ok(mut hub) = shared.hub() else { return };
    let players = match shared.presence(&mut hub, server) {
        Some(Ok(players)) => {
            lock(&shared.view).sjk.insert(server, players.clone());
            shared.ctx.request_repaint();
            players
        }
        // Spent or failed: the last list read, if any.
        _ => lock(&shared.view).sjk.get(&server).cloned().unwrap_or_default(),
    };
    for player in players.iter().filter(|player| !player.avatar.is_empty()) {
        let key = (player.key_id.clone(), player.avatar.clone());
        if !current() || lock(&shared.view).pictures.contains_key(&key) {
            continue;
        }
        let picture = hub.avatar(&player.key_id, &player.avatar).ok().and_then(|png| decode(&png));
        lock(&shared.view).pictures.insert(key, picture);
        shared.ctx.request_repaint();
    }
}

fn decode(png: &[u8]) -> Option<eframe::egui::ColorImage> {
    let image = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(eframe::egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(text: &str) -> InfoString {
        InfoString::parse(text).unwrap()
    }

    fn server(address: &str, humans: u16, players: u16, ping: u32) -> Server {
        Server {
            address: address.parse().unwrap(),
            name: format!("^1Server {address}"),
            map: "mp/ffa3".into(),
            mode: "FFA",
            game: "base".into(),
            players,
            humans,
            capacity: 32,
            ping,
            password: false,
        }
    }

    fn presence(claimed: &str) -> Presence {
        serde_json::from_value(serde_json::json!({
            "slot": 3, "claimed_name": claimed, "key_id": "0123456789abcdef", "name": "Sol",
            "verified": true, "tick": "creator", "avatar": "7",
        }))
        .unwrap()
    }

    #[test]
    fn a_stock_info_answer_reads_like_sjks_browser() {
        let address = "192.0.2.1:29070".parse().unwrap();
        let answer = info(r"\hostname\^5JoF ^7Temple\mapname\mp/ffa5\clients\12\g_humanplayers\9\sv_maxclients\32\gametype\3\game\japlus\needpass\1");
        let server = Server::from_info(address, &answer, Duration::from_millis(48));
        assert_eq!(server.name, "^5JoF ^7Temple");
        assert_eq!(server.map, "mp/ffa5");
        assert_eq!((server.players, server.humans, server.capacity, server.bots()), (12, 9, 32, 3));
        assert_eq!((server.mode, server.game.as_str(), server.ping, server.password), ("Duel", "japlus", 48, true));
    }

    #[test]
    fn missing_keys_fall_back() {
        let address = "192.0.2.1:29070".parse().unwrap();
        // A mod that counts bots instead of humans.
        let server = Server::from_info(address, &info(r"\clients\5\bots\2\g_gametype\8"), Duration::from_secs(20));
        assert_eq!((server.name.as_str(), server.map.as_str(), server.game.as_str()), ("Unnamed server", "?", "base"));
        assert_eq!((server.players, server.humans, server.mode, server.ping), (5, 3, "CTF", 9999));
        // No count of bots at all: every player is taken as human.
        let server = Server::from_info(address, &info(r"\clients\4"), Duration::ZERO);
        assert_eq!(server.humans, 4);
        // A server cannot have more humans than players.
        assert_eq!(Server::from_info(address, &info(r"\clients\1\g_humanplayers\6"), Duration::ZERO).humans, 1);
    }

    #[test]
    fn the_busiest_servers_come_first_and_empty_ones_hide() {
        let servers = vec![
            server("192.0.2.1:29070", 0, 4, 30),
            server("192.0.2.2:29070", 5, 5, 80),
            server("192.0.2.3:29070", 5, 9, 90),
            server("192.0.2.4:29070", 12, 12, 140),
            server("192.0.2.5:29070", 5, 9, 40),
        ];
        let none = HashMap::new();
        let favourites = BTreeSet::new();
        assert_eq!(rows(&servers, &none, &favourites, &Filter::default()), [3, 4, 2, 1]);
        let all = Filter { empty: true, ..Filter::default() };
        assert_eq!(rows(&servers, &none, &favourites, &all), [3, 4, 2, 1, 0]);
        // A favourite shows even when empty; with Favourites only it is alone.
        let favourites = BTreeSet::from([servers[0].address]);
        assert_eq!(rows(&servers, &none, &favourites, &Filter::default()), [3, 4, 2, 1, 0]);
        let starred = Filter { favourites_only: true, ..Filter::default() };
        assert_eq!(rows(&servers, &none, &favourites, &starred), [0]);
    }

    #[test]
    fn filters_keep_sjk_servers_and_matches() {
        let mut servers = vec![server("192.0.2.1:29070", 3, 3, 30), server("192.0.2.2:29070", 8, 8, 30)];
        servers[0].map = "mp/duel6".into();
        let sjk = HashMap::from([(servers[0].address, vec![presence("Sol")]), (servers[1].address, Vec::new())]);
        let favourites = BTreeSet::new();
        let only_sjk = Filter { sjk_only: true, ..Filter::default() };
        assert_eq!(rows(&servers, &sjk, &favourites, &only_sjk), [0]);
        // The name is searched without its colour codes, and the map too.
        let named = Filter { query: "SERVER 192.0.2.2".into(), ..Filter::default() };
        assert_eq!(rows(&servers, &sjk, &favourites, &named), [1]);
        let map = Filter { query: "duel6".into(), ..Filter::default() };
        assert_eq!(rows(&servers, &sjk, &favourites, &map), [0]);
    }

    #[test]
    fn status_names_find_their_sjk_player() {
        let players = vec![presence("^2Sol ^7Vulpes")];
        assert_eq!(sjk_player("^2Sol ^7Vulpes", &players).map(|player| player.name.as_str()), Some("Sol"));
        assert!(sjk_player("Padawan", &players).is_none());
        assert_eq!(players[0].tick.shown(players[0].verified), sjk_identity::Tick::Creator);
    }

    #[test]
    fn the_allowance_keeps_to_its_minute() {
        let mut allowance = Allowance::new(2);
        let start = Instant::now();
        assert!(allowance.take(start));
        assert!(allowance.take(start + Duration::from_secs(1)));
        assert!(!allowance.take(start + Duration::from_secs(30)));
        // The first one leaves the minute: one more may go.
        assert!(allowance.take(start + Duration::from_secs(60)));
        assert!(!allowance.take(start + Duration::from_millis(60_500)));
    }

    #[test]
    fn favourites_read_and_write_as_sjk_does() {
        let folder = std::env::temp_dir().join(format!("sjk-launcher-favourites-{}", std::process::id()));
        let path = folder.join("favorites.json");
        let favourites = BTreeSet::from(["192.0.2.9:29071".parse().unwrap(), "192.0.2.1:29070".parse().unwrap()]);
        write_favourites(&path, &favourites).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[\n  \"192.0.2.1:29070\",\n  \"192.0.2.9:29071\"\n]");
        assert_eq!(read_favourites(&path), favourites);
        std::fs::write(&path, r#"["192.0.2.1:29070", "not an address"]"#).unwrap();
        assert_eq!(read_favourites(&path).len(), 1);
        let _ = std::fs::remove_dir_all(folder);
        assert!(read_favourites(&path).is_empty());
    }
}
