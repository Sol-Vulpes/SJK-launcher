//! SJK chat's window (`crate::chat` reads and sends): the messages grouped by who
//! said them, links that open, a right click to copy, the field that keeps its focus,
//! and the list that stays at the newest line unless the player scrolled up, then
//! offers a jump back. Everything is drawn in the launcher's own look, SJK's or JoF's.

use super::{App, BAD, DIM, GAMES, coloured};
use crate::chat::{Line, Status};
use crate::theme::{self, GOLD, GOLD_BRIGHT, HOLO, SPACE, WindowButton, display};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Vec2};
use std::ops::Range;
use std::sync::Arc;

/// Lines from one player this close together share one name.
const GROUPED: i64 = 5 * 60;
/// The character count shows from this share of the limit on.
const COUNT_FROM: usize = sjk_identity::chat::TEXT_MAX * 4 / 5;

/// What the window keeps between frames.
#[derive(Default)]
pub(super) struct ChatUi {
    pub(super) open: bool,
    draft: String,
    /// Why the draft could not go, said over the field.
    error: Option<String>,
    /// The newest line the player has seen: the window had the focus and showed the
    /// bottom of the list.
    seen: u64,
    /// The newest line the list showed at its bottom, focused or not.
    seen_at_bottom: u64,
    /// The list showed its bottom last frame.
    at_bottom: bool,
    /// Scroll to the newest line this frame.
    jump: bool,
    /// Put the cursor in the field this frame.
    focus_field: bool,
    /// Lines from others the player has not seen yet (the Chat tab's badge).
    pub(super) unread: usize,
    /// The title the window was last given.
    title: String,
}

impl ChatUi {
    /// Closed, or `open` when the launcher starts with it.
    pub(super) fn new(open: bool) -> Self {
        Self { open, focus_field: open, jump: open, ..Default::default() }
    }
}

impl App {
    /// Open the SJK chat window, or bring it forward.
    pub(super) fn open_chat(&mut self, ctx: &egui::Context) {
        if self.chat_ui.open {
            ctx.send_viewport_cmd_to(chat_viewport(), egui::ViewportCommand::Focus);
        }
        self.chat_ui.open = true;
        self.chat_ui.focus_field = true;
        self.chat_ui.jump = true;
    }

    /// SJK chat in a window of its own, beside the launcher's. It reads the hub only
    /// while open, and not while a game started from here runs (the game reads it).
    pub(super) fn chat_window(&mut self, ctx: &egui::Context) {
        let playing = GAMES.iter().any(|&game| self.core.running(game));
        let folder = self.core.game_data().map(|game_data| game_data.join("SJK"));
        self.chat.set_active(self.chat_ui.open, playing, folder);
        if !self.chat_ui.open {
            self.chat_ui.unread = 0;
            return;
        }
        let builder = egui::ViewportBuilder::default()
            .with_title("SJK chat")
            .with_inner_size([480.0, 680.0])
            .with_min_inner_size([360.0, 420.0])
            .with_icon(Arc::clone(&self.icon))
            .with_decorations(false);
        ctx.show_viewport_immediate(chat_viewport(), builder, |ctx, _| {
            if ctx.input(|input| input.viewport().close_requested()) {
                self.chat_ui.open = false;
            }
            self.chat_page(ctx);
            super::window_edges(ctx);
        });
    }

