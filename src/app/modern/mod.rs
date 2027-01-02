//! The modern view: a single window of our own, which can be resized, in the place of the three that
//! skins draw. Its look comes from `theme`, and what it does from `Command`s, as in the classic one.

mod cover;
pub(super) mod dress;
mod equalizer;
mod icons;
mod list;
mod moving;
mod small;

use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Key, Modifiers, Pos2, Rect, Response, Role,
    Sense, Stroke, StrokeKind, Vec2, ViewportCommand, ViewportId, WidgetInfo,
    text::{LayoutJob, TextWrapping},
};
use eframe::emath::GuiRounding;

use super::command::Command;
use super::dialogs::Paste;
use super::files::Request;
use super::menu::Page;
use super::messages::MESSAGE;
use super::{App, NAME, Panel, shape, splash, window};
use crate::config::Config;
use crate::playlist::search::Index;
use crate::render::duration_text;
use crate::render::main_window::Playback;
use crate::skin::GenericColors;
use crate::theme::{Color, Fill, Palette, Place, Slide, Style};
use crate::visualizer::Mode;
use dress::{Dress, color, radius};
use icons::Icon;
pub(super) use small::SIZE as SMALL;

pub const SMALLEST: Vec2 = Vec2::new(640.0, 420.0);
/// The system takes a while to give a window its new size.
const SETTLING: Duration = Duration::from_millis(700);

const TITLE_BAR: f32 = 36.0;
const CONTROLS: f32 = 92.0;
/// The same, when the slide of the position is above them.
const BUTTONS: f32 = 60.0;
const MARGIN: f32 = 12.0;
/// The most that the cover takes, and what its column takes of a narrower window.
const COVER: f32 = 272.0;
const COLUMN: f32 = 0.272;
/// Of the title, the artist and the spectrum, below the cover.
const SONG: f32 = 140.0;
/// From the edge of the window, to resize it.
const EDGE: f32 = 7.0;
/// Along them, what resizes it in both directions.
const CORNER: f32 = 24.0;
/// The same in the two corners of the bottom, where nothing else is.
const GRIP: f32 = 18.0;

/// Of what has no use for the keyboard: Tab does not stop there.
const MOUSE: Sense = Sense::CLICK.union(Sense::DRAG);

/// What is kept from one picture to the next.
#[derive(Default)]
pub(super) struct Modern {
    /// In the place of the playlist.
    pub equalizer: bool,
    /// Lines of the playlist on the screen.
    rows: usize,
    /// Part of a line that the wheel moved: egui spreads each notch over several pictures.
    wheel: f32,
    search: Search,
    /// Since when the window has to take its size.
    resized: Option<Instant>,
    /// Before the sound was cut.
    volume: Option<f32>,
    cover: cover::Cover,
    title: moving::Moving,
    /// Below the title, with the album in the large player.
    artist: moving::Moving,
}

/// The field that only leaves some lines in the playlist.
#[derive(Default)]
struct Search {
    text: String,
    /// It has the keyboard.
    active: bool,
    /// To give it the keyboard.
    wanted: bool,
    index: Index,
    /// Of what `found` was made: the version of the playlist, and the text.
    from: Option<(u64, String)>,
    found: Vec<usize>,
}

/// Cut with an ellipsis after a line. Returns the height that it takes.
fn write(ui: &egui::Ui, place: Rect, text: &str, font: FontId, ink: Color) -> f32 {
    let mut job = LayoutJob::simple(text.to_owned(), font, color(ink), place.width());
    job.wrap = TextWrapping {
        max_width: place.width(),
        max_rows: 1,
        ..Default::default()
    };
    let text = ui.painter().layout_job(job);
    let height = text.size().y;
    ui.painter().galley(place.min, text, color(ink));
    height
}

/// In the middle of the height.
fn write_line(ui: &egui::Ui, place: Rect, text: &str, font: FontId, ink: Color) {
    write(ui, middle(ui, place, &font), text, font, ink);
}

/// The place of a line in the middle of the height.
fn middle(ui: &egui::Ui, place: Rect, font: &FontId) -> Rect {
    let height = ui
        .painter()
        .layout_no_wrap("Hp".to_owned(), font.clone(), Color32::WHITE);
    place.with_min_y(place.center().y - height.size().y / 2.0)
}

/// What a button is made of.
struct Look {
    icon: Icon,
    size: f32,
    color: Color,
}

fn focus(ui: &egui::Ui, response: &Response, rounding: f32, ink: Color) {
    if response.has_focus() {
        let stroke = Stroke::new(2.0, color(ink));
        ui.painter()
            .rect_stroke(response.rect, radius(rounding), stroke, StrokeKind::Inside);
    }
}

