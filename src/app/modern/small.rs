//! The small player of the modern view: what plays, and the buttons that one needs the most.

use eframe::egui::{
    self, Align2, CornerRadius, PointerButton, Pos2, Rect, Sense, Vec2, ViewportCommand,
};

use super::icons::Icon;
use super::{Look, MOUSE, button, color, middle, radius};
use crate::app::App;
use crate::app::command::Command;
use crate::app::menu::Page;
use crate::theme::Place;

pub const SIZE: Vec2 = Vec2::new(412.0, 174.0);

const MARGIN: f32 = 12.0;
/// Between the cover and the rest.
const GAP: f32 = 16.0;

impl App {
    pub(super) fn show_small(&mut self, ui: &egui::Ui) -> Vec<Command> {
        let theme = &*self.themes.small.clone();
        let mut commands = Vec::new();
        let whole = ui.max_rect();
        theme.frame(ui.painter(), whole, &theme.window);
        // Below the rest: it moves the window from anywhere else.
        let held = ui.interact(whole, ui.scope_id().with("small player"), MOUSE);
        if held.double_clicked() {
            commands.push(Command::ToggleSmall);
        } else if held.drag_started_by(PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if held.secondary_clicked() {
            commands.push(Command::OpenMenu(Page::Main));
        }
        let wheel = ui.input(|input| input.smooth_scroll_delta().y);
        if ui.rect_contains_pointer(whole) && wheel != 0.0 {
            commands.push(Command::ChangeVolume(wheel / 40.0 * 0.04));
        }

        let corner = CornerRadius {
            nw: 0,
            ne: 0,
            ..radius(theme.window.rounding)
        };
        let (above, edge) = whole.split_top_bottom_at_y(whole.bottom() - theme.bottom.height);
        theme.fill(ui.painter(), edge, corner, &theme.bottom.background);
        let is_edge = theme.position.place == Place::Edge;
        let above = if is_edge {
            let (above, rail) =
                above.split_top_bottom_at_y(above.bottom() - theme.position.slide.size);
            self.show_slide(ui, theme, rail);
            above
        } else {
            above
        };
        let inside = above.shrink(MARGIN);
        let cover = Rect::from_min_size(inside.min, Vec2::splat(inside.height()));
        self.show_cover(ui, theme, cover);
        let room = inside.with_min_x(cover.right() + GAP);

        let (top, rest) = room.split_top_bottom_at_y(room.top() + 28.0);
        let mut right = top.right();
        for (icon, key, command) in [
            (Icon::Close, "menu-exit", Command::Exit),
            (Icon::Large, "modern-large", Command::ToggleSmall),
        ] {
            let place =
                Rect::from_center_size(Pos2::new(right - 14.0, top.center().y), Vec2::splat(28.0));
            let look = Look {
                icon,
                size: 16.0,
                color: theme.title_bar.buttons,
            };
            if button(ui, theme, place, look, &self.i18n.text(key)) {
                commands.push(command);
            }
            right -= 28.0;
        }
        let (title, _) = self.song();
        let message = self.message.as_ref().map(|(text, _)| text.as_str());
        let text = message.unwrap_or(&title);
        let font = theme.title_font(ui, 18.0);
        let place = middle(ui, top.with_max_x(right - 4.0), &font);
        self.modern
            .title
            .write(ui, place, text, font, theme.song.title);

        let (line, _) = rest.split_top_bottom_at_y(rest.top() + 18.0);
        let time = self.time_line();
        let font = theme.font(ui, 14.0);
        // The digits may have several widths: it does not move at each second.
        let (now, end) = time.split_at(time.find(" /").unwrap_or(time.len()));
        let widest = now.replace(|c: char| c.is_ascii_digit(), "0") + end;
        let widest = ui
            .painter()
            .layout_no_wrap(widest, font.clone(), color(theme.song.title));
        let time = ui.painter().text(
            line.right_center() - egui::vec2(widest.size().x, 0.0),
            Align2::LEFT_CENTER,
            time,
            font,
            color(theme.song.title),
        );
        if ui
            .interact(time, ui.scope_id().with("time"), Sense::CLICK)
            .clicked()
        {
            commands.push(Command::ToggleTime);
        }
        if let Some(artist) = &self.metadata.artist {
            let room = line.with_max_x(time.left() - 8.0);
            let font = theme.font(ui, 14.0);
            let place = middle(ui, room, &font);
            self.modern
                .artist
                .write(ui, place, artist, font, theme.song.artist);
        }

        let middle = if is_edge {
            room.bottom() - 25.0
        } else {
            let slide = room.with_min_y(room.bottom() - 16.0);
            self.show_slide(ui, theme, slide);
            slide.top() - 33.0
        };
        let center = Pos2::new(room.center().x, middle);
        let at = |x: f32, size: f32| {
            Rect::from_center_size(center + Vec2::new(x, 0.0), Vec2::splat(size))
        };
        for (x, icon, key, command) in [
            (-63.0, Icon::Previous, "menu-previous", Command::Previous),
            (63.0, Icon::Next, "menu-next", Command::Next),
        ] {
            let look = Look {
                icon,
                size: 26.0,
                color: theme.button.color,
            };
            if button(ui, theme, at(x, 44.0), look, &self.i18n.text(key)) {
                commands.push(command);
            }
        }
        self.show_main_button(ui, theme, at(0.0, 50.0), 26.0, &mut commands);
        theme.border(
            ui.painter(),
            whole,
            radius(theme.window.rounding),
            theme.window.border,
        );
        commands
    }
}
