//! What scenes drawn in several media at once need: letters, and words for them.

/// How a surface is drawn, in a scene with media. Goes in `Instance::surface`
/// along with the word it is written with, by `Medium::with`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Medium {
    /// Just its own colour.
    Plain = 0,
    Ascii = 1,
    Pixel = 2,
    Pencil = 3,
}

impl Medium {
    /// Word 0 is no word: letters are chosen by how light things are.
    pub fn with(self, word: u8) -> u8 {
        debug_assert!(word < 64);
        self as u8 | word << 2
    }
}

/// Draws a scene in media instead of plain ink. Letters are capitals.
#[derive(Clone, Debug, Default)]
pub struct Media {
    /// What the sky is drawn in.
    pub sky: u8,
    /// Up to 64 words of up to 8 letters.
    pub words: Vec<String>,
    /// Up to three lines at the bottom of the screen.
    pub text: Vec<String>,
    /// How much colour ASCII, pixels and pencil have, from 0 to 1.
    pub color: [f32; 3],
}

pub(crate) const SIZE: usize = 556;
const LINE: usize = 100;

/// Rows of 5 bits from the top, for characters from space to underscore.
const FONT: [[u8; 7]; 64] = {
    let mut font = [[0; 7]; 64];
    let known: [(u8, [u8; 7]); 52] = [
        (b'A', [14, 17, 17, 31, 17, 17, 17]),
        (b'B', [30, 17, 17, 30, 17, 17, 30]),
        (b'C', [14, 17, 16, 16, 16, 17, 14]),
        (b'D', [30, 17, 17, 17, 17, 17, 30]),
        (b'E', [31, 16, 16, 30, 16, 16, 31]),
        (b'F', [31, 16, 16, 30, 16, 16, 16]),
        (b'G', [14, 17, 16, 23, 17, 17, 15]),
        (b'H', [17, 17, 17, 31, 17, 17, 17]),
        (b'I', [14, 4, 4, 4, 4, 4, 14]),
        (b'J', [7, 2, 2, 2, 2, 18, 12]),
        (b'K', [17, 18, 20, 24, 20, 18, 17]),
        (b'L', [16, 16, 16, 16, 16, 16, 31]),
        (b'M', [17, 27, 21, 21, 17, 17, 17]),
        (b'N', [17, 17, 25, 21, 19, 17, 17]),
        (b'O', [14, 17, 17, 17, 17, 17, 14]),
        (b'P', [30, 17, 17, 30, 16, 16, 16]),
        (b'Q', [14, 17, 17, 17, 21, 18, 13]),
        (b'R', [30, 17, 17, 30, 20, 18, 17]),
        (b'S', [15, 16, 16, 14, 1, 1, 30]),
        (b'T', [31, 4, 4, 4, 4, 4, 4]),
        (b'U', [17, 17, 17, 17, 17, 17, 14]),
        (b'V', [17, 17, 17, 17, 17, 10, 4]),
        (b'W', [17, 17, 17, 21, 21, 21, 10]),
        (b'X', [17, 17, 10, 4, 10, 17, 17]),
        (b'Y', [17, 17, 17, 10, 4, 4, 4]),
        (b'Z', [31, 1, 2, 4, 8, 16, 31]),
        (b'0', [14, 17, 19, 21, 25, 17, 14]),
        (b'1', [4, 12, 4, 4, 4, 4, 14]),
        (b'2', [14, 17, 1, 2, 4, 8, 31]),
        (b'3', [31, 2, 4, 2, 1, 17, 14]),
        (b'4', [2, 6, 10, 18, 31, 2, 2]),
        (b'5', [31, 16, 30, 1, 1, 17, 14]),
        (b'6', [6, 8, 16, 30, 17, 17, 14]),
        (b'7', [31, 1, 2, 4, 8, 8, 8]),
        (b'8', [14, 17, 17, 14, 17, 17, 14]),
        (b'9', [14, 17, 17, 15, 1, 2, 12]),
        (b'.', [0, 0, 0, 0, 0, 12, 12]),
        (b',', [0, 0, 0, 0, 12, 4, 8]),
        (b':', [0, 12, 12, 0, 12, 12, 0]),
        (b'-', [0, 0, 0, 31, 0, 0, 0]),
        (b'=', [0, 0, 31, 0, 31, 0, 0]),
        (b'+', [0, 4, 4, 31, 4, 4, 0]),
        (b'*', [0, 4, 21, 14, 21, 4, 0]),
        (b'#', [10, 10, 31, 10, 31, 10, 10]),
        (b'%', [24, 25, 2, 4, 8, 19, 3]),
        (b'@', [14, 17, 1, 13, 21, 21, 14]),
        (b'/', [0, 1, 2, 4, 8, 16, 0]),
        (b'>', [8, 4, 2, 1, 2, 4, 8]),
        (b'(', [2, 4, 8, 8, 8, 4, 2]),
        (b')', [8, 4, 2, 2, 2, 4, 8]),
        (b'!', [4, 4, 4, 4, 4, 0, 4]),
        (b'?', [14, 17, 1, 2, 4, 0, 4]),
    ];
    let mut i = 0;
    while i < known.len() {
        font[known[i].0 as usize - 32] = known[i].1;
        i += 1;
    }
    font
};

/// The font, then the words, then the lines, as the shader reads them.
pub(crate) fn pack(media: &Media) -> [u32; SIZE] {
    let mut all = [0; SIZE];
    for (i, rows) in FONT.iter().enumerate() {
        for (y, row) in rows.iter().enumerate() {
            all[i * 2 + y / 4] |= u32::from(*row) << (y % 4 * 8);
        }
    }
    let code = |c: u8| u32::from(c.to_ascii_uppercase().clamp(32, 95) - 32);
    for (i, word) in media.words.iter().take(64).enumerate() {
        for (j, c) in word.bytes().take(8).enumerate() {
            all[128 + i * 2 + j / 4] |= (code(c) + 1) << (j % 4 * 8);
        }
    }
    for (i, line) in media.text.iter().take(3).enumerate() {
        for (j, c) in line.bytes().take(LINE).enumerate() {
            all[256 + i * LINE + j] = code(c);
        }
    }
    all
}
