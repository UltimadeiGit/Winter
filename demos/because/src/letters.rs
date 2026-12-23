//! Lettering: bold capitals drawn with a pen, as flat shapes that can be put anywhere.

use glam::{Vec2, Vec3, vec2};
use winter::render::{Mesh, MeshId, Scene};

/// Strokes on a grid 4 wide and 6 high, as x and y in turn. Strokes are parted by bars.
const PEN: [(char, &str); 50] = [
    ('A', "00 26 40|12 32"),
    ('B', "00 06 26 35 34 23 03|23 42 41 30 00"),
    ('C', "45 36 16 05 01 10 30 41"),
    ('D', "00 06 26 44 42 20 00"),
    ('E', "46 06 00 40|03 33"),
    ('F', "46 06 00|03 33"),
    ('G', "45 36 16 05 01 10 30 41 43 23"),
    ('H', "00 06|40 46|03 43"),
    ('I', "00 06"),
    ('J', "36 31 20 10 01"),
    ('K', "00 06|46 03 40"),
    ('L', "06 00 40"),
    ('M', "00 06 23 46 40"),
    ('N', "00 06 40 46"),
    ('O', "16 05 01 10 30 41 45 36 16"),
    ('P', "00 06 36 45 44 33 03"),
    ('Q', "16 05 01 10 30 41 45 36 16|22 40"),
    ('R', "00 06 36 45 44 33 03|23 40"),
    ('S', "45 36 16 05 04 13 33 42 41 30 10 01"),
    ('T', "06 46|26 20"),
    ('U', "06 01 10 30 41 46"),
    ('V', "06 20 46"),
    ('W', "06 10 24 30 46"),
    ('X', "06 40|00 46"),
    ('Y', "06 23 46|23 20"),
    ('Z', "06 46 00 40"),
    ('0', "16 05 01 10 30 41 45 36 16"),
    ('1', "05 16 10"),
    ('2', "05 16 36 45 44 00 40"),
    ('3', "06 46 23 33 42 41 30 10 01"),
    ('4', "30 36 02 42"),
    ('5', "46 06 03 33 42 41 30 00"),
    ('6', "46 26 04 01 10 30 41 42 33 03"),
    ('7', "06 46 10"),
    ('8', "13 04 05 16 36 45 44 33 13 02 01 10 30 41 42 33"),
    ('9', "00 20 42 45 36 16 05 04 13 43"),
    ('.', "00 00"),
    (',', "10 0/"),
    ('!', "06 02|00 00"),
    ('?', "05 16 36 45 44 22|20 20"),
    ('\'', "06 04"),
    ('-', "03 33"),
    (':', "01 01|04 04"),
    ('/', "00 46"),
    ('>', "01 33 05"),
    ('(', "26 04 02 20"),
    (')', "06 24 22 00"),
    ('=', "02 32|04 34"),
    ('*', "03 43|15 31|11 35"),
    ('+', "03 43|21 25"),
];

/// Between letters, and for a space.
const GAP: f32 = 1.9;
const SPACE: f32 = 2.6;

#[derive(Clone, Debug)]
pub struct Letters {
    /// For each character from space to Z: its shape, one to go behind it as an
    /// outline, and how wide it is.
    all: Vec<Option<(MeshId, MeshId, f32)>>,
}

/// A letter in place: where its corner is, in units of a sixth of a capital.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    pub mesh: MeshId,
    pub outline: MeshId,
    pub at: Vec2,
}

fn draw(strokes: &str, width: f32) -> (Mesh, f32) {
    let mut mesh = Mesh::default();
    let mut wide: f32 = 0.0;
    let r = width * 0.5;
    let white = [255, 255, 255, 255];
    let flat = |p: Vec2| Vec3::new(p.x, p.y, 0.0);
    for stroke in strokes.split('|') {
        let point = |p: &str| {
            let digit = |c: u8| f32::from(c) - 48.0;
            let p = p.as_bytes();
            vec2(digit(p[0]), digit(p[1]))
        };
        let points: Vec<Vec2> = stroke.split(' ').map(point).collect();
        for p in &points {
            wide = wide.max(p.x);
            // A blunt nib: the ends are square and lean a little.
            let nib = [
                vec2(-r, -r),
                vec2(r, -r * 0.8),
                vec2(r, r),
                vec2(-r, r * 0.8),
            ];
            mesh.face(&nib.map(|n| flat(*p + n * 0.92)), white);
        }
        for pair in points.windows(2) {
            let along = (pair[1] - pair[0]).normalize_or_zero();
            let side = along.perp() * r;
            let (a, b) = (pair[0], pair[1]);
            // Heavier going down than across, as with a brush.
            let side = side * (0.86 + 0.2 * along.y.abs());
            mesh.face(&[a - side, b - side, b + side, a + side].map(flat), white);
        }
    }
    mesh.two_sided = true;
    (mesh, wide)
}

impl Letters {
    pub fn new(scene: &mut Scene) -> Self {
        let mut all = vec![None; 64];
        for (c, strokes) in PEN {
            let (mesh, wide) = draw(strokes, 1.25);
            let (outline, _) = draw(strokes, 2.7);
            let shapes = (scene.add_mesh(mesh), scene.add_mesh(outline), wide);
            all[c as usize - 32] = Some(shapes);
        }
        Self { all }
    }

    fn shape(&self, c: char) -> Option<(MeshId, MeshId, f32)> {
        let c = c.to_ascii_uppercase() as usize;
        *self.all.get(c.checked_sub(32)?)?
    }

    /// How far a line reaches, in sixths of a capital.
    pub fn width(&self, text: &str) -> f32 {
        let step = |c| self.shape(c).map_or(SPACE, |s| s.2 + GAP);
        text.chars().map(step).sum::<f32>() - GAP
    }

    pub fn place(&self, text: &str) -> Vec<Placed> {
        let mut x = 0.0;
        let mut placed = Vec::new();
        for c in text.chars() {
            let Some((mesh, outline, wide)) = self.shape(c) else {
                x += SPACE;
                continue;
            };
            let at = vec2(x, 0.0);
            placed.push(Placed { mesh, outline, at });
            x += wide + GAP;
        }
        placed
    }

    /// Breaks a text into lines no longer than this.
    pub fn wrap(&self, text: &str, most: f32) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for word in text.split(' ') {
            match lines.last_mut() {
                Some(line) if self.width(&format!("{line} {word}")) <= most => {
                    line.push(' ');
                    line.push_str(word);
                }
                _ => lines.push(word.into()),
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cases::CASES;

    #[test]
    fn there_is_a_letter_for_everything_said() {
        let letters = Letters::new(&mut Scene::default());
        for case in &CASES {
            let lines = case.lines.iter().flat_map(|l| [l.says, l.why, l.sound]);
            for text in lines.chain(case.intro).chain([case.name]) {
                for c in text.chars().filter(|c| *c != ' ') {
                    assert!(letters.shape(c).is_some(), "no letter for {c} in {text}");
                }
            }
        }
    }
}
