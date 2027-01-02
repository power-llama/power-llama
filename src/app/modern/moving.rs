//! A line that scrolls when it is too long for its place.

use std::time::{Duration, Instant};

use eframe::egui::{self, FontId, Rect, Vec2, text::LayoutJob};

use super::color;
use crate::theme::Color;

/// Time to read its beginning, each time that it comes back.
const HOLD: Duration = Duration::from_secs(2);
/// In points per second.
const SPEED: f32 = 40.0;
/// Between its end and its beginning, which follows.
const GAP: f32 = 48.0;
const FRAME: Duration = Duration::from_millis(33);

#[derive(Default)]
pub(super) struct Moving {
    text: String,
    /// When `text` changed.
    since: Option<Instant>,
    /// From the beginning to its return. Zero: the line has enough room.
    travel: f32,
}

impl Moving {
    /// How long it takes to show everything once.
    pub fn turn(&self) -> Duration {
        if self.travel == 0.0 {
            return Duration::ZERO;
        }
        HOLD + Duration::from_secs_f32(self.travel / SPEED)
    }

    /// At the top of `place`. Returns the height that it takes.
    pub fn write(
        &mut self,
        ui: &egui::Ui,
        place: Rect,
        text: &str,
        font: FontId,
        ink: Color,
    ) -> f32 {
        if self.text != text {
            text.clone_into(&mut self.text);
            self.since = None;
        }
        let ink = color(ink);
        let job = LayoutJob::simple_singleline(text.to_owned(), font, ink);
        let line = ui.painter().layout_job(job);
        let size = line.size();
        if size.x <= place.width() {
            self.travel = 0.0;
            self.since = None;
            ui.painter().galley(place.min, line, ink);
            return size.y;
        }
        self.travel = size.x + GAP;
        let since = self.since.get_or_insert_with(Instant::now).elapsed();
        let (moved, next) = step(since, self.travel);
        ui.ctx().request_repaint_after(next);
        let painter = ui
            .painter()
            .with_clip_rect(place.intersect(ui.painter().clip_rect()));
        let start = place.min - Vec2::new(moved, 0.0);
        painter.galley(start, line.clone(), ink);
        painter.galley(start + Vec2::new(self.travel, 0.0), line, ink);
        size.y
    }
}

/// How far the line is, and when to draw it again.
fn step(since: Duration, travel: f32) -> (f32, Duration) {
    let turn = HOLD.as_secs_f64() + f64::from(travel / SPEED);
    let now = Duration::from_secs_f64(since.as_secs_f64() % turn);
    match HOLD.checked_sub(now) {
        Some(left) => (0.0, left.max(FRAME)),
        None => ((now - HOLD).as_secs_f32() * SPEED, FRAME),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_then_moves_and_comes_back() {
        let at = |seconds| step(Duration::from_secs_f32(seconds), 400.0);
        // Nothing to draw while it waits.
        assert_eq!(at(0.5), (0.0, Duration::from_millis(1500)));
        assert_eq!(at(3.0), (SPEED, FRAME));
        assert_eq!(at(11.5).0, 380.0);
        assert_eq!(at(12.5), at(0.5));
    }
}