    /// The chat's page, in the window `ctx` draws.
    pub(super) fn chat_page(&mut self, ctx: &egui::Context) {
        let view = self.chat.view();
        let (status, lines, online, own, own_name, sending, refused) =
            (view.status.clone(), view.lines.clone(), view.online, view.own_key.clone(), view.own_name.clone(), view.sending, view.refused.clone());
        drop(view);
        let live = status == Status::Live;
        self.chat_seen(ctx, &lines, &own);

        egui::TopBottomPanel::top("chat-bar")
            .frame(egui::Frame::NONE.fill(SPACE).inner_margin(egui::Margin { left: 22, right: 12, top: 12, bottom: 8 }))
            .show_separator_line(false)
            .show(ctx, |ui| {
                // The bar is the title bar: made first, so the buttons over it take their clicks.
                let bar = Rect::from_min_max(ctx.screen_rect().min, egui::pos2(ctx.screen_rect().right(), ui.max_rect().top() + 40.0));
                let bar = ui.interact(bar, egui::Id::new("chat-title-bar"), Sense::click_and_drag());
                if bar.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }
                ui.horizontal(|ui| {
                    ui.set_min_height(32.0);
                    ui.label(display("SJK chat", 24.0).color(theme::TEXT));
                    let (dot, words) = match &status {
                        Status::Live => (GOLD, format!("{online} online")),
                        Status::Paused => (DIM, "paused".to_owned()),
                        Status::Unavailable(_) | Status::Failing(_) => (BAD, "offline".to_owned()),
                        Status::Idle | Status::Connecting => (DIM, "connecting".to_owned()),
                    };
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.5, dot);
                    ui.label(RichText::new(words).size(13.5).color(DIM));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if theme::window_button(ui, WindowButton::Close, 32.0).on_hover_text("Close").clicked() {
                            self.chat_ui.open = false;
                        }
                        if theme::window_button(ui, WindowButton::Minimise, 32.0).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                    });
                });
                ui.add_space(6.0);
                theme::rule(ui);
            });

        egui::TopBottomPanel::bottom("chat-field")
            .frame(egui::Frame::NONE.fill(SPACE).inner_margin(egui::Margin { left: 22, right: 22, top: 0, bottom: 18 }))
            .show_separator_line(false)
            .show(ctx, |ui| {
                theme::rule(ui);
                ui.add_space(12.0);
                if let Some(why) = self.chat_ui.error.clone().or(refused) {
                    ui.add(egui::Label::new(RichText::new(why).size(13.5).color(BAD)).wrap());
                    ui.add_space(4.0);
                }
                let mut send = false;
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ready = live && !sending && !self.chat_ui.draft.trim().is_empty();
                        send |= theme::main_button(ui, if sending { "Sending" } else { "Send" }, Vec2::new(86.0, 38.0), ready).clicked();
                        let count = self.chat_ui.draft.chars().count();
                        if count >= COUNT_FROM {
                            let colour = if count > sjk_identity::chat::TEXT_MAX { BAD } else { DIM };
                            ui.label(RichText::new(format!("{count}/{}", sjk_identity::chat::TEXT_MAX)).size(13.0).color(colour));
                        }
                        let hint = if live { "Message SJK chat (Enter sends)" } else { "Not connected" };
                        let field = ui.add_enabled(
                            live,
                            egui::TextEdit::singleline(&mut self.chat_ui.draft)
                                .id(egui::Id::new("chat-draft"))
                                .hint_text(hint)
                                .desired_width(f32::INFINITY)
                                .margin(Vec2::new(10.0, 9.0)),
                        );
                        if field.changed() {
                            self.chat_ui.error = None;
                        }
                        if field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter)) {
                            send = true;
                            self.chat_ui.focus_field = true;
                        }
                        if live && std::mem::take(&mut self.chat_ui.focus_field) {
                            field.request_focus();
                        }
                    });
                });
                if send && !sending {
                    match self.chat.send(&self.chat_ui.draft) {
                        Ok(()) => {
                            self.chat_ui.draft.clear();
                            self.chat_ui.jump = true;
                        }
                        Err(why) => self.chat_ui.error = Some(why),
                    }
                }
            });

        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(SPACE).inner_margin(egui::Margin { left: 22, right: 14, top: 8, bottom: 8 })).show(
            ctx,
            |ui| {
                let note = match &status {
                    Status::Idle | Status::Connecting => Some(("Connecting to SJK chat…".to_owned(), DIM)),
                    Status::Paused => Some(("Paused while you play: SJK chat is in the game".to_owned(), DIM)),
                    Status::Unavailable(why) => Some((why.clone(), BAD)),
                    Status::Failing(why) => Some((format!("{why}, trying again"), BAD)),
                    Status::Live => None,
                };
                if let Some((text, colour)) = note {
                    ui.add(egui::Label::new(RichText::new(text).color(colour)).wrap());
                    ui.add_space(8.0);
                }
                if live && lines.is_empty() {
                    ui.label(RichText::new("Nothing said yet.").color(DIM));
                }
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs() as i64);
                let jump = std::mem::take(&mut self.chat_ui.jump);
                let mut copied = None;
                let output = egui::ScrollArea::vertical().auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let mut previous: Option<&Line> = None;
                    for line in &lines {
                        let follows = previous.is_some_and(|before| before.key_id == line.key_id && line.at - before.at < GROUPED);
                        ui.add_space(if follows { 3.0 } else { 12.0 });
                        let looks = Looks { own: line.key_id == own, mentions: mentions(&line.text, &own_name), follows, now };
                        if let Some(text) = chat_line(ui, line, looks) {
                            copied = Some(text);
                        }
                        previous = Some(line);
                    }
                    ui.add_space(6.0);
                    if jump {
                        ui.scroll_to_cursor(Some(egui::Align::BOTTOM));
                    }
                });
                if let Some(text) = copied {
                    ctx.copy_text(text);
                }
                let bottom = output.state.offset.y + output.inner_rect.height() >= output.content_size.y - 4.0;
                self.chat_ui.at_bottom = bottom || jump;
                // Scrolled up while lines came: a way back down.
                let newer = lines.iter().filter(|line| line.id > self.chat_ui.seen_at_bottom).count();
                if !self.chat_ui.at_bottom && newer > 0 {
                    let words = if newer == 1 { "1 new message ↓".to_owned() } else { format!("{newer} new messages ↓") };
                    let at = egui::pos2(output.inner_rect.center().x, output.inner_rect.bottom() - 22.0);
                    if pill(ui, at, &words).clicked() {
                        self.chat_ui.jump = true;
                    }
                }
            },
        );
    }

    /// Keep what was seen, the unread count and the window's title up to date.
    fn chat_seen(&mut self, ctx: &egui::Context, lines: &std::collections::VecDeque<Line>, own: &str) {
        let newest = lines.back().map_or(0, |line| line.id);
        let state = &mut self.chat_ui;
        // The first lines (the backlog), or ids going back after the hub restarted: nothing new.
        if state.seen == 0 || newest < state.seen {
            state.seen = newest;
            state.seen_at_bottom = newest;
        }
        let (focused, minimised) = ctx.input(|input| (input.viewport().focused.unwrap_or(true), input.viewport().minimized.unwrap_or(false)));
        if state.at_bottom {
            state.seen_at_bottom = newest;
            if focused && !minimised {
                state.seen = newest;
            }
        }
        state.unread = lines.iter().filter(|line| line.id > state.seen && line.key_id != own).count();
        let title = if state.unread > 0 { format!("({}) SJK chat", state.unread) } else { "SJK chat".to_owned() };
        if title != state.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            state.title = title;
        }
    }
}

