//! The Servers tab: Jedi Academy's servers, the most human players first, with the SJK
//! players on each marked; a server's player list beside it, and Join, which starts
//! Sun JK straight onto it (`servers.rs` asks the masters, the servers and the hub).

use super::{App, BAD, DIM, Tab, cell, coloured};
use crate::games::GAMES;
use crate::servers::{self, Filter, Server, Status};
use crate::theme::{self, GOLD, GOLD_BRIGHT, HOLO, WindowButton, display, strong};
use eframe::egui::{self, Color32, RichText, Vec2};
use sjk_identity::{Presence, Tick};
use std::collections::{BTreeSet, HashMap};
use std::net::SocketAddr;
use std::path::PathBuf;

const PANEL_WIDTH: f32 = 440.0;
const ROW_HEIGHT: f32 = 48.0;
/// The star's column at a row's left.
const STAR_WIDTH: f32 = 34.0;
const PICTURE: f32 = 24.0;

#[derive(Default)]
pub(super) struct ServersTab {
    pub(super) filter: Filter,
    /// The server whose players show beside the list.
    open: Option<SocketAddr>,
    /// SJK's favourites, read again every few seconds (SJK's browser changes them too).
    pub(super) favourites: Option<BTreeSet<SocketAddr>>,
    favourites_read: Option<std::time::Instant>,
    pictures: HashMap<(String, String), egui::TextureHandle>,
}

impl App {
    fn favourites_path(&self) -> Option<PathBuf> {
        self.core.game_data().map(|game_data| game_data.join("SJK").join("favorites.json"))
    }

    pub(super) fn playing(&self) -> bool {
        GAMES.iter().any(|&game| self.core.running(game))
    }

    /// Tell the list the tab shows; it asks nothing while a game started from here runs.
    pub(super) fn servers_shown(&mut self) {
        let folder = self.core.game_data().map(|game_data| game_data.join("SJK"));
        self.servers.shown(!self.playing(), folder);
        self.read_favourites();
    }

    /// SJK's favourites, read again when the last read is a few seconds old.
    pub(super) fn read_favourites(&mut self) -> BTreeSet<SocketAddr> {
        let stale = self.servers_tab.favourites_read.is_none_or(|at| at.elapsed() > std::time::Duration::from_secs(5));
        if self.servers_tab.favourites.is_none() || stale {
            self.servers_tab.favourites = Some(self.favourites_path().map(|path| servers::read_favourites(&path)).unwrap_or_default());
            self.servers_tab.favourites_read = Some(std::time::Instant::now());
        }
        self.servers_tab.favourites.clone().unwrap_or_default()
    }

    fn toggle_favourite(&mut self, server: SocketAddr) {
        let Some(path) = self.favourites_path() else { return };
        // Read again first: SJK may have changed them since.
        let mut favourites = servers::read_favourites(&path);
        if !favourites.remove(&server) {
            favourites.insert(server);
        }
        match servers::write_favourites(&path, &favourites) {
            Ok(()) => self.servers_tab.favourites = Some(favourites),
            Err(error) => self.say(format!("SJK's favourites could not be saved: {error}"), true),
        }
    }

    pub(super) fn join(&mut self, server: SocketAddr) {
        match self.core.join(server) {
            Ok(()) => self.say(format!("Starting Sun JK on {server}"), false),
            Err(why) => self.say(format!("Cannot join: {why}"), true),
        }
    }

