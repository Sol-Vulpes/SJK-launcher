//! SJK's favourite servers beside the game pages (Settings: *Favourite servers beside
//! the game pages*): each with its map and players, a click from Join. Starred in the
//! Servers tab or SJK's own browser; only those servers are asked while it shows
//! (`servers.rs`, `Servers::beside`).

use super::servers_tab::{name_job, ping_colour};
use super::{App, DIM, Tab};
use crate::theme::{self, GOLD, GOLD_BRIGHT, HOLO, strong};
use eframe::egui::{self, RichText, Sense, Vec2};
use std::collections::BTreeSet;
use std::net::SocketAddr;

/// The panel's width at scale 1, its right margin included.
pub(super) const WIDTH: f32 = 330.0;
const RIGHT_MARGIN: f32 = 40.0;
const CARD_HEIGHT: f32 = 62.0;

impl App {
    /// The favourites the panel shows now, when it shows: on a game page, switched on
    /// in Settings, with GameData known and at least one server starred.
    pub(super) fn favourites_beside(&mut self) -> Option<BTreeSet<SocketAddr>> {
        let wanted = self.core.config().favourites_beside;
        if !wanted || !matches!(self.tab, Tab::Game(_)) || self.core.game_data().is_none() {
            return None;
        }
        let favourites = self.read_favourites();
        (!favourites.is_empty()).then_some(favourites)
    }

    pub(super) fn favourites_panel(&mut self, ctx: &egui::Context, favourites: &BTreeSet<SocketAddr>, s: f32) {
        let folder = self.core.game_data().map(|game_data| game_data.join("SJK"));
        let playing = self.playing();
        self.servers.beside(!playing, folder);
        let view = self.servers.view();
        let known: Vec<_> = favourites
            .iter()
            .map(|address| {
                let server = view.servers.iter().find(|server| server.address == *address).cloned();
                let sjk = view.sjk.get(address).map_or(0, Vec::len);
                (*address, server, sjk)
            })
            .collect();
        let asked = view.refreshed.is_some() || view.favourites_at.is_some();
        drop(view);
        let mut sorted = known;
        // The busiest first; those that did not answer last.
        sorted.sort_by_key(|(_, server, _)| std::cmp::Reverse(server.as_ref().map_or(-1, |server| i32::from(server.humans))));
        let blocked = self.join_blocked();
        let (mut join, mut open, mut all) = (None, None, false);
        egui::SidePanel::right("favourites")
            .exact_width(WIDTH * s)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: (RIGHT_MARGIN * s) as i8, top: (64.0 * s) as i8, bottom: 12 }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(strong("Favourite servers", 15.0 * s).color(HOLO));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        all = ui.link(RichText::new("All servers").size(13.5).color(GOLD_BRIGHT)).clicked();
                    });
                });
                ui.add_space(4.0);
                egui::ScrollArea::vertical().auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for (address, server, sjk) in &sorted {
                        match card(ui, *address, server.as_ref(), *sjk, asked, blocked) {
                            Some(Card::Join) => join = Some(*address),
                            Some(Card::Open) => open = Some(*address),
                            None => {}
                        }
                    }
                });
                if playing {
                    ui.label(RichText::new("Paused while you play").size(13.0).color(DIM));
                }
            });
        if let Some(address) = join {
            self.join(address);
        }
        if let Some(address) = open {
            self.tab = Tab::Servers;
            self.open_server(address);
        } else if all {
            self.tab = Tab::Servers;
        }
    }
}

enum Card {
    Join,
    Open,
}

/// One favourite: its name, map and players; Join on the right. A click elsewhere on
/// it opens it in the Servers tab.
fn card(ui: &mut egui::Ui, address: SocketAddr, server: Option<&crate::servers::Server>, sjk: usize, asked: bool, blocked: Option<&str>) -> Option<Card> {
    let (rect, whole) = ui.allocate_exact_size(Vec2::new(ui.available_width(), CARD_HEIGHT), Sense::click());
    let hovered = whole.hovered();
    let fill = if hovered { theme::raised(245) } else { theme::raised(215) };
    let stroke = egui::Stroke::new(1.0, if hovered { theme::holo(110) } else { theme::holo(45) });
    ui.painter().rect(rect, 6.0, fill, stroke, egui::StrokeKind::Inside);
    // A soft light under the pointer, the edge glowing nearest it; a click ripples.
    let mut light = Vec::new();
    let pointer = crate::fx::pointer(ui.ctx());
    crate::fx::spotlight(&mut light, rect, pointer, 1.0);
    crate::fx::glow_edge(&mut light, rect, 6.0, pointer, 1.0);
    ui.painter().extend(light);
    crate::fx::Press::of(ui.ctx(), whole.id.with("press"), &whole).ripple(ui.painter(), rect, 6.0, false);
    let mut action = whole.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Open it in Servers: its players").clicked().then_some(Card::Open);
    let inner = rect.shrink2(Vec2::new(12.0, 8.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
        let button = egui::Button::new(RichText::new("Join").color(if blocked.is_none() { GOLD_BRIGHT } else { DIM }));
        if ui.add_enabled(blocked.is_none(), button).on_hover_text("Start Sun JK on this server").on_disabled_hover_text(blocked.unwrap_or_default()).clicked()
        {
            action = Some(Card::Join);
        }
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            match server {
                Some(server) => {
                    ui.add(egui::Label::new(name_job(&server.name, 15.0)).truncate());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let players = format!("{}/{}", server.humans, server.capacity);
                        ui.label(strong(players, 13.5).color(if server.humans > 0 { theme::TEXT } else { DIM }));
                        if sjk > 0 {
                            super::pk3_tab::chip(ui, &format!("{sjk} SJK"), GOLD);
                        }
                        ui.label(RichText::new(format!("{} ms", server.ping)).size(12.5).color(ping_colour(server.ping)));
                        ui.add(egui::Label::new(RichText::new(&server.map).size(12.5).color(DIM)).truncate());
                    });
                }
                None => {
                    ui.add(egui::Label::new(RichText::new(address.to_string()).size(15.0)).truncate());
                    ui.label(RichText::new(if asked { "Not answering" } else { "Asking…" }).size(12.5).color(DIM));
                }
            }
        });
    });
    action
}