fn button(ui: &egui::Ui, theme: &Dress, place: Rect, look: Look, label: &str) -> bool {
    let response = ui.interact(place, ui.scope_id().with(label), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let style = &theme.button;
    let rounding = style.frame.rounding.min(place.height() / 2.0);
    let mut ink = look.color;
    let state = if response.is_pointer_button_down_on() {
        Some(&style.pressed)
    } else {
        response.hovered().then_some(&style.hovered)
    };
    let background = state.map_or(&style.frame.background, |state| &state.background);
    theme.fill(ui.painter(), place, radius(rounding), background);
    let border = style.frame.border;
    theme.border(ui.painter(), place, radius(rounding), border);
    // What is on stays so.
    if let Some(state) = state
        && ink != style.on
    {
        ink = state.color;
    }
    focus(ui, &response, rounding, ink);
    let sign = Rect::from_center_size(place.center(), Vec2::splat(look.size));
    theme.icon(ui.painter(), sign, look.icon, color(ink));
    response.on_hover_text(label).clicked()
}

/// Returns where the mouse drags the handle, from 0 to 1, and whether it was let go. `at`: `None` when
/// there is nothing to move.
fn slide(
    ui: &egui::Ui,
    theme: &Dress,
    place: Rect,
    look: &Slide,
    at: Option<f32>,
    label: &str,
    upright: bool,
) -> (Option<f32>, Response) {
    let sense = if at.is_some() { MOUSE } else { Sense::hover() };
    let response = ui.interact(place, ui.scope_id().with(label), sense);
    response
        .widget_info(|| WidgetInfo::slider(at.is_some(), f64::from(at.unwrap_or_default()), label));
    let center = place.center();
    let across = if upright {
        place.width()
    } else {
        place.height()
    };
    let half = look.size.min(across) / 2.0;
    let (rail, done) = if upright {
        let rail = Rect::from_x_y_ranges(center.x - half..=center.x + half, place.y_range());
        let level = rail.bottom() - rail.height() * at.unwrap_or_default();
        (rail, rail.with_min_y(level))
    } else {
        let rail = Rect::from_x_y_ranges(place.x_range(), center.y - half..=center.y + half);
        let level = rail.left() + rail.width() * at.unwrap_or_default();
        (rail, rail.with_max_x(level))
    };
    let painter = ui.painter();
    let corner = radius(look.rounding);
    theme.fill(painter, rail, corner, &look.after);
    if at.is_some() {
        theme.fill_part(painter, done, rail, corner, &look.before);
    }
    theme.border(painter, rail, corner, look.border);
    if at.is_some() {
        let middle = if upright {
            Pos2::new(center.x, done.top())
        } else {
            Pos2::new(done.right(), center.y)
        };
        let handle = Rect::from_center_size(middle, Vec2::splat(look.handle.size));
        // Not cut by the edge of the window.
        let window = ui.ctx().content_rect();
        let left = handle
            .left()
            .clamp(window.left(), window.right() - handle.width());
        // On whole pixels, and always as large: it would shake.
        let pixels = ui.pixels_per_point();
        let handle = Rect::from_min_size(
            Pos2::new(left, handle.top()).round_to_pixels(pixels),
            handle.size().round_to_pixels(pixels),
        );
        let corner = radius(look.handle.rounding);
        theme.fill(painter, handle, corner, &look.handle.background);
    }
    let held = response.is_pointer_button_down_on() || response.dragged() || response.clicked();
    let moved = response.interact_pointer_pos().filter(|_| held).map(|pos| {
        let value = if upright {
            (rail.bottom() - pos.y) / rail.height()
        } else {
            (pos.x - rail.left()) / rail.width()
        };
        value.clamp(0.0, 1.0)
    });
    (moved, response)
}

/// Gives a window this size, which the user cannot change. Its limits say it, and not whether it can be
/// resized: with Xfwm, winit ignores what changes that once the window is open.
pub(super) fn fix(ctx: &egui::Context, window: ViewportId, size: Vec2) {
    for command in [
        ViewportCommand::MaxInnerSize(size),
        ViewportCommand::MinInnerSize(size),
        ViewportCommand::InnerSize(size),
    ] {
        ctx.send_viewport_cmd_to(window, command);
    }
}

/// Gives the window what the view needs.
pub(super) fn prepare(ctx: &egui::Context, config: &Config) {
    let size = super::surface::main_size(ctx, config);
    if !config.modern.on || config.modern.small {
        ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Maximized(false));
        fix(ctx, ViewportId::ROOT, size);
        return;
    }
    for command in [
        ViewportCommand::MaxInnerSize(Vec2::INFINITY),
        ViewportCommand::MinInnerSize(SMALLEST),
        ViewportCommand::InnerSize(size),
    ] {
        ctx.send_viewport_cmd_to(ViewportId::ROOT, command);
    }
}

