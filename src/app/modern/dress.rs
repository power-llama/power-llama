//! A theme that is ready to be drawn: its pictures are in the memory of the graphics card.

use std::collections::BTreeMap;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, ColorImage, CornerRadius, FontId, Mesh, Painter, Pos2, Rect, Stroke, StrokeKind,
    TextureFilter, TextureHandle, TextureOptions, TextureWrapMode, Vec2,
};
use eframe::emath::GuiRounding;
use eframe::epaint::RectShape;
use image::RgbaImage;

use super::icons::{self, Icon};
use crate::app::fonts;
use crate::theme::{self, Border, Color, Fill, Fit, Package, Palette, Theme};

/// The same picture is not sent again for each change of a theme.
#[derive(Clone)]
struct Texture {
    from: Arc<RgbaImage>,
    repeated: bool,
    handle: TextureHandle,
}

type Textures = Rc<BTreeMap<String, Texture>>;

pub struct Dress {
    theme: Theme,
    pub colors: Palette,
    textures: Textures,
}

impl Deref for Dress {
    type Target = Theme;

    fn deref(&self) -> &Theme {
        &self.theme
    }
}

pub fn color(color: Color) -> Color32 {
    let [r, g, b, a] = color.0;
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub fn radius(points: f32) -> CornerRadius {
    CornerRadius::same(points.clamp(0.0, 255.0) as u8)
}

fn load(ctx: &egui::Context, name: &str, picture: &RgbaImage, repeated: bool) -> TextureHandle {
    let size = [picture.width() as usize, picture.height() as usize];
    let picture = ColorImage::from_rgba_unmultiplied(size, picture);
    let options = TextureOptions {
        wrap_mode: if repeated {
            TextureWrapMode::Repeat
        } else {
            TextureWrapMode::ClampToEdge
        },
        // Often drawn far smaller than they are.
        ..TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear))
    };
    ctx.load_texture(format!("theme {name}"), picture, options)
}

/// Those of the large player, and of the small one. `before`: the theme that they replace.
pub fn dresses(
    ctx: &egui::Context,
    package: &Package,
    before: Option<&Dress>,
) -> (Rc<Dress>, Rc<Dress>) {
    let textures = package.pictures.iter().map(|(name, picture)| {
        let repeated = package.tiles.contains(name);
        let known = before.and_then(|before| before.textures.get(name));
        let known =
            known.filter(|known| Arc::ptr_eq(&known.from, picture) && known.repeated == repeated);
        let texture = known.cloned().unwrap_or_else(|| Texture {
            from: picture.clone(),
            repeated,
            handle: load(ctx, name, picture, repeated),
        });
        (name.clone(), texture)
    });
    let textures = Textures::new(textures.collect());
    let dress = |theme: &Theme| {
        Rc::new(Dress {
            theme: theme.clone(),
            colors: package.colors.clone(),
            textures: textures.clone(),
        })
    };
    (dress(&package.large), dress(&package.small))
}

/// What a place shows of a picture that fills `whole`, as egui wants it.
fn shown(place: Rect, whole: Rect, picture: Vec2, fit: Fit) -> Rect {
    let (origin, size) = match fit {
        Fit::Stretch => (whole.min, whole.size()),
        Fit::Cover => {
            let scale = (whole.size() / picture).max_elem();
            let size = picture * scale;
            (whole.center() - size / 2.0, size)
        }
        Fit::Tile(height) => {
            let scale = match height {
                Some(height) => height / picture.y,
                // Along the longest side.
                None if whole.width() >= whole.height() => whole.height() / picture.y,
                None => whole.width() / picture.x,
            };
            (whole.min, picture * scale)
        }
    };
    let size = size.max(Vec2::splat(0.01));
    let at = |pos: Pos2| ((pos - origin) / size).to_pos2();
    Rect::from_min_max(at(place.min), at(place.max))
}

/// The same, with the place on whole pixels. egui puts it there anyway, and would stretch the picture to
/// fit: that of a slide would shake while it moves.
fn steady(place: Rect, whole: Rect, picture: Vec2, fit: Fit, pixels: f32) -> (Rect, Rect) {
    let place = place.round_to_pixels(pixels);
    let whole = whole.round_to_pixels(pixels);
    (place, shown(place, whole, picture, fit))
}