pub(super) fn chat_viewport() -> egui::ViewportId {
    egui::ViewportId::from_hash_of("sjk-chat")
}

/// How one line is drawn.
#[derive(Clone, Copy)]
struct Looks {
    own: bool,
    /// It names the player.
    mentions: bool,
    /// Same player as the line before, soon after: no name again.
    follows: bool,
    now: i64,
}

/// Does `text` name the player (`name`, colour codes already gone)? Whole words only,
/// and not for names of one or two letters.
fn mentions(text: &str, name: &str) -> bool {
    let name = name.trim().to_lowercase();
    if name.chars().count() < 3 {
        return false;
    }
    let text = text.to_lowercase();
    text.match_indices(&name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// The web links in `text`, as char ranges.
fn links(text: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut at = 0;
    for word in text.split_inclusive(char::is_whitespace) {
        let length = word.chars().count();
        // An opening bracket or quote before a link, and a sentence's full stop or a
        // closing bracket after it, are not part of it.
        let bare = word.trim_end().trim_start_matches(['(', '[', '<', '"', '\'']);
        let skipped = word.chars().count() - word.trim_start_matches(['(', '[', '<', '"', '\'']).chars().count();
        let lower = bare.to_ascii_lowercase();
        if lower.starts_with("https://") || lower.starts_with("http://") {
            let link = bare.trim_end_matches(['.', ',', '!', '?', ')', ']', '>', ';', ':', '"', '\'']);
            if link.len() > "https://".len() {
                let start = at + skipped;
                found.push(start..start + link.chars().count());
            }
        }
        at += length;
    }
    found
}

/// One message: the name in its colours, the tick, Staff and the time on a row of
/// their own (not for a line that follows the same player's), then the text with
/// its links. The player's own lines carry a thin mark at their left; lines that
/// name them are lit. A right click copies. Returns text to copy, if asked.
fn chat_line(ui: &mut egui::Ui, line: &Line, looks: Looks) -> Option<String> {
    use egui::text::{LayoutJob, TextFormat};
    let top = ui.cursor().top();
    if !looks.follows {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let mut job = LayoutJob::default();
            let strong = egui::FontId::new(15.0, egui::FontFamily::Name("body-strong".into()));
            for (text, colour) in coloured(&line.name) {
                job.append(&text, 0.0, TextFormat::simple(strong.clone(), colour));
            }
            ui.add(egui::Label::new(job).truncate());
            if line.verified {
                ui.label(RichText::new("✔").size(13.0).color(GOLD_BRIGHT)).on_hover_text("Verified");
            }
            if line.staff {
                super::pk3_tab::chip(ui, "Staff", HOLO);
            }
            ui.label(RichText::new(crate::chat::short_ago(line.at, looks.now)).size(12.5).color(DIM)).on_hover_text(crate::chat::ago(line.at, looks.now));
        });
        ui.add_space(1.0);
    }
    // The text, its links underlined in the line-work colour.
    let body = egui::FontId::proportional(15.0);
    let ranges = links(&line.text);
    let mut job = LayoutJob::default();
    let plain = TextFormat::simple(body.clone(), theme::CHAT_TEXT);
    let link = TextFormat { underline: egui::Stroke::new(1.0, HOLO), ..TextFormat::simple(body, HOLO) };
    let chars: Vec<char> = line.text.chars().collect();
    let mut at = 0;
    for range in &ranges {
        job.append(&chars[at..range.start].iter().collect::<String>(), 0.0, plain.clone());
        job.append(&chars[range.clone()].iter().collect::<String>(), 0.0, link.clone());
        at = range.end;
    }
    job.append(&chars[at..].iter().collect::<String>(), 0.0, plain);
    let (pos, galley, response) = egui::Label::new(job).wrap().sense(Sense::click()).layout_in_ui(ui);
    let under = response.hover_pos().map(|pointer| galley.cursor_from_pos(pointer - pos).index);
    let hovered_link = under.and_then(|index| ranges.iter().find(|range| range.contains(&index) || range.end == index));
    let url = |range: &Range<usize>| chars[range.clone()].iter().collect::<String>();
    ui.painter().galley(pos, galley, theme::CHAT_TEXT);
    let mut copy = None;
    let response = if let Some(range) = hovered_link {
        let target = url(range);
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(&target);
        if response.clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&target));
        }
        response
    } else {
        response
    };
    let link_under = hovered_link.map(url);
    response.context_menu(|ui| {
        if ui.button("Copy message").clicked() {
            copy = Some(line.text.clone());
            ui.close();
        }
        if let Some(target) = &link_under
            && ui.button("Copy link").clicked()
        {
            copy = Some(target.clone());
            ui.close();
        }
        if ui.button("Copy name").clicked() {
            copy = Some(crate::chat::without_colours(&line.name));
            ui.close();
        }
    });
    let rect = Rect::from_min_max(egui::pos2(ui.max_rect().left(), top), egui::pos2(ui.max_rect().right(), ui.cursor().top()));
    if looks.mentions {
        ui.painter().rect_filled(rect.expand2(Vec2::new(8.0, 2.0)), 4.0, theme::gold(26));
    }
    if looks.own {
        // The player's own lines: a faint band in a thin gold edge, never a mark at their side.
        let band = rect.expand2(Vec2::new(8.0, 2.0));
        ui.painter().rect_filled(band, 4.0, theme::holo(10));
        ui.painter().rect_stroke(band, 4.0, egui::Stroke::new(1.0, theme::gold(70)), egui::StrokeKind::Inside);
    }
    copy
}