/// Those of the theme, for menus and dialogs.
fn generic_colors(colors: &Palette) -> GenericColors {
    let solid = |name: &str| {
        let [r, g, b, _] = colors[name].0;
        crate::skin::canvas::rgb(r, g, b)
    };
    GenericColors {
        item_bg: solid("field"),
        item_fg: solid("text"),
        window_bg: solid("background"),
        button_fg: solid("text"),
        window_fg: solid("text"),
        divider: solid("rail"),
        selected_bg: solid("chosen"),
        selected_fg: solid("on_chosen"),
    }
}

impl App {
    pub(super) fn window_colors(&self) -> GenericColors {
        if self.config.modern.on {
            generic_colors(&self.themes.large.colors)
        } else {
            self.skin.window_colors()
        }
    }

    pub(super) fn menu_colors(&self) -> GenericColors {
        if self.config.modern.on {
            generic_colors(&self.themes.large.colors)
        } else {
            self.skin.menu_colors()
        }
    }

    /// Shows the modern view, or the classic windows.
    pub(super) fn set_modern(&mut self, ctx: &egui::Context, on: bool) {
        self.config.modern.chosen = true;
        if self.config.modern.on != on {
            self.change_view(ctx, |config| config.modern.on = on);
        }
    }

    /// From the large player to the small one, or back.
    pub(super) fn toggle_small(&mut self, ctx: &egui::Context) {
        if self.config.modern.on {
            self.change_view(ctx, |config| config.modern.small ^= true);
        }
    }

    /// The panel that receives the keys once the view is shown. Those of a playlist that nobody sees would
    /// remove its lines.
    pub(super) fn first_active(config: &Config) -> Panel {
        if config.modern.on && !config.modern.small {
            Panel::Playlist
        } else {
            Panel::Main
        }
    }