/// The points around a place with round corners, clockwise.
fn outline(place: Rect, corner: CornerRadius, grow: f32) -> Vec<Pos2> {
    const STEPS: usize = 8;
    let most = place.size().min_elem() / 2.0;
    let place = place.expand(grow);
    let corners = [
        (place.right_top(), corner.ne, Vec2::new(-1.0, 1.0), 0.75),
        (place.right_bottom(), corner.se, Vec2::new(-1.0, -1.0), 0.0),
        (place.left_bottom(), corner.sw, Vec2::new(1.0, -1.0), 0.25),
        (place.left_top(), corner.nw, Vec2::new(1.0, 1.0), 0.5),
    ];
    let corners = corners
        .into_iter()
        .flat_map(|(at, rounding, inside, turn)| {
            let rounding = (f32::from(rounding).min(most) + grow).max(0.0);
            let center = at + inside * rounding;
            (0..=STEPS).map(move |step| {
                let angle = (turn + step as f32 / STEPS as f32 / 4.0) * std::f32::consts::TAU;
                center + Vec2::angled(angle) * rounding
            })
        });
    corners.collect()
}

/// Exact on triangles, as a gradient is straight.
fn gradient(
    place: Rect,
    whole: Rect,
    corner: CornerRadius,
    (from, to, angle): (Color, Color, f32),
    pixel: f32,
) -> Mesh {
    let way = Vec2::angled((angle - 90.0).to_radians());
    let length = (whole.width() * way.x).abs() + (whole.height() * way.y).abs();
    let ink = |pos: Pos2| {
        let along = (pos - whole.center()).dot(way) / length.max(0.01) + 0.5;
        color(from.mix(to, along.clamp(0.0, 1.0)))
    };
    let inside = outline(place, corner, -pixel / 2.0);
    let outside = outline(place, corner, pixel / 2.0);
    let count = inside.len() as u32;
    let mut mesh = Mesh::default();
    for (inside, outside) in inside.into_iter().zip(outside) {
        mesh.colored_vertex(inside, ink(inside));
        // Smooth edges.
        mesh.colored_vertex(outside, Color32::TRANSPARENT);
    }
    for index in 1..count - 1 {
        mesh.add_triangle(0, 2 * index, 2 * (index + 1));
    }
    for index in 0..count {
        let next = (index + 1) % count;
        mesh.add_triangle(2 * index, 2 * index + 1, 2 * next);
        mesh.add_triangle(2 * index + 1, 2 * next + 1, 2 * next);
    }
    mesh
}

impl Dress {
    pub fn fill(
        &self,
        painter: &Painter,
        place: Rect,
        corner: impl Into<CornerRadius>,
        fill: &Fill,
    ) {
        self.fill_part(painter, place, place, corner, fill);
    }

    /// Part of `whole`: a gradient or a picture goes from one end of it to the other.
    pub fn fill_part(
        &self,
        painter: &Painter,
        place: Rect,
        whole: Rect,
        corner: impl Into<CornerRadius>,
        fill: &Fill,
    ) {
        if !place.is_positive() {
            return;
        }
        let corner = corner.into();
        match fill {
            Fill::Plain(theme::NONE) => {}
            Fill::Plain(plain) => _ = painter.rect_filled(place, corner, color(*plain)),
            Fill::Gradient { from, to, angle } => {
                let pixel = 1.0 / painter.ctx().pixels_per_point();
                let colors = (*from, *to, *angle);
                painter.add(gradient(place, whole, corner, colors, pixel));
            }
            Fill::Picture(picture) => {
                if let Some(texture) = self.textures.get(&picture.image) {
                    let size = texture.handle.resolution_vec2();
                    let pixels = painter.ctx().pixels_per_point();
                    let (place, uv) = steady(place, whole, size, picture.fit, pixels);
                    // Nothing is left of less than half a pixel.
                    if place.is_positive() {
                        let shape = RectShape::filled(place, corner, Color32::WHITE);
                        painter.add(shape.with_texture(texture.handle.id(), uv));
                    }
                }
                if picture.shade != theme::NONE {
                    painter.rect_filled(place, corner, color(picture.shade));
                }
            }
        }
    }

    pub fn border(
        &self,
        painter: &Painter,
        place: Rect,
        corner: impl Into<CornerRadius>,
        border: Border,
    ) {
        if border.width > 0.0 {
            let stroke = Stroke::new(border.width, color(border.color));
            painter.rect_stroke(place, corner, stroke, StrokeKind::Inside);
        }
    }

    pub fn frame(&self, painter: &Painter, place: Rect, look: &theme::Box) {
        let corner = radius(look.rounding);
        self.fill(painter, place, corner, &look.background);
        self.border(painter, place, corner, look.border);
    }

