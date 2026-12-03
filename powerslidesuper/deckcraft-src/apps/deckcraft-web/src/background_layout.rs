//! Shared geometry for the compact Insert Background dialog.
use egui::{Rect, Vec2};

pub(crate) fn preview_size(width: f32, ratio: f32, max_height: f32) -> Vec2 {
    Vec2::new(width, (width / ratio.max(0.01)).min(max_height).max(1.0))
}

pub(crate) fn slide_rect(area: Rect, ratio: f32) -> Rect {
    let ratio = ratio.max(0.01);
    let height = area.height().min(area.width() / ratio);
    Rect::from_center_size(area.center(), Vec2::new(height * ratio, height))
}

pub(crate) fn mode_width(width: f32, gap: f32) -> f32 {
    ((width - 2.0 * gap) / 3.0).max(1.0)
}

pub(crate) fn footer_widths(width: f32, gap: f32) -> (f32, f32, f32, f32) {
    // Three controls plus a flexible spacer. The last button ends at the right edge.
    let available = (width - 3.0 * gap).max(3.0);
    let scale = (available / 222.0).min(1.0);
    let remove = 64.0 * scale;
    let cancel = 64.0 * scale;
    let apply = 94.0 * scale;
    (remove, (available - remove - cancel - apply).max(0.0), cancel, apply)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_spans_body_and_slide_preserves_aspect() {
        for width in [180.0, 240.0, 300.0] {
            for ratio in [0.5, 1.0, 4.0/3.0, 16.0/9.0, 3.0] {
                let size = preview_size(width, ratio, 148.0);
                let area = Rect::from_min_size(egui::pos2(15.0, 20.0), size);
                let slide = slide_rect(area, ratio);
                assert_eq!(area.width(), width);
                assert!(size.y <= 148.0);
                assert!((slide.width() / slide.height() - ratio).abs() < 0.001);
                assert!(area.contains(slide.min) || (area.min - slide.min).length() < 0.001);
                assert!(slide.left() >= area.left()-0.001 && slide.right() <= area.right()+0.001);
                assert!(slide.top() >= area.top()-0.001 && slide.bottom() <= area.bottom()+0.001);
                assert!((slide.center() - area.center()).length() < 0.001);
            }
        }
    }
    #[test]
    fn segments_and_footer_share_body_edges() {
        for width in [180.0, 240.0, 300.0] {
            let gap = 5.0;
            assert!((3.0 * mode_width(width, gap) + 2.0 * gap - width).abs() < 0.001);
            let (remove, space, cancel, apply) = footer_widths(width, gap);
            assert!((remove + space + cancel + apply + 3.0 * gap - width).abs() < 0.001);
            assert!(space >= 0.0 && remove > 0.0 && cancel > 0.0 && apply > 0.0);
        }
    }
}