/// A small floating button over the list's foot.
fn pill(ui: &mut egui::Ui, centre: Pos2, words: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(words.to_owned(), egui::FontId::proportional(13.5), SPACE);
    let rect = Rect::from_center_size(centre, galley.size() + Vec2::new(24.0, 10.0));
    let response = ui.interact(rect, egui::Id::new("chat-jump"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let fill: Color32 = if response.hovered() { GOLD_BRIGHT } else { GOLD };
    let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("chat-jump-layer")));
    painter.rect_filled(rect, rect.height() / 2.0, fill);
    painter.galley(rect.center() - galley.size() / 2.0, galley, SPACE);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_found_without_what_follows_them() {
        let text = "see https://sjk.dfox.app/x, or (http://a.b/c). not www.x nor https://";
        let found: Vec<String> = links(text).into_iter().map(|range| text.chars().skip(range.start).take(range.len()).collect()).collect();
        assert_eq!(found, ["https://sjk.dfox.app/x", "http://a.b/c"]);
        assert_eq!(links("é https://é.fr"), vec![2..14]);
    }

    #[test]
    fn mentions_are_whole_words() {
        assert!(mentions("hi Sol!", "sol"));
        assert!(mentions("SOL", "Sol"));
        assert!(!mentions("solid", "Sol"));
        assert!(!mentions("hi Al", "Al"));
    }
}