    /// Each view has its place on the screen.
    fn change_view(&mut self, ctx: &egui::Context, change: impl FnOnce(&mut Config)) {
        let here = self.windows[Panel::Main as usize]
            .as_ref()
            .and_then(|main| Some(main.place? / main.unit));
        change(&mut self.config);
        self.pressed = None;
        self.held = None;
        self.drag = None;
        self.seeking = None;
        self.playlist_menu = None;
        self.modern.search.active = false;
        self.modern.resized = Some(Instant::now());
        self.active = Self::first_active(&self.config);
        if let Some(main) = &mut self.windows[Panel::Main as usize] {
            main.shaped = None;
        }
        if self.config.modern.on
            && let Some(handles) = self.handles
        {
            shape::set(handles, None, ctx.pixels_per_point());
        }
        prepare(ctx, &self.config);
        let saved = *super::surface::position(&mut self.config, Panel::Main);
        if let Some(at) = saved.map(Pos2::from).or(here.map(|place| place.min)) {
            let size = super::surface::main_size(ctx, &self.config);
            let at = self.within_reach(ctx, at, size);
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::OuterPosition(at));
        }
        ctx.request_repaint();
    }

    /// What some commands of the classic windows do here. `None`: nothing.
    pub(super) fn modern_command(&mut self, command: Command) -> Option<Command> {
        let small = self.config.modern.small;
        match command {
            Command::ToggleMainShade => return Some(Command::ToggleSmall),
            // They are in the large player.
            Command::ToggleEqualizer | Command::TogglePlaylist if small => {
                self.modern.equalizer = matches!(command, Command::ToggleEqualizer);
                return Some(Command::ToggleSmall);
            }
            Command::ShowSearch if small => return Some(command),
            Command::ToggleEqualizer => self.modern.equalizer ^= true,
            Command::TogglePlaylist => self.modern.equalizer = false,
            Command::ShowSearch => {
                self.modern.equalizer = false;
                self.modern.search.wanted = true;
            }
            Command::ToggleMain
            | Command::ToggleEqualizerShade
            | Command::TogglePlaylistShade
            | Command::ToggleDoubleSize
            | Command::ToggleTogether
            | Command::ShowSkins
            | Command::SetKeepArrangement(_) => {}
            command => return Some(command),
        }
        None
    }

    pub(super) fn show_modern(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let theme = &*self.themes.large.clone();
        let (maximized, pixels) = ctx.input(|input| {
            let viewport = input.viewport();
            (viewport.maximized == Some(true), input.content_rect())
        });
        if let Some((_, since)) = &self.message {
            // The small player shows it in the place of the title: long enough to read its end.
            let turn = match self.config.modern.small {
                true => self.modern.title.turn(),
                false => Duration::ZERO,
            };
            match MESSAGE.max(turn).checked_sub(since.elapsed()) {
                Some(left) => ctx.request_repaint_after(left),
                None => self.message = None,
            }
        }

        if self.config.modern.small {
            if (SMALL - pixels.size()).abs().max_elem() > 0.5 {
                fix(&ctx, ViewportId::ROOT, SMALL);
            }
            let commands = self.show_small(ui);
            self.take_drops(&ctx, None);
            self.take_keys(&ctx, commands);
            return;
        }
        self.keep_size(&ctx, pixels.size(), maximized);

        let whole = ui.max_rect();
        let mut look = theme.window.clone();
        if maximized {
            look.rounding = 0.0;
        }
        theme.frame(ui.painter(), whole, &look);

        let mut commands = Vec::new();
        let (bar, rest) = whole.split_top_bottom_at_y(whole.top() + TITLE_BAR);
        let height = match theme.position.place {
            Place::Inside => CONTROLS,
            Place::Edge => theme.position.slide.size + BUTTONS,
        };
        let foot = theme.bottom.height;
        let (body, controls) = rest.split_top_bottom_at_y(rest.bottom() - height - foot);
        // Before the keys: the field of the search may want them.
        let mut paste = Paste::new(&ctx);
        if self.modern.search.active {
            paste.give(ui);
        }
        // Below all the others, which come after.
        let background = ui.interact(whole, ui.scope_id().with("background"), Sense::CLICK);
        if background.secondary_clicked() {
            commands.push(Command::OpenMenu(Page::Main));
        }
        self.show_title_bar(ui, theme, bar, &mut commands);

        let body = Rect::from_min_max(
            Pos2::new(body.left() + MARGIN, body.top()),
            Pos2::new(body.right() - MARGIN, body.bottom() - MARGIN),
        );
        let column = COVER.min(whole.width() * COLUMN);
        let cover = column.min(body.height() - SONG).max(0.0);
        let (song, panel) = body.split_left_right_at_x(body.left() + column);
        self.show_song(ui, theme, song, cover, &mut commands);
        let panel = panel.with_min_x(panel.left() + MARGIN);
        theme.frame(ui.painter(), panel, &theme.playlist.frame);
        if self.modern.equalizer {
            self.show_equalizer(ui, theme, panel, &mut commands);
        } else {
            self.show_list(ui, theme, panel, &mut commands);
        }
        let corner = radius(look.rounding);
        let round = CornerRadius {
            nw: 0,
            ne: 0,
            ..corner
        };
        theme.fill(ui.painter(), controls, round, &theme.controls.background);
        let border = theme.controls.border;
        if border.width > 0.0 {
            let line = controls.with_max_y(controls.top() + border.width);
            ui.painter().rect_filled(line, 0.0, color(border.color));
        }
        let (controls, edge) = controls.split_top_bottom_at_y(controls.bottom() - foot);
        theme.fill(ui.painter(), edge, round, &theme.bottom.background);
        self.show_controls(ui, theme, controls, &mut commands);
        // Over the window, whose corners pictures would hide.
        theme.border(ui.painter(), whole, radius(look.rounding), look.border);
        if !maximized {
            resize(ui, whole);
        }

        self.take_drops(&ctx, Some(panel));
        self.take_keys(&ctx, commands);
    }

    /// The keys, then what the mouse asked for.
    fn take_keys(&mut self, ctx: &egui::Context, commands: Vec<Command>) {
        if !self.modern.search.active {
            // These are for the button that Tab chose.
            if ctx.memory(|memory| memory.focused().is_some()) {
                ctx.input_mut(|input| {
                    input.consume_key(Modifiers::NONE, Key::Enter);
                    input.consume_key(Modifiers::NONE, Key::Space);
                });
            }
            self.handle_keys(ctx);
        }
        for command in commands {
            self.execute(ctx, command);
        }
    }

    /// Remembers the size that the user gives to the window, once it has its own.
    fn keep_size(&mut self, ctx: &egui::Context, size: Vec2, maximized: bool) {
        let wanted = Vec2::from(self.config.modern.size);
        if let Some(since) = self.modern.resized {
            let right = (wanted - size).abs().max_elem() < 1.0;
            if right || since.elapsed() > SETTLING {
                self.modern.resized = None;
            } else {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(wanted));
                ctx.request_repaint_after(Duration::from_millis(50));
                return;
            }
        }
        let minimized = ctx.input(|input| input.viewport().minimized == Some(true));
        if !maximized && !minimized && size.x >= SMALLEST.x - 1.0 && size.y >= SMALLEST.y - 1.0 {
            self.config.modern.size = size.round().into();
        }
    }

    fn show_title_bar(
        &mut self,
        ui: &egui::Ui,
        theme: &Dress,
        bar: Rect,
        commands: &mut Vec<Command>,
    ) {
        let look = &theme.title_bar;
        let round = match ui.input(|input| input.viewport().maximized) {
            Some(true) => 0.0,
            _ => theme.window.rounding,
        };
        let corner = CornerRadius {
            sw: 0,
            se: 0,
            ..radius(round)
        };
        theme.fill(ui.painter(), bar, corner, &look.background);
        // Below the buttons, which come after.
        let held = ui.interact(bar, ui.scope_id().with("title bar"), MOUSE);
        if held.double_clicked() {
            let maximized = ui.input(|input| input.viewport().maximized == Some(true));
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        } else if held.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if held.secondary_clicked() {
            commands.push(Command::OpenMenu(Page::Main));
        }
        let logo = Rect::from_min_size(
            Pos2::new(bar.left() + MARGIN, bar.center().y - 10.0),
            Vec2::splat(20.0),
        );
        let picture = self
            .about_picture
            .get_or_insert_with(|| splash::load(ui.ctx(), "about", super::ICON));
        let all = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        ui.painter().image(picture.id(), logo, all, Color32::WHITE);

        let mut right = bar.right() - 6.0;
        let mut next = |icon, label: String| {
            let center = Pos2::new(right - 15.0, bar.center().y);
            right -= 34.0;
            let place = Rect::from_center_size(center, Vec2::splat(30.0));
            let look = Look {
                icon,
                size: 20.0,
                color: look.buttons,
            };
            button(ui, theme, place, look, &label)
        };
        let text = |key: &str| self.i18n.text(key);
        if next(Icon::Close, text("menu-exit")) {
            commands.push(Command::Exit);
        }
        if next(Icon::Maximize, text("modern-maximize")) {
            let maximized = ui.input(|input| input.viewport().maximized == Some(true));
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        }
        if next(Icon::Minimize, text("display-hint-minimize")) {
            commands.push(Command::Minimize);
        }
        if next(Icon::Small, text("modern-small")) {
            commands.push(Command::ToggleSmall);
        }
        if next(Icon::Menu, text("display-letter-options")) {
            commands.push(Command::OpenMenu(Page::Main));
        }
        let room = Rect::from_min_max(
            Pos2::new(logo.right() + 10.0, bar.top()),
            Pos2::new(right, bar.bottom()),
        );
        let message = self.message.as_ref().map(|(text, _)| text.as_str());
        let font = theme.font(ui, 14.0);
        write_line(ui, room, message.unwrap_or(NAME), font, look.text);
    }

    /// What plays: its title, then its artist and its album.
    fn song(&self) -> (String, String) {
        let Some(entry) = self.playlist.current() else {
            return (NAME.to_owned(), env!("CARGO_PKG_VERSION").to_owned());
        };
        let known = &self.metadata;
        match &known.title {
            Some(title) => {
                let more = [&known.artist, &known.album].into_iter().flatten();
                let more: Vec<&str> = more.map(String::as_str).collect();
                (title.clone(), more.join(", "))
            }
            None => (self.playlist.title(entry), String::new()),
        }
    }

    fn show_song(
        &mut self,
        ui: &egui::Ui,
        theme: &Dress,
        place: Rect,
        cover: f32,
        commands: &mut Vec<Command>,
    ) {
        let square = Rect::from_min_size(place.min, Vec2::splat(cover));
        self.show_cover(ui, theme, square);

        let (title, artist) = self.song();
        let text = Rect::from_min_max(
            Pos2::new(place.left(), square.bottom() + 8.0),
            place.right_bottom(),
        );
        let font = theme.title_font(ui, 26.0);
        let height = self
            .modern
            .title
            .write(ui, text, &title, font, theme.song.title);
        let text = text.with_min_y(text.top() + height + 2.0);
        let font = theme.font(ui, 15.0);
        self.modern
            .artist
            .write(ui, text, &artist, font, theme.song.artist);

        let bars = place.with_min_y(place.bottom() - 56.0);
        let label = self.i18n.text("display-hint-visualizer");
        let response = ui.interact(bars, ui.scope_id().with("spectrum"), Sense::CLICK);
        if response.clicked() {
            commands.push(Command::SetVisualizer(self.config.visualizer.next()));
        }
        if response.secondary_clicked() {
            commands.push(Command::OpenMenu(Page::Visualizer));
        }
        response.on_hover_text(label);
        self.paint_sound(ui, theme, bars);
    }

    fn paint_sound(&self, ui: &egui::Ui, theme: &Dress, place: Rect) {
        let look = &theme.spectrum;
        let painter = ui.painter();
        theme.fill(painter, place, radius(look.rounding), &look.background);
        // That of the lines.
        let first = match look.bar(0) {
            Fill::Picture(_) => theme.colors["accent"],
            fill => fill.color(),
        };
        let stroke = Stroke::new(2.0, color(first));
        match self.visualizer.mode {
            Mode::Spectrum => {
                let step = place.width() / look.count.max(1) as f32;
                let bars = self.visualizer.levels(look.count);
                if look.style == Style::Line {
                    let points = bars.into_iter().enumerate().map(|(index, (level, _))| {
                        let x =
                            place.left() + index as f32 / (look.count - 1) as f32 * place.width();
                        Pos2::new(x, place.bottom() - 1.0 - level * (place.height() - 2.0))
                    });
                    painter.add(egui::Shape::line(points.collect(), stroke));
                    return;
                }
                for (index, (level, peak)) in bars.into_iter().enumerate() {
                    let left = place.left() + index as f32 * step;
                    let sides = left..=left + (step - look.gap).max(1.0);
                    let height = (level * place.height()).max(3.0);
                    let bar = Rect::from_x_y_ranges(
                        sides.clone(),
                        place.bottom() - height..=place.bottom(),
                    );
                    // A gradient is that of the highest one.
                    let whole = bar.with_min_y(place.top());
                    theme.fill_part(painter, bar, whole, radius(look.rounding), look.bar(index));
                    let top = place.bottom() - peak * place.height();
                    if self.config.visualizer_options.peaks && top < bar.top() - 2.0 {
                        let peak = Rect::from_x_y_ranges(sides, top..=top + 2.0);
                        painter.rect_filled(peak, 0.0, color(look.peaks));
                    }
                }
            }
            Mode::Oscilloscope | Mode::Meter => {
                let wave = self.visualizer.wave();
                let last = (wave.len() - 1).max(1) as f32;
                let points = wave.iter().enumerate().map(|(index, sample)| {
                    let x = place.left() + index as f32 / last * place.width();
                    Pos2::new(x, place.center().y - sample * place.height() / 2.0)
                });
                painter.add(egui::Shape::line(points.collect(), stroke));
            }
            Mode::Off => {}
        }
    }

    fn show_controls(
        &mut self,
        ui: &egui::Ui,
        theme: &Dress,
        place: Rect,
        commands: &mut Vec<Command>,
    ) {
        let center = place.center().x;
        let left = place.left() + MARGIN + 22.0;
        let middle = match theme.position.place {
            Place::Inside => {
                let line = Rect::from_min_size(
                    Pos2::new(place.left() + MARGIN, place.top() + 6.0),
                    Vec2::new(place.width() - 2.0 * MARGIN, 24.0),
                );
                self.show_position(ui, theme, line, commands);
                place.top() + 59.0
            }
            Place::Edge => {
                let rail = place.with_max_y(place.top() + theme.position.slide.size);
                self.show_slide(ui, theme, rail);
                let middle = place.bottom() - BUTTONS / 2.0;
                let room = Rect::from_x_y_ranges(
                    left + 82.0..=center - 150.0,
                    middle - 10.0..=middle + 10.0,
                );
                let time = self.time_line();
                write_line(ui, room, &time, theme.font(ui, 15.0), theme.button.color);
                let id = ui.scope_id().with("time");
                if ui.interact(room, id, Sense::CLICK).clicked() {
                    commands.push(Command::ToggleTime);
                }
                middle
            }
        };
        let style = &theme.button;
        let at =
            |x: f32, size: f32| Rect::from_center_size(Pos2::new(x, middle), Vec2::splat(size));
        let text = |key: &str| self.i18n.text(key);
        let sign = |icon, size, on: Option<bool>| Look {
            icon,
            size,
            color: match on {
                None => style.color,
                Some(true) => style.on,
                Some(false) => style.quiet,
            },
        };
        let config = &self.config;
        let (shuffle, repeat) = (config.shuffle, config.repeat);
        let name = text(if shuffle {
            "display-hint-shuffle-off"
        } else {
            "display-hint-shuffle-on"
        });
        let look = sign(Icon::Shuffle, 22.0, Some(shuffle));
        if button(ui, theme, at(left, 44.0), look, &name) {
            commands.push(Command::ToggleShuffle);
        }
        let name = text(if repeat {
            "display-hint-repeat-off"
        } else {
            "display-hint-repeat-on"
        });
        let look = sign(Icon::Repeat, 22.0, Some(repeat));
        if button(ui, theme, at(left + 48.0, 44.0), look, &name) {
            commands.push(Command::ToggleRepeat);
        }

        let equalizer = self.modern.equalizer;
        let buttons = [
            (-122.0, 44.0, 22.0, Icon::Stop, "menu-stop", Command::Stop),
            (
                -64.0,
                48.0,
                28.0,
                Icon::Previous,
                "menu-previous",
                Command::Previous,
            ),
            (64.0, 48.0, 28.0, Icon::Next, "menu-next", Command::Next),
        ];
        for (x, size, glyph, icon, key, command) in buttons {
            let look = sign(icon, glyph, None);
            if button(ui, theme, at(center + x, size), look, &text(key)) {
                commands.push(command);
            }
        }
        let (icon, key) = if equalizer {
            (Icon::List, "display-hint-playlist-show")
        } else {
            (Icon::Equalizer, "display-hint-equalizer-show")
        };
        let look = sign(icon, 22.0, None);
        if button(ui, theme, at(center + 122.0, 44.0), look, &text(key)) {
            commands.push(Command::ToggleEqualizer);
        }
        self.show_main_button(ui, theme, at(center, 50.0), 28.0, commands);

        let mut right = place.right() - MARGIN - 22.0;
        // Also in the menu.
        if !self.scenes.is_empty() && place.width() > 720.0 {
            let look = sign(Icon::Visuals, 22.0, None);
            if button(ui, theme, at(right, 44.0), look, &text("menu-visuals")) {
                commands.push(Command::ToggleVisuals);
            }
            right -= 48.0;
        }
        let volume = self.config.volume;
        let icon = if volume > 0.0 {
            Icon::Volume
        } else {
            Icon::Muted
        };
        let name = text(if volume > 0.0 {
            "modern-mute"
        } else {
            "modern-unmute"
        });
        let rail = Rect::from_min_max(
            Pos2::new((right - 92.0).max(center + 200.0), middle - 12.0),
            Pos2::new(right + 16.0, middle + 12.0),
        );
        let look = sign(icon, 22.0, None);
        let mute = at(rail.left() - 30.0, 44.0);
        if button(ui, theme, mute, look, &name) {
            self.toggle_mute();
        }
        let name = self.i18n.text("modern-volume");
        let (moved, _) = slide(ui, theme, rail, &theme.volume, Some(volume), &name, false);
        if let Some(volume) = moved {
            self.config.volume = volume;
            self.apply_sound();
            self.show_volume();
        }

        let over = ui.rect_contains_pointer(place);
        let wheel = ui.input(|input| input.smooth_scroll_delta().y);
        if over && wheel != 0.0 {
            commands.push(Command::ChangeVolume(wheel / 40.0 * 0.04));
        }
    }

    fn toggle_mute(&mut self) {
        if self.config.volume > 0.0 {
            self.modern.volume = Some(self.config.volume);
            self.config.volume = 0.0;
        } else {
            let usual = Config::default().volume;
            self.config.volume = self.modern.volume.take().unwrap_or(usual);
        }
        self.apply_sound();
        self.show_volume();
    }

    fn show_main_button(
        &self,
        ui: &egui::Ui,
        theme: &Dress,
        place: Rect,
        size: f32,
        commands: &mut Vec<Command>,
    ) {
        let style = &theme.main_button;
        let (icon, key, command) = if self.playback == Playback::Playing {
            (Icon::Pause, "menu-pause", Command::Pause)
        } else {
            (Icon::Play, "menu-play", Command::Play)
        };
        let label = self.i18n.text(key);
        // The same when it changes, to keep the keyboard.
        let response = ui.interact(place, ui.scope_id().with("main button"), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &label));
        let shrink = if response.is_pointer_button_down_on() {
            2.0
        } else if response.hovered() {
            -1.0
        } else {
            0.0
        };
        theme.frame(ui.painter(), place.shrink(shrink), &style.frame);
        focus(ui, &response, style.frame.rounding, style.color);
        let sign = Rect::from_center_size(place.center(), Vec2::splat(size));
        theme.icon(ui.painter(), sign, icon, color(style.color));
        if response.on_hover_text(label).clicked() {
            commands.push(if self.playlist.entries().is_empty() {
                Command::Ask(Request::OpenFiles)
            } else {
                command
            });
        }
    }

    /// Where the song is, in seconds: where the mouse holds it, or else what is heard.
    fn heard(&self) -> f32 {
        match self.seeking.zip(self.duration()) {
            Some((at, duration)) => at * duration as f32,
            None if self.playback != Playback::Stopped => self.engine.position().as_secs_f32(),
            None => 0.0,
        }
    }

    /// What has played, and the duration or what is left.
    fn times(&self) -> (String, Option<String>) {
        let now = self.heard() as u64;
        let end = self.duration().map(|duration| {
            if self.config.time_remaining {
                format!("-{}", duration_text(duration.saturating_sub(now)))
            } else {
                duration_text(duration)
            }
        });
        (duration_text(now), end)
    }

    /// What has played and the duration, on a line.
    fn time_line(&self) -> String {
        match self.times() {
            (now, Some(end)) => format!("{now} / {end}"),
            (now, None) => now,
        }
    }

    /// The times, and the slide between them.
    fn show_position(
        &mut self,
        ui: &egui::Ui,
        theme: &Dress,
        line: Rect,
        commands: &mut Vec<Command>,
    ) {
        const TIMES: f32 = 54.0;
        let (now, end) = self.times();
        let font = theme.font(ui, 14.0);
        let painter = ui.painter();
        let ink = color(theme.button.color);
        painter.text(
            line.left_center(),
            Align2::LEFT_CENTER,
            now,
            font.clone(),
            ink,
        );
        if let Some(end) = end {
            let ink = color(theme.button.quiet);
            painter.text(line.right_center(), Align2::RIGHT_CENTER, end, font, ink);
            let place = line.with_min_x(line.right() - TIMES);
            let id = ui.scope_id().with("time");
            if ui.interact(place, id, Sense::CLICK).clicked() {
                commands.push(Command::ToggleTime);
            }
        }
        self.show_slide(ui, theme, line.shrink2(Vec2::new(TIMES, 0.0)));
    }

    /// That of the position.
    fn show_slide(&mut self, ui: &egui::Ui, theme: &Dress, rail: Rect) {
        let duration = self.duration();
        let known = duration.filter(|_| self.playback != Playback::Stopped);
        let at = known.map(|duration| (self.heard() / duration as f32).min(1.0));
        let name = self.i18n.text("display-hint-position");
        let (moved, response) = slide(ui, theme, rail, &theme.position.slide, at, &name, false);
        if let Some(at) = moved {
            self.seeking = Some(at);
        }
        if let Some((at, duration)) = self.seeking.zip(duration)
            && (response.drag_stopped() || response.clicked())
        {
            self.seeking = None;
            self.seek(at * duration as f32);
        } else if !response.is_pointer_button_down_on() {
            // The song ended under the mouse.
            self.seeking = None;
        }
    }

    /// Files brought by the mouse, over the playlist or elsewhere.
    fn take_drops(&mut self, ctx: &egui::Context, panel: Option<Rect>) {
        let dropped: Vec<_> = ctx.input(|input| {
            let files = input.raw.dropped_files.iter();
            files.map(|file| file.path().to_owned()).collect()
        });
        let dropped = self.install_plugins(dropped);
        if dropped.is_empty() {
            return;
        }
        let at = self
            .drop_position(ctx, Panel::Main)
            .or_else(|| ctx.input(|input| input.pointer.latest_pos()));
        if self.take_look(ctx, &dropped) {
            return;
        }
        if let Some((panel, at)) = panel.zip(at)
            && panel.contains(at)
        {
            let line = self.line_at(panel, at);
            self.add_at(&dropped, line);
        } else {
            self.open(&dropped);
        }
    }
}

