//! Position glyphs individually so shaping never joins neighbouring cells.
use eframe::egui::{vec2, Align2, FontId, Painter, Rect, Role, Sense, Ui, WidgetInfo};
use kf_core::grid::{CellGrid, StyleRole::*};

use crate::theme::*;

pub fn draw(ui: &mut Ui, grid: &CellGrid, summary: &str, miniature: bool) {
    let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, summary));
    let painter = ui.painter_at(area);
    let size = area.size() / vec2(grid.cols.into(), grid.rows.into());
    let font = FontId::monospace((size.x / 0.6).min(size.y / 1.2));
    for y in 0..grid.rows {
        for x in 0..grid.cols {
            let Some(cell) = grid.get(x, y) else { continue };
            let rect = Rect::from_min_size(area.min + size * vec2(x.into(), y.into()), size);
            let (ink, fill) = match cell.role {
                Border | ActiveBorder => {
                    border(&painter, rect, cell.ch, cell.role == ActiveBorder);
                    continue;
                }
                Normal => (FG, BG),
                Dim => (MUTED, BG),
                StatusBar | StatusCurrent => (BG, SUCCESS),
                Prompt | StatusMessage => (BG, FOCUS),
                Indicator | Selection => (BG, PRIMARY),
            };
            if fill != BG {
                painter.rect_filled(rect, 0, fill);
            }
            if !miniature && cell.ch != ' ' {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    cell.ch,
                    font.clone(),
                    ink,
                );
            }
        }
    }
    if miniature {
        painter.rect_stroke(area, 0, (1., MUTED), eframe::egui::StrokeKind::Inside);
    }
}

fn border(painter: &Painter, rect: Rect, ch: char, active: bool) {
    let stroke = (1., if active { SUCCESS } else { MUTED });
    for (joins, edge) in [
        ("│┼├┤┴└┘", rect.center_top()),
        ("│┼├┤┬┌┐", rect.center_bottom()),
        ("─┼┤┬┴┐┘", rect.left_center()),
        ("─┼├┬┴┌└", rect.right_center()),
    ] {
        if joins.contains(ch) {
            painter.line_segment([rect.center(), edge], stroke);
        }
    }
}
