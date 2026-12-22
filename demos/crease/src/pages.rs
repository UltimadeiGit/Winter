//! The four pages. Each was found by trying many at random with the solver, and
//! keeping one that takes the right number of folds and looks tidy.

use Picture::{Bridge, Key, Moth};

pub const SIZE: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    Bridge,
    Key,
    Moth,
}

/// Half of a picture, on one square. Its rim is the side where the rest belongs:
/// 0 to 3 are up, right, down and left on the page.
#[derive(Clone, Copy, Debug)]
pub struct Half {
    pub picture: Picture,
    pub front: bool,
    pub at: [usize; 2],
    pub rim: usize,
}

/// `.` is land, `~` water, `o` a hole and `S` the seal. The first row is the
/// furthest away. The back is written as if seen through the front.
pub struct Page {
    pub front: [&'static str; SIZE],
    pub back: [&'static str; SIZE],
    /// Each is a, b and c of the line a x + b y = c.
    pub creases: &'static [[f64; 3]],
    pub start: [usize; 2],
    pub halves: &'static [Half],
}

impl Page {
    pub fn ground(&self, front: bool, x: usize, y: usize) -> u8 {
        let map = if front { &self.front } else { &self.back };
        map[SIZE - 1 - y].as_bytes()[x]
    }
}

const fn half(picture: Picture, front: bool, at: [usize; 2], rim: usize) -> Half {
    Half {
        picture,
        front,
        at,
        rim,
    }
}

pub static PAGES: [Page; 4] = [
    Page {
        front: [
            "....~~..", "....~~..", "....~~..", "....~~..", "....~~..", "....~~..", "....~~S.",
            "....~~..",
        ],
        back: [
            "........", "........", "........", "........", "........", "........", "........",
            "........",
        ],
        creases: &[[0.0, 1.0, 6.0]],
        start: [1, 1],
        halves: &[half(Moth, true, [1, 3], 0), half(Moth, false, [1, 7], 0)],
    },
    Page {
        front: [
            "......~~", "......~~", "........", "........", "........", "........", "..~~....",
            "..~~....",
        ],
        back: [
            "~~..~~.S", "~~..~~..", "~~..~~..", "~~..~~..", "......~~", "......~~", "........",
            "........",
        ],
        creases: &[[1.0, 1.0, 6.0], [1.0, 0.0, 4.0]],
        start: [4, 3],
        halves: &[half(Moth, true, [1, 0], 2), half(Moth, false, [6, 4], 3)],
    },
    Page {
        front: [
            "..~~~~..", "..~~~~..", "..~~~~..", "..~~~~..", "..~~~~S.", "..~~~~..", "...~~~~~",
            "..~~~~~~",
        ],
        back: [
            "~~~~~~~~", "~~~~~~~~", "....~~~~", "....~~~~", "......~~", "......~~", ".......~",
            "......~~",
        ],
        creases: &[[1.0, 0.0, 6.0], [0.0, 1.0, 6.0]],
        start: [0, 4],
        halves: &[
            half(Bridge, true, [3, 1], 1),
            half(Bridge, false, [7, 1], 1),
            half(Moth, false, [3, 3], 1),
            half(Moth, true, [7, 3], 1),
        ],
    },
    Page {
        front: [
            "........", ".....S..", "~~~~~~oo", "~~~~~~oo", "..~~~~..", "..~~~~..", "..~~~~..",
            "..~~~~..",
        ],
        back: [
            "~~~~~~~~", "~~~~~~~~", "~~~~..oo", "~~~~..oo", "......~~", "......~~", "......~~",
            "......~~",
        ],
        creases: &[[0.0, 1.0, 6.0], [1.0, -1.0, -2.0], [1.0, 0.0, 4.0]],
        start: [6, 1],
        halves: &[
            half(Key, false, [5, 4], 1),
            half(Key, true, [6, 7], 3),
            half(Moth, false, [0, 3], 0),
            half(Moth, true, [0, 7], 0),
        ],
    },
];
