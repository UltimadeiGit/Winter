//! The page itself: panels, boxes and lettering, laid out in pixels on a sheet of 1600
//! by 900 that hangs in front of the camera.

use glam::{Mat3, Mat4, Vec3, vec3};
use winter::render::{Camera, Window};

use crate::draw::{Draw, INK, PAPER, RED, WINDOW};

pub const WIDE: f32 = 1600.0;
pub const HIGH: f32 = 900.0;
/// How far away the sheet hangs. Nothing in the scene is ever as near.
const FAR: f32 = 0.16;

/// From the camera's space to the world's.
pub fn stand(camera: &Camera) -> Mat4 {
    let ahead = (camera.target - camera.eye).normalize();
    let right = ahead.cross(camera.up).normalize();
    let turn = Mat3::from_cols(right, right.cross(ahead), -ahead);
    Mat4::from_translation(camera.eye) * Mat4::from_mat3(turn)
}

pub struct Sheet<'d, 'a> {
    draw: &'d mut Draw<'a>,
    camera: Mat4,
    /// Metres across at a distance of 1, for each pixel.
    pixel: f32,
    /// Later things lie on top of earlier ones.
    layer: f32,
    turn: f32,
}

impl<'d, 'a> Sheet<'d, 'a> {
    pub fn new(draw: &'d mut Draw<'a>, camera: &Camera) -> Self {
        Self {
            draw,
            camera: stand(camera),
            pixel: 2.0 * (camera.fov * 0.5).tan() / HIGH,
            layer: 0.0,
            turn: 0.0,
        }
    }

    /// Everything after this is turned about the middle of the sheet.
    pub fn turn(&mut self, angle: f32) {
        self.turn = angle;
    }

    /// Lies on top of all before it.
    fn at(&mut self, x: f32, y: f32) -> Mat4 {
        self.layer += 1.0;
        let near = FAR * (1.0 - self.layer * 0.0016);
        self.camera
            * Mat4::from_translation(vec3(0.0, 0.0, -near))
            * Mat4::from_scale(Vec3::splat(self.pixel * near))
            * Mat4::from_rotation_z(self.turn)
            * Mat4::from_translation(vec3(x - WIDE * 0.5, HIGH * 0.5 - y, 0.0))
    }

    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: Vec3) {
        let to = self.at(x + w * 0.5, y + h * 0.5) * Mat4::from_scale(vec3(w, h, 1.0));
        self.draw.card(to, color);
    }

    pub fn text(&mut self, text: &str, x: f32, y: f32, high: f32, color: Vec3) {
        let unit = high / 6.0;
        let to = self.at(x, y + high) * Mat4::from_scale(Vec3::splat(unit));
        for letter in self.draw.shapes.letters.place(text) {
            let to = to * Mat4::from_translation(letter.at.extend(0.0));
            self.draw.flat(letter.mesh, to, color);
        }
    }

    pub fn width(&self, text: &str, high: f32) -> f32 {
        self.draw.shapes.letters.width(text) * high / 6.0
    }

    /// Big lettering with a black edge, around a point.
    pub fn shout(&mut self, text: &str, x: f32, y: f32, high: f32, color: Vec3, back: Vec3) {
        let to = self.at(x, y);
        self.layer += 1.0;
        let flat = to * Mat4::from_scale(vec3(1.0, 1.0, 0.0001));
        self.draw.sign(text, flat, high, color, None);
        self.layer -= 2.0;
        // The edge lies just behind.
        let to = self.at(x, y);
        self.layer += 1.0;
        let unit = high / 6.0;
        let wide = self.draw.shapes.letters.width(text);
        for letter in self.draw.shapes.letters.place(text) {
            let at = letter.at.extend(0.0) + vec3(-wide * 0.5, -3.0, 0.0);
            let to = to * Mat4::from_scale(Vec3::splat(unit)) * Mat4::from_translation(at);
            self.draw.flat(
                letter.outline,
                to * Mat4::from_translation(Vec3::NEG_Z * 0.01),
                back,
            );
        }
    }

    /// A box of lettering. Each line has a colour of its own. Returns how high it is.
    pub fn caption(&mut self, lines: &[(String, Vec3)], x: f32, y: f32, high: f32) -> f32 {
        let widths = lines.iter().map(|l| self.width(&l.0, high));
        let wide = widths.fold(0.0, f32::max) + high * 1.5;
        let step = high * 1.62;
        let tall = step * lines.len() as f32 + high * 0.95;
        self.fill(x + 5.0, y + 5.0, wide, tall, INK);
        self.fill(x - 3.0, y - 3.0, wide + 6.0, tall + 6.0, INK);
        self.fill(x, y, wide, tall, PAPER);
        for (i, (line, color)) in lines.iter().enumerate() {
            self.text(
                line,
                x + high * 0.75,
                y + high * 0.78 + step * i as f32,
                high,
                *color,
            );
        }
        tall
    }

    /// Breaks a text up to fit.
    pub fn wrap(&self, text: &str, high: f32, most: f32) -> Vec<String> {
        self.draw.shapes.letters.wrap(text, most * 6.0 / high)
    }

    /// A line through some lettering.
    pub fn strike(&mut self, x: f32, y: f32, w: f32) {
        self.fill(x, y, w, 5.0, RED);
    }

    /// White around the picture, and a heavy line. `inset` is for each side in turn: left,
    /// top, right, bottom.
    pub fn frame(&mut self, inset: [f32; 4]) {
        let [l, t, r, b] = inset;
        let much = 900.0;
        for (grow, color) in [(6.0, INK), (0.0, PAPER)] {
            let [l, t, r, b] = [l, t, r, b].map(|i| i + grow);
            self.fill(-much, -much, WIDE + 2.0 * much, much + t, color);
            self.fill(-much, HIGH - b, WIDE + 2.0 * much, much + b, color);
            self.fill(-much, -much, much + l, HIGH + 2.0 * much, color);
            self.fill(WIDE - r, -much, much + r, HIGH + 2.0 * much, color);
        }
    }

    /// A panel that looks elsewhere. Gives the window that it needs.
    pub fn panel(&mut self, number: usize, rect: [f32; 4], eye: Vec3, target: Vec3) -> Window {
        let [x, y, w, h] = rect;
        self.fill(x - 14.0, y - 14.0, w + 28.0, h + 28.0, PAPER);
        self.fill(x - 5.0, y - 5.0, w + 10.0, h + 10.0, INK);
        let to = self.at(x + w * 0.5, y + h * 0.5) * Mat4::from_scale(vec3(w, h, 1.0));
        let card = self.draw.card(to, PAPER);
        card.window = Some(number as u8);
        card.surface = WINDOW;
        // The other camera's picture is made smaller and moved to where the panel is.
        let small = h * 0.5 * self.pixel / 0.36;
        let (px, py) = (
            (x + w * 0.5 - WIDE * 0.5) * self.pixel,
            (HIGH * 0.5 - y - h * 0.5) * self.pixel,
        );
        let squeeze = Mat4::from_cols(
            vec3(small, 0.0, 0.0).extend(0.0),
            vec3(0.0, small, 0.0).extend(0.0),
            vec3(-px, -py, 1.0).extend(0.0),
            Vec3::ZERO.extend(1.0),
        );
        let other = stand(&Camera::new(eye, target)).inverse();
        Window {
            through: self.camera * squeeze * other,
            clip: Vec3::ZERO.extend(1.0),
            beyond: true,
            strength: 1.0,
            ripple: 0.0,
        }
    }
}
