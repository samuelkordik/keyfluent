//! Keyfluent egui application.

use eframe::egui::{self, vec2, Color32, FontId, Frame, Rect, RichText, Sense, Ui};
use kf_core::key::Key;
use kf_tmux::{pack, practice::Drill};
use std::time::Duration;

pub mod input;
pub mod probe;
mod terminal;
mod theme;
mod whats_new;
use input::{Action, Input};
use theme::*;

/// Window title.
pub const APP_NAME: &str = "Keyfluent";

/// Minimum window size in points (spec 6.6).
pub const MIN_WINDOW_SIZE: [f32; 2] = [1000.0, 700.0];

pub struct KeyfluentApp {
    drill: Result<Drill, String>,
    input: Option<Input>,
    paused: bool,
    news: bool,
}

impl Default for KeyfluentApp {
    fn default() -> Self {
        let drill = pack::basics()
            .map_err(|e| e.to_string())
            .and_then(|cards| {
                cards
                    .into_iter()
                    .find(|c| c.id == "split-h")
                    .ok_or_else(|| "Missing split-h card".to_owned())
            })
            .and_then(|card| Drill::new(&card));
        Self {
            drill,
            input: None,
            paused: false,
            news: false,
        }
    }
}

impl eframe::App for KeyfluentApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let drill = match &mut self.drill {
            Ok(drill) => drill,
            Err(message) => {
                ui.label(message.as_str());
                return;
            }
        };
        let ctx = ui.ctx().clone();
        let input = self.input.get_or_insert_with(|| {
            ctx.options_mut(|o| o.zoom_with_keyboard = false);
            Input::defaults(ctx.os() == egui::os::OperatingSystem::Mac)
        });
        let now = Duration::from_secs_f64(ctx.input(|i| i.time));
        // While What's New is open, keys belong to it, not to the simulator.
        if ctx.current_pass_index() == 0 && !self.news {
            for event in ctx.input(|i| i.raw.events.clone()) {
                match input.feed(&event) {
                    Some(Action::Pause) => self.paused = !self.paused,
                    Some(Action::Key(key)) if !self.paused => {
                        if !drill.met() {
                            drill.key(&key, now);
                        } else if Some(key) == Key::from_char('\n') {
                            drill.reset();
                        }
                    }
                    _ => {}
                }
            }
        }
        ui.style_mut().override_font_id = Some(FontId::monospace(BODY));
        *ui.visuals_mut() = egui::Visuals::dark();
        ui.visuals_mut().override_text_color = Some(FG);
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        ui.painter().rect_filled(ui.max_rect(), 0, BG);
        let (stripe, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.), Sense::hover());
        for (i, color) in STRIPE.into_iter().enumerate() {
            let width = stripe.width() / STRIPE.len() as f32;
            ui.painter().rect_filled(
                Rect::from_min_size(
                    stripe.min + vec2(i as f32 * width, 0.),
                    vec2(width, stripe.height()),
                ),
                0,
                color,
            );
        }
        Frame::NONE
            .inner_margin(egui::Margin::symmetric(EDGE as i8, GAP as i8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(text(" BASICS ", BG).background_color(PRIMARY));
                    ui.label(text("tmux · ungraded practice", MUTED));
                });
                ui.label(text(drill.card().intent.to_uppercase(), FG).size(INTENT));
                ui.add_space(GAP);
                panels(ui, drill);
                ui.horizontal(|ui| {
                    ui.set_height(EDGE);
                    ui.label(text("Keys", MUTED));
                    keycaps(ui, drill.recent());
                    if self.paused {
                        ui.label(text("Paused", FOCUS));
                    } else if drill.met() {
                        ui.label(text("Correct · Press Enter to replay", SUCCESS));
                    } else if drill.prefix_pending() {
                        ui.label(text("Prefix on", FOCUS));
                    } else if let Some(left) = drill.repeat_remaining(now) {
                        ui.label(text("Repeat", INFO));
                        ctx.request_repaint_after(left);
                    }
                });
            });
        Frame::NONE
            .fill(SURFACE)
            .inner_margin(egui::Margin::symmetric(EDGE as i8, GAP as i8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        text(ctx.format_shortcut(&Input::default_pause()), BG)
                            .background_color(PRIMARY),
                    );
                    if button(ui, if self.paused { "Resume" } else { "Pause" }) {
                        self.paused = !self.paused;
                        ctx.request_repaint();
                    }
                    if !self.paused && button(ui, "Reset") {
                        drill.reset();
                        ctx.request_repaint();
                    }
                    let right = egui::Layout::right_to_left(egui::Align::Center);
                    ui.with_layout(right, |ui| {
                        if button(ui, &format!("What’s New v{}", whats_new::VERSION)) {
                            self.news = !self.news;
                            ctx.request_repaint();
                        }
                    });
                });
            });
        if self.news {
            whats_new::window(&ctx, &mut self.news);
        }
    }
}

fn text(s: impl Into<String>, color: Color32) -> RichText {
    RichText::new(s).monospace().size(BODY).color(color)
}

fn button(ui: &mut Ui, label: &str) -> bool {
    // Tab, Enter and Space belong to the simulator during practice.
    let response = ui.add(
        egui::Button::new(text(label, FG))
            .sense(Sense::click() - Sense::focusable_noninteractive())
            .corner_radius(0)
            .min_size(vec2(0., BUTTON_HEIGHT)),
    );
    response.clicked() && ui.ctx().current_pass_index() == 0
}

fn panels(ui: &mut Ui, drill: &Drill) {
    let footer_height = EDGE + BUTTON_HEIGHT + 4. * GAP;
    let (area, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), ui.available_height() - footer_height),
        Sense::hover(),
    );
    let (left, right) = area.split_left_right_at_x(area.right() - GOAL_WIDTH);
    let mut main = panel(ui, left.with_max_x(left.right() - PAD), "terminal");
    let summary = match drill.pane_count() {
        Some(1) => "Terminal: 1 pane".to_owned(),
        Some(n) => format!("Terminal: {n} panes"),
        None => "Terminal: detached".to_owned(),
    };
    terminal::draw(&mut main, &drill.grid(), &summary, false);

    let mut goal = panel(ui, right, "goal");
    goal.allocate_ui(
        vec2(goal.available_width(), goal.available_width() * 0.6),
        |ui| {
            terminal::draw(ui, drill.goal_grid(), &drill.card().intent, true);
        },
    );
    goal.add_space(GAP);
    goal.horizontal(|ui| keycaps(ui, drill.answer()));
    goal.add_space(GAP);
    goal.label(&drill.card().teach);
}

fn panel(ui: &mut Ui, area: Rect, title: &str) -> Ui {
    ui.painter()
        .rect_stroke(area, 0, (1., MUTED), egui::StrokeKind::Inside);
    let mut title_ui =
        ui.new_child(egui::UiBuilder::new().max_rect(area.translate(vec2(PAD, -GAP))));
    title_ui.label(text(format!(" {title} "), MUTED).background_color(BG));
    ui.new_child(egui::UiBuilder::new().max_rect(area.shrink(PAD)))
}

fn keycaps(ui: &mut Ui, keys: &[Key]) {
    for key in keys {
        let notation = key.to_string();
        let label = key.keycaps().join("+");
        Frame::NONE
            .fill(FG)
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.label(text(label, BG).size(LEAD)).on_hover_text(notation);
            });
    }
}