    /// Why Join cannot start Sun JK now, if it cannot.
    pub(super) fn join_blocked(&self) -> Option<&'static str> {
        if self.playing() {
            return Some("A game started from the launcher is running: leave it first");
        }
        let game_data = self.core.game_data()?;
        if !crate::games::Game::Sjk.is_present(&game_data) {
            return Some("Install Sun JK first");
        }
        None
    }

    pub(super) fn servers_page(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        if self.core.game_data().is_none() {
            ui.label(RichText::new("Choose the GameData folder in Settings first.").color(BAD));
            return;
        }
        self.servers_shown();
        let favourites = self.servers_tab.favourites.clone().unwrap_or_default();
        let view = self.servers.view();
        let (list, sjk) = (view.servers.clone(), view.sjk.clone());
        let (refreshing, refreshed, error, hub_note) = (view.refreshing, view.refreshed, view.error.clone(), view.hub_note.clone());
        drop(view);
        let playing = self.playing();

        // The tally and Refresh.
        ui.horizontal(|ui| {
            ui.set_min_height(40.0);
            ui.label(display("Servers", 26.0).color(theme::TEXT));
            let humans: u32 = list.iter().map(|server| u32::from(server.humans)).sum();
            let busy = list.iter().filter(|server| server.humans > 0).count();
            let on_sjk: usize = sjk.values().map(Vec::len).sum();
            if !list.is_empty() {
                let mut tally = format!("{busy} with players · {humans} playing");
                if on_sjk > 0 {
                    tally.push_str(&format!(" · {on_sjk} on SJK"));
                }
                ui.label(RichText::new(tally).color(DIM));
            }
            if refreshing {
                ui.spinner();
                ui.label(RichText::new("Asking…").color(DIM));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let soon = refreshed.is_some_and(|at| at.elapsed() < servers::REFRESH_GAP);
                if ui
                    .add_enabled(!refreshing && !soon && !playing, egui::Button::new("Refresh"))
                    .on_hover_text("Asked again by itself every minute while this tab is open")
                    .clicked()
                {
                    self.servers.refresh();
                }
                if playing {
                    ui.label(RichText::new("Paused while you play").color(DIM));
                } else if let Some(at) = refreshed {
                    let seconds = at.elapsed().as_secs();
                    let when = if seconds < 10 { "just now".to_owned() } else { format!("{seconds} s ago") };
                    ui.label(RichText::new(format!("Updated {when}")).size(13.0).color(DIM));
                }
            });
        });
        ui.add_space(4.0);

        // The search and the filters.
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                let filter = &mut self.servers_tab.filter;
                ui.add(theme::Check::new(&mut filter.empty, "Empty servers")).on_hover_text("Servers without human players too");
                ui.add(theme::Check::new(&mut filter.favourites_only, "Favourites")).on_hover_text("Only the servers starred here or in SJK's browser");
                ui.add(theme::Check::new(&mut filter.sjk_only, "With SJK players"));
                ui.add(
                    egui::TextEdit::singleline(&mut filter.query)
                        .hint_text("Search a server, a map, a mod…")
                        .desired_width(f32::INFINITY)
                        .margin(Vec2::new(10.0, 8.0)),
                );
            });
        });
        for note in [error, hub_note].into_iter().flatten() {
            ui.label(RichText::new(note).size(13.5).color(BAD));
        }
        ui.add_space(8.0);
        // The columns' names, laid as a row lays its cells.
        ui.horizontal(|ui| {
            ui.set_height(22.0);
            ui.add_space(STAR_WIDTH);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let wide = ui.available_width() > 860.0;
                cell(ui, 58.0, |ui| ui.label(theme::heading("Ping")));
                cell(ui, 92.0, |ui| ui.label(theme::heading("Players")));
                if wide {
                    cell(ui, 96.0, |ui| ui.label(theme::heading("Mod")));
                }
                cell(ui, 86.0, |ui| ui.label(theme::heading("Type")));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.label(theme::heading("Server and map")));
            });
        });
        theme::rule(ui);

        let rows = servers::rows(&list, &sjk, &favourites, &self.servers_tab.filter);
        if rows.is_empty() {
            ui.add_space(12.0);
            let text = if list.is_empty() {
                if refreshing || refreshed.is_none() { "Asking the master servers…" } else { "No server answered." }
            } else {
                "No server matches."
            };
            ui.label(RichText::new(text).color(DIM));
            return;
        }
        let mut open = None;
        let mut star = None;
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, ROW_HEIGHT, rows.len(), |ui, range| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut pill = crate::fx::Pill::begin(ui, "servers", 6.0);
            for &at in &rows[range] {
                let server = &list[at];
                let players = sjk.get(&server.address).map_or(&[][..], Vec::as_slice);
                match self.server_row(ui, server, players, favourites.contains(&server.address), &mut pill) {
                    Some(RowAction::Open) => open = Some(server.address),
                    Some(RowAction::Star) => star = Some(server.address),
                    None => {}
                }
            }
            pill.finish();
        });
        if let Some(server) = star {
            self.toggle_favourite(server);
        }
        // Nothing is asked while a game started from here runs.
        if let Some(server) = open.filter(|_| !playing) {
            if self.servers_tab.open == Some(server) {
                self.servers_tab.open = None;
                self.servers.close();
            } else {
                self.open_server(server);
            }
        }
    }

    /// Show `server`'s players beside the list (not while a game started from here runs).
    pub(super) fn open_server(&mut self, server: SocketAddr) {
        if !self.playing() {
            self.servers_tab.open = Some(server);
            self.servers.open(server);
        }
    }

    fn server_row(&self, ui: &mut egui::Ui, server: &Server, sjk: &[Presence], favourite: bool, pill: &mut crate::fx::Pill) -> Option<RowAction> {
        let open = self.servers_tab.open == Some(server.address);
        let lit = ui.painter().add(egui::Shape::Noop);
        // The whole row opens it. Made first, so the star laid over it takes its clicks.
        let whole = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), ROW_HEIGHT));
        let whole = ui.interact(whole, egui::Id::new(("server-row", server.address)), egui::Sense::click());
        let pressed = whole.clone();
        let mut action = whole.on_hover_cursor(egui::CursorIcon::PointingHand).clicked().then_some(RowAction::Open);
        let row = ui.horizontal(|ui| {
            ui.set_height(ROW_HEIGHT);
            let star = RichText::new(if favourite { "★" } else { "☆" }).size(17.0).color(if favourite { GOLD_BRIGHT } else { theme::holo(120) });
            if ui
                .add_sized([STAR_WIDTH - 10.0, 24.0], egui::Label::new(star).sense(egui::Sense::click()))
                .on_hover_text(if favourite { "Take it out of SJK's favourites" } else { "Add it to SJK's favourites" })
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                action = Some(RowAction::Star);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let wide = ui.available_width() > 860.0;
                cell(ui, 58.0, |ui| ui.label(RichText::new(format!("{} ms", server.ping)).size(13.5).color(ping_colour(server.ping))));
                cell(ui, 92.0, |ui| {
                    let text = format!("{}/{}", server.humans, server.capacity);
                    let label = ui.label(strong(text, 15.0).color(if server.humans > 0 { theme::TEXT } else { DIM }));
                    // How full it is, under the count.
                    let bar = egui::Rect::from_min_size(label.rect.left_bottom() + Vec2::new(0.0, 3.0), Vec2::new(46.0, 3.0));
                    let share = f32::from(server.humans) / f32::from(server.capacity.max(1));
                    theme::meter(ui.painter(), bar, share, if share >= 0.9 { GOLD_BRIGHT } else { GOLD });
                    if server.bots() > 0 {
                        ui.label(RichText::new(format!("+{}", server.bots())).size(12.5).color(DIM)).on_hover_text("Bots");
                    }
                    label
                });
                if wide {
                    cell(ui, 96.0, |ui| ui.add(egui::Label::new(RichText::new(&server.game).size(13.5).color(DIM)).truncate()));
                }
                cell(ui, 86.0, |ui| ui.label(RichText::new(server.mode).size(13.5).color(DIM)));
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.add_space(5.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.add(egui::Label::new(name_job(&server.name, 15.5)).truncate());
                        if !sjk.is_empty() {
                            let names: Vec<String> = sjk.iter().map(|player| crate::chat::without_colours(&player.name)).collect();
                            super::pk3_tab::chip(ui, &format!("{} SJK", sjk.len()), GOLD).on_hover_text(names.join(", "));
                        }
                        if server.password {
                            super::pk3_tab::chip(ui, "password", DIM);
                        }
                    });
                    ui.label(RichText::new(&server.map).size(13.0).color(DIM));
                });
            });
        });
        // The open server on a lit band; the one under the pointer on the list's pill.
        let rect = row.response.rect.expand2(Vec2::new(8.0, 0.0));
        let band = rect.shrink2(Vec2::new(0.0, 2.0));
        let strength = ui.ctx().animate_bool_with_time(pressed.id.with("lit"), open, 0.3);
        let mut shapes = Vec::new();
        crate::fx::lit_band(&mut shapes, band, 6.0, crate::fx::pointer(ui.ctx()), strength);
        crate::fx::set(ui.painter(), lit, shapes);
        pill.offer_rect(pressed.id, band, open, ui.rect_contains_pointer(rect));
        pill.offer(band, open, &pressed);
        let rule = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - 1.0), rect.right_bottom());
        ui.painter().rect_filled(rule, 0.0, theme::holo(20));
        action
    }

    /// The open server beside the list: its players, SJK's marked, and Join.
    pub(super) fn servers_panel(&mut self, ctx: &egui::Context) {
        if self.tab != Tab::Servers {
            return;
        }
        let Some(address) = self.servers_tab.open else { return };
        let view = self.servers.view();
        let server = view.servers.iter().find(|server| server.address == address).cloned();
        let sjk = view.sjk.get(&address).cloned().unwrap_or_default();
        let status = view.open.as_ref().filter(|(open, _)| *open == address).map(|(_, status)| status.clone());
        for (key, picture) in &view.pictures {
            if let Some(picture) = picture
                && !self.servers_tab.pictures.contains_key(key)
            {
                let texture = ctx.load_texture(format!("picture-{}-{}", key.0, key.1), picture.clone(), egui::TextureOptions::LINEAR);
                self.servers_tab.pictures.insert(key.clone(), texture);
            }
        }
        drop(view);
        let favourite = self.servers_tab.favourites.as_ref().is_some_and(|favourites| favourites.contains(&address));
        let blocked = self.join_blocked();
        let (mut close, mut join, mut star) = (false, false, false);
        egui::SidePanel::right("server")
            .exact_width(PANEL_WIDTH)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(theme::RAISED).inner_margin(egui::Margin::symmetric(26, 20)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close = theme::window_button(ui, WindowButton::Close, 32.0).on_hover_text("Close").clicked();
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            let name = server.as_ref().map_or_else(|| address.to_string(), |server| server.name.clone());
                            ui.add(egui::Label::new(name_job(&name, 22.0)).truncate());
                        });
                    });
                });
                if let Some(server) = &server {
                    let meta = format!("{} · {} · {} · {} ms", server.map, server.mode, server.game, server.ping);
                    ui.label(RichText::new(meta).size(13.0).color(DIM));
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new(address.to_string()).size(13.0).color(HOLO));
                    if ui.small_button("Copy").clicked() {
                        ui.ctx().copy_text(address.to_string());
                    }
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    join = theme::main_button(ui, "Join", Vec2::new(140.0, 44.0), blocked.is_none())
                        .on_disabled_hover_text(blocked.unwrap_or_default())
                        .on_hover_text("Start Sun JK on this server")
                        .clicked();
                    ui.add_space(8.0);
                    star = ui.button(if favourite { "★ Favourite" } else { "☆ Add to favourites" }).clicked();
                });
                if let Some(why) = blocked {
                    ui.label(RichText::new(why).size(13.0).color(DIM));
                }
                ui.add_space(8.0);
                theme::rule(ui);
                ui.add_space(6.0);
                self.server_players(ui, server.as_ref(), status, &sjk);
            });
        if star {
            self.toggle_favourite(address);
        }
        if join {
            self.join(address);
        }
        if close || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.servers_tab.open = None;
            self.servers.close();
        }
    }

    fn server_players(&self, ui: &mut egui::Ui, server: Option<&Server>, status: Option<Status>, sjk: &[Presence]) {
        let players = match status {
            None | Some(Status::Asking) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Asking the server…").color(DIM));
                });
                return;
            }
            Some(Status::Failed(why)) => {
                ui.label(RichText::new(why).color(BAD));
                return;
            }
            Some(Status::Players(players)) => players,
        };
        let mut players = players;
        // The best score first; bots (no ping) after the players.
        players.sort_by(|a, b| (a.ping == 0).cmp(&(b.ping == 0)).then(b.score.cmp(&a.score)));
        let mut title = format!("Players ({})", players.len());
        if let Some(server) = server {
            title = format!("Players ({}/{})", players.len(), server.capacity);
        }
        ui.horizontal(|ui| {
            ui.label(strong(title, 14.0).color(HOLO));
            if !sjk.is_empty() {
                ui.label(RichText::new(format!("{} on SJK", sjk.len())).size(13.0).color(GOLD));
            }
        });
        ui.add_space(4.0);
        if players.is_empty() {
            ui.label(RichText::new("Nobody is playing.").color(DIM));
            return;
        }
        egui::ScrollArea::vertical().id_salt("server-players").auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for player in &players {
                let on_sjk = servers::sjk_player(&player.name, sjk);
                ui.horizontal(|ui| {
                    ui.set_min_height(PICTURE);
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let picture = on_sjk.and_then(|presence| self.servers_tab.pictures.get(&(presence.key_id.clone(), presence.avatar.clone())));
                    match picture {
                        Some(texture) => {
                            ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::splat(PICTURE)).corner_radius(PICTURE / 2.0));
                        }
                        None => {
                            ui.allocate_exact_size(Vec2::splat(PICTURE), egui::Sense::hover());
                        }
                    }
                    let bot = player.ping == 0;
                    let name = ui.add(egui::Label::new(name_job(&player.name, 15.0)).truncate());
                    if let Some(presence) = on_sjk {
                        let tick = presence.tick.shown(presence.verified);
                        if let Some(colour) = tick_colour(tick) {
                            ui.label(RichText::new("✔").size(14.0).color(colour));
                        }
                        if !presence.emoji.is_empty() {
                            ui.label(RichText::new(&presence.emoji).size(14.0));
                        }
                        let hub_name = crate::chat::without_colours(&presence.name);
                        name.on_hover_text(format!("On SJK as {hub_name}"));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if bot {
                            ui.label(RichText::new("bot").size(12.5).color(DIM));
                        } else {
                            ui.label(RichText::new(format!("{} ms", player.ping)).size(12.5).color(ping_colour(player.ping as u32)));
                        }
                        ui.label(RichText::new(player.score.to_string()).size(13.0).color(DIM));
                        if on_sjk.is_some() {
                            ui.label(RichText::new("SJK").size(11.5).color(GOLD));
                        }
                    });
                });
            }
        });
    }
}

enum RowAction {
    Open,
    Star,
}

/// A name in Jedi Academy's colours, as SJK lifts them.
pub(super) fn name_job(name: &str, size: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    for (text, colour) in coloured(name) {
        job.append(&text, 0.0, egui::TextFormat::simple(egui::FontId::proportional(size), colour));
    }
    job
}

/// The tick's colour as SJK writes beside it (`tick_badge::accent`); `None` for none.
fn tick_colour(tick: Tick) -> Option<Color32> {
    let [r, g, b] = match tick {
        Tick::None => return None,
        Tick::Gold | Tick::Other => [1.0, 0.82, 0.25],
        Tick::Jof => [0.35, 0.88, 1.0],
        Tick::Sith => [0.95, 0.3, 0.3],
        Tick::Jawa => [0.74, 0.55, 0.35],
        Tick::Jkr => [0.9, 0.46, 0.22],
        Tick::Staff => [1.0, 0.88, 0.55],
        Tick::Creator => [1.0, 0.5, 0.15],
    };
    Some(Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8))
}

pub(super) fn ping_colour(ping: u32) -> Color32 {
    match ping {
        0..100 => theme::TEXT,
        100..200 => DIM,
        _ => BAD,
    }
}
