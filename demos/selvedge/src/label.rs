//! Words, knitted in.

use glam::Vec3;
use winter::render::{Camera, Instance};

use crate::{
    land::{self, CREAM, NAVY, RED},
    look::{LABEL, Look},
};

/// Five stitches wide and seven high: a number for each row, the top one first.
const LETTERS: [(char, [u8; 7]); 44] = [
    ('A', [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11]),
    ('B', [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e]),
    ('C', [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e]),
    ('D', [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e]),
    ('E', [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f]),
    ('F', [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10]),
    ('G', [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0f]),
    ('H', [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11]),
    ('I', [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e]),
    ('J', [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0c]),
    ('K', [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11]),
    ('L', [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f]),
    ('M', [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11]),
    ('N', [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11]),
    ('O', [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e]),
    ('P', [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10]),
    ('Q', [0x0e, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0d]),
    ('R', [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11]),
    ('S', [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e]),
    ('T', [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04]),
    ('U', [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e]),
    ('V', [0x11, 0x11, 0x11, 0x11, 0x11, 0x0a, 0x04]),
    ('W', [0x11, 0x11, 0x11, 0x15, 0x15, 0x1b, 0x11]),
    ('X', [0x11, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x11]),
    ('Y', [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04]),
    ('Z', [0x1f, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1f]),
    ('0', [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e]),
    ('1', [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e]),
    ('2', [0x0e, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1f]),
    ('3', [0x1e, 0x01, 0x01, 0x0e, 0x01, 0x01, 0x1e]),
    ('4', [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02]),
    ('5', [0x1f, 0x10, 0x1e, 0x01, 0x01, 0x11, 0x0e]),
    ('6', [0x06, 0x08, 0x10, 0x1e, 0x11, 0x11, 0x0e]),
    ('7', [0x1f, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08]),
    ('8', [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e]),
    ('9', [0x0e, 0x11, 0x11, 0x0f, 0x01, 0x02, 0x0c]),
    ('.', [0, 0, 0, 0, 0, 0x0c, 0x0c]),
    (',', [0, 0, 0, 0, 0x0c, 0x04, 0x08]),
    ('\'', [0x04, 0x04, 0x08, 0, 0, 0, 0]),
    ('!', [0x04, 0x04, 0x04, 0x04, 0x04, 0, 0x04]),
    ('?', [0x0e, 0x11, 0x01, 0x02, 0x04, 0, 0x04]),
    ('-', [0, 0, 0, 0x1f, 0, 0, 0]),
    ('/', [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10]),
    (':', [0, 0x0c, 0x0c, 0, 0x0c, 0x0c, 0]),
];

fn letter(c: char) -> [u8; 7] {
    let found = LETTERS.iter().find(|l| l.0 == c);
    found.map_or([0; 7], |l| l.1)
}

/// Where on the screen a label is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    Bottom,
    TopLeft,
}

/// Stitches across the whole width of the screen.
const ACROSS: f32 = 300.0;

/// Knits a label in front of the camera. `made` says how much of it is there, in rows.
pub fn draw(
    look: &Look,
    lines: &[&str],
    corner: Corner,
    camera: &Camera,
    made: f32,
    into: &mut Vec<Instance>,
) {
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
    let (wide, high) = (longest * 6 + 7, lines.len() as i32 * 10 + 5);
    let ahead = (camera.target - camera.eye).normalize();
    let side = ahead.cross(Vec3::Y).normalize();
    let up = side.cross(ahead);
    // Close by, so that nothing can come before it.
    let near = 0.5;
    let half = near * (camera.fov * 0.5).tan();
    let (half_wide, size) = (half * 16.0 / 9.0, half * 16.0 / 9.0 * 2.0 / ACROSS);
    let from = camera.eye + ahead * near;
    let corner = match corner {
        Corner::Bottom => side * (-wide as f32 * 0.5 * size) + up * (6.0 * size - half),
        Corner::TopLeft => {
            side * (6.0 * size - half_wide) + up * (half - (high as f32 + 6.0) * size)
        }
    };
    let (ground, border) = (land::dye(NAVY) * 1.1, land::dye(RED) * 1.2);
    let cream = land::dye(CREAM) * 1.25;
    let glyphs: Vec<Vec<[u8; 7]>> = lines
        .iter()
        .map(|l| l.chars().map(letter).collect())
        .collect();
    for y in 0..high {
        // Knitted from the bottom up, and a row takes a moment.
        let there = made - y as f32;
        if there <= 0.0 {
            break;
        }
        let shown = (there * wide as f32) as i32;
        for x in 0..wide.min(shown) {
            let (line, down) = ((high - 4 - y).div_euclid(10), (high - 4 - y).rem_euclid(10));
            let (place, column) = ((x - 4).div_euclid(6), (x - 4).rem_euclid(6));
            let inked = || {
                let glyph = glyphs.get(usize::try_from(line).ok()?)?;
                let rows = glyph.get(usize::try_from(place).ok()?)?;
                let row = rows.get(usize::try_from(down).ok()?)?;
                (column < 5).then(|| row >> (4 - column) & 1 == 1)
            };
            let rim = x == 0 || y == 0 || x == wide - 1 || y == high - 1;
            let color = if rim {
                border
            } else if inked() == Some(true) {
                cream
            } else {
                ground
            };
            let at = from + corner + (side * (x as f32 + 0.5) + up * (y as f32 + 0.5)) * size;
            let mut stitch = look.small(at, side * size, up * size, -ahead * size, color, 9);
            stitch.surface = LABEL;
            stitch.shadow = false;
            into.push(stitch);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_letter_that_is_used_can_be_knitted() {
        let source = include_str!("game.rs");
        for text in source.split('"').skip(1).step_by(2) {
            if text.len() > 12 && text == text.to_uppercase() && !text.contains('\n') {
                for c in text
                    .replace("{}", "")
                    .chars()
                    .filter(|c| !" \\".contains(*c))
                {
                    assert!(super::letter(c) != [0; 7], "{c} in {text}");
                }
            }
        }
    }
}