/// The edges of the window resize it: it has no frame of the system.
fn resize(ui: &egui::Ui, whole: Rect) {
    let Some(pos) = ui.input(|input| input.pointer.latest_pos()) else {
        return;
    };
    let Some((direction, cursor)) = window::direction(edge(whole, pos)) else {
        return;
    };
    // Above the others, which do not receive the click too.
    let around = Rect::from_center_size(pos, Vec2::splat(2.0));
    let held = ui.interact(around, ui.scope_id().with("edge"), MOUSE);
    let (pressed, down) = ui.input(|input| {
        (
            input.pointer.primary_pressed(),
            input.pointer.primary_down(),
        )
    });
    if !held.contains_pointer() {
        return;
    }
    if pressed || !down {
        ui.ctx().set_cursor_icon(cursor);
    }
    if pressed {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}

/// -1 for the left or the top, 1 for the right or the bottom, 0 elsewhere.
fn edge(whole: Rect, pos: Pos2) -> (i32, i32) {
    let side = |at: f32, low: f32, high: f32, room| {
        i32::from(at > high - room) - i32::from(at < low + room)
    };
    let x = |room| side(pos.x, whole.left(), whole.right(), room);
    let y = |room| side(pos.y, whole.top(), whole.bottom(), room);
    if !whole.contains(pos) {
        (0, 0)
    } else if (x(EDGE), y(EDGE)) != (0, 0) {
        // Along an edge, near its end.
        (x(CORNER), y(CORNER))
    } else if y(GRIP) == 1 && x(GRIP) != 0 {
        (x(GRIP), 1)
    } else {
        (0, 0)
    }
}

/// Of the field of the search.
fn field_id() -> Id {
    Id::unique("modern search")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_edges_and_the_corners_resize() {
        let whole = Rect::from_min_size(Pos2::ZERO, SMALLEST);
        let at = |x, y| edge(whole, Pos2::new(x, y));
        assert_eq!(at(300.0, 200.0), (0, 0));
        assert_eq!(at(3.0, 200.0), (-1, 0));
        assert_eq!(at(300.0, 417.0), (0, 1));
        // A corner is longer than the edges are thick.
        assert_eq!(at(20.0, 3.0), (-1, -1));
        assert_eq!(at(630.0, 410.0), (1, 1));
        assert_eq!(at(10.0, 410.0), (-1, 1));
        // The button that closes the window.
        assert_eq!(at(622.0, 14.0), (0, 0));
        assert_eq!(at(700.0, 200.0), (0, 0));
    }
}