    /// A picture of the theme, such as the one for what has no cover.
    pub fn picture(&self, name: &str) -> Option<&TextureHandle> {
        self.textures.get(name).map(|texture| &texture.handle)
    }

    /// Its own, or that of the program.
    pub fn icon(&self, painter: &Painter, place: Rect, icon: Icon, ink: Color32) {
        let own = self.icons.get(icon.name());
        match own.and_then(|name| self.picture(name)) {
            Some(picture) => {
                let size = picture.resolution_vec2();
                let size = size * (place.size() / size).min_elem();
                let all = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                let place = Rect::from_center_size(place.center(), size);
                painter.image(picture.id(), place, all, ink);
            }
            None => icons::paint(painter, place, icon, ink),
        }
    }

    pub fn font(&self, ui: &egui::Ui, size: f32) -> FontId {
        FontId::new(size, fonts::family(ui.ctx(), fonts::TEXT))
    }

    pub fn title_font(&self, ui: &egui::Ui, size: f32) -> FontId {
        FontId::new(size, fonts::family(ui.ctx(), fonts::TITLE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
        Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, height))
    }

    #[test]
    fn pictures_fill_their_place() {
        let whole = rect(10.0, 10.0, 200.0, 20.0);
        let half = rect(10.0, 10.0, 100.0, 20.0);
        let size = Vec2::new(80.0, 40.0);
        // Half of a slide shows half of the picture.
        assert_eq!(
            shown(half, whole, size, Fit::Stretch),
            rect(0.0, 0.0, 0.5, 1.0)
        );
        // Cut above and below: it is 200 x 100 there.
        let cover = shown(whole, whole, size, Fit::Cover);
        assert!((cover.min.y - 0.4).abs() < 1e-5 && (cover.max.y - 0.6).abs() < 1e-5);
        // 40 x 20 each time.
        assert_eq!(
            shown(whole, whole, size, Fit::Tile(None)),
            rect(0.0, 0.0, 5.0, 1.0)
        );
        let upright = rect(0.0, 0.0, 20.0, 100.0);
        assert_eq!(
            shown(upright, upright, size, Fit::Tile(None)),
            rect(0.0, 0.0, 1.0, 10.0)
        );
        let window = rect(0.0, 0.0, 400.0, 100.0);
        assert_eq!(
            shown(window, window, size, Fit::Tile(Some(20.0))),
            rect(0.0, 0.0, 10.0, 5.0)
        );
    }

    #[test]
    fn pictures_do_not_shake_while_a_slide_moves() {
        let size = Vec2::new(80.0, 40.0);
        for pixels in [1.0, 1.25, 2.0] {
            let whole = rect(10.3, 10.0, 200.0, 20.0);
            let tile = whole.round_to_pixels(pixels).height() * 2.0;
            for step in 1..400 {
                let part = whole.with_max_x(whole.left() + step as f32 * 0.37 + 1.0);
                let (place, uv) = steady(part, whole, size, Fit::Tile(None), pixels);
                // What egui draws is what the picture was measured for.
                assert_eq!(place, place.round_to_pixels(pixels));
                assert!((place.width() / uv.width() - tile).abs() < 0.01, "{part:?}");
            }
        }
    }

    #[test]
    fn a_gradient_goes_from_one_end_to_the_other() {
        let (red, blue) = (Color([255, 0, 0, 255]), Color([0, 0, 255, 255]));
        let whole = rect(0.0, 0.0, 100.0, 10.0);
        let corner = CornerRadius::ZERO;
        let mesh = gradient(whole, whole, corner, (red, blue, 90.0), 0.0);
        for vertex in mesh.vertices.iter().step_by(2) {
            let wanted = if vertex.pos.x < 50.0 { red } else { blue };
            assert_eq!(vertex.color, color(wanted));
        }
        // The left half stops in the middle.
        let half = rect(0.0, 0.0, 50.0, 10.0);
        let mesh = gradient(half, whole, corner, (red, blue, 90.0), 0.0);
        let end = mesh
            .vertices
            .iter()
            .step_by(2)
            .find(|vertex| vertex.pos.x > 49.0);
        assert_eq!(end.unwrap().color, color(red.mix(blue, 0.5)));
    }

    #[test]
    fn corners_stay_in_their_place() {
        let place = rect(0.0, 0.0, 30.0, 10.0);
        for rounding in [0, 3, 200] {
            let corner = CornerRadius::same(rounding);
            for point in outline(place, corner, 0.0) {
                assert!(place.expand(0.001).contains(point), "{point:?}");
            }
        }
    }
}
