//! What's New: the released changes from CHANGELOG.md, built into the app.
use crate::{text, theme::*};
use eframe::egui::{self, vec2, Key};

const CHANGELOG: &str = include_str!("../../../CHANGELOG.md");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// One line of the changelog, ready to draw.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    Version(String),
    Group(String),
    Item { lead: String, text: String },
}

/// Released versions only, newest first; the Unreleased section stays out.
pub fn parse(markdown: &str) -> Vec<Line> {
    let plain = |s: &str| s.replace("**", "").replace('`', "");
    let mut out = Vec::new();
    let mut released = false;
    let mut in_item = false;
    for line in markdown.lines() {
        if let Some(head) = line.strip_prefix("## [") {
            in_item = false;
            released = !head.to_lowercase().starts_with("unreleased");
            if released {
                out.push(Line::Version(
                    head.replacen(']', "", 1).replace(" - ", " · "),
                ));
            }
        } else if !released {
            continue;
        } else if let Some(title) = line.strip_prefix("### ") {
            in_item = false;
            out.push(Line::Group(title.trim().to_owned()));
        } else if let Some(item) = line.strip_prefix("- ") {
            in_item = true;
            let (lead, text) = item
                .strip_prefix("**")
                .and_then(|rest| rest.split_once("**"))
                .unwrap_or(("", item));
            out.push(Line::Item {
                lead: plain(lead),
                text: plain(text.trim()),
            });
        } else if in_item && line.starts_with(' ') {
            if let Some(Line::Item { text, .. }) = out.last_mut() {
                text.push(' ');
                text.push_str(&plain(line.trim()));
            }
        }
    }
    out
}

/// Draws the window. Esc or the close button clears `open`.
pub fn window(ctx: &egui::Context, open: &mut bool) {
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        *open = false;
    }
    egui::Window::new(text("What’s New", FG))
        .open(open)
        .collapsible(false)
        .default_width(520.)
        .vscroll(true)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0., 0.))
        .show(ctx, |ui| {
            ui.label(text(format!("You have version {VERSION}."), FG));
            let lines = parse(CHANGELOG);
            if lines.is_empty() {
                ui.label(text(
                    "Changes are listed here from the next release.",
                    MUTED,
                ));
            }
            for line in lines {
                match line {
                    Line::Version(v) => {
                        ui.add_space(GAP);
                        ui.label(text(format!("Version {v}"), PRIMARY).size(LEAD));
                    }
                    Line::Group(g) => {
                        ui.label(text(g, MUTED));
                    }
                    Line::Item { lead, text: body } => {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(text("•", FG));
                            if !lead.is_empty() {
                                ui.label(text(lead, FOCUS));
                            }
                            ui.label(text(body, FG));
                        });
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn released_versions_only() {
        let log = "# Changelog\n\n## [Unreleased]\n\n### Added\n- Secret plan\n\n\
                   ## [0.2.0] - 2026-12-24\n\n### Added\n- **Export.** Choose `File`,\n  then Export.\n\n\
                   ### Fixed\n- It opens.\n";
        let item = |lead: &str, text: &str| Line::Item {
            lead: lead.to_owned(),
            text: text.to_owned(),
        };
        assert_eq!(
            parse(log),
            vec![
                Line::Version("0.2.0 · 2026-12-24".to_owned()),
                Line::Group("Added".to_owned()),
                item("Export.", "Choose File, then Export."),
                Line::Group("Fixed".to_owned()),
                item("", "It opens."),
            ]
        );
    }
}
