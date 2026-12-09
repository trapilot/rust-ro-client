pub mod act;
pub mod builtin_accessory_table;
pub mod builtin_name_table;
pub mod damage_number;
pub mod flat_map;
pub mod fog_table;
pub mod gat;
pub mod gnd;
pub mod gr2;
pub mod grf;
pub mod imf;
pub mod lua_table;
pub mod lub;
pub mod map_coordinates;
mod mixcrypt;
pub mod pal;
pub mod pettalk;
pub mod res_name_table;
pub mod rsm;
pub mod rsw;
pub mod spr;
pub mod str_effect;

use std::io::{Cursor, Read, Write};

use byteorder::{LittleEndian as LE, ReadBytesExt};
use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Color = [u8; 4];

#[derive(Debug)]
pub enum FormatError {
    InvalidMagic,
    UnsupportedVersion(u8, u8),
    UnexpectedEof,
    DecompressionFailed(String),
    InvalidString,
    ReadOnly,
    Io(std::io::Error),
}

impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FormatError::InvalidMagic => write!(f, "invalid magic signature"),
            FormatError::UnsupportedVersion(maj, min) => {
                write!(f, "unsupported version {maj}.{min}")
            }
            FormatError::UnexpectedEof => write!(f, "unexpected end of file"),
            FormatError::DecompressionFailed(msg) => write!(f, "decompression failed: {msg}"),
            FormatError::InvalidString => write!(f, "invalid string encoding"),
            FormatError::ReadOnly => write!(f, "archive opened as read-only"),
            FormatError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for FormatError {}

impl From<std::io::Error> for FormatError {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            FormatError::UnexpectedEof
        } else {
            FormatError::Io(e)
        }
    }
}

/// RO convention: magenta pixels (FF00FF) represent transparency in BMP textures.
pub fn apply_magenta_transparency(rgba_data: &mut [u8]) {
    for pixel in rgba_data.chunks_exact_mut(4) {
        if pixel[0] >= 0xF8 && pixel[1] <= 0x07 && pixel[2] >= 0xF8 {
            pixel[0] = 0;
            pixel[1] = 0;
            pixel[2] = 0;
            pixel[3] = 0;
        }
    }
}

pub const WHITE_KEY_MIN_CHANNEL: u8 = 0xC0;
pub const WHITE_KEY_MAX_SPREAD: u8 = 24;

fn is_near_white(px: &[u8]) -> bool {
    let (min, max) = (px[0].min(px[1]).min(px[2]), px[0].max(px[1]).max(px[2]));
    px[3] != 0 && min >= WHITE_KEY_MIN_CHANNEL && max - min <= WHITE_KEY_MAX_SPREAD
}

/// Makes the near-white background connected to the image border transparent.
/// Returns true when it changed the image.
pub fn clear_white_edge_background(rgba: &mut [u8], width: u32, height: u32) -> bool {
    let (w, h) = (width as usize, height as usize);
    if w == 0 || h == 0 || rgba.len() != w * h * 4 {
        return false;
    }
    let near_white = |rgba: &[u8], x: usize, y: usize| is_near_white(&rgba[(y * w + x) * 4..]);
    let corners = [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)];
    if !corners.iter().all(|&(x, y)| near_white(rgba, x, y)) {
        return false;
    }

    let mut visited = vec![false; w * h];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut seed = |x: usize, y: usize, stack: &mut Vec<(usize, usize)>| {
        if !visited[y * w + x] && near_white(rgba, x, y) {
            visited[y * w + x] = true;
            stack.push((x, y));
        }
    };
    for x in 0..w {
        seed(x, 0, &mut stack);
        seed(x, h - 1, &mut stack);
    }
    for y in 0..h {
        seed(0, y, &mut stack);
        seed(w - 1, y, &mut stack);
    }

    while let Some((x, y)) = stack.pop() {
        let i = (y * w + x) * 4;
        rgba[i..i + 4].copy_from_slice(&[0, 0, 0, 0]);
        let mut visit = |nx: usize, ny: usize| {
            if !visited[ny * w + nx] && is_near_white(&rgba[(ny * w + nx) * 4..]) {
                visited[ny * w + nx] = true;
                stack.push((nx, ny));
            }
        };
        if x > 0 {
            visit(x - 1, y);
        }
        if x + 1 < w {
            visit(x + 1, y);
        }
        if y > 0 {
            visit(x, y - 1);
        }
        if y + 1 < h {
            visit(x, y + 1);
        }
    }
    true
}

pub fn zlib_compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    if encoder.write_all(data).is_err() {
        return Vec::new();
    }
    encoder.finish().unwrap_or_default()
}

pub fn zlib_decompress(data: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = ZlibDecoder::new(data);
    let mut out = Vec::new();
    decoder.read_to_end(&mut out).ok()?;
    Some(out)
}

pub(crate) fn read_string(cursor: &mut Cursor<&[u8]>, len: usize) -> Result<String, FormatError> {
    let mut buf = vec![0u8; len];
    cursor.read_exact(&mut buf)?;
    let trimmed = buf.split(|&b| b == 0).next().unwrap_or(&buf);
    let (decoded, _, had_errors) = encoding_rs::EUC_KR.decode(trimmed);
    if had_errors {
        return Err(FormatError::InvalidString);
    }
    Ok(decoded.into_owned())
}

#[allow(dead_code)]
pub(crate) fn read_string_lossy(
    cursor: &mut Cursor<&[u8]>,
    len: usize,
) -> Result<String, FormatError> {
    let mut buf = vec![0u8; len];
    cursor.read_exact(&mut buf)?;
    let trimmed = buf.split(|&b| b == 0).next().unwrap_or(&buf);
    let (decoded, _, _) = encoding_rs::EUC_KR.decode(trimmed);
    Ok(decoded.into_owned())
}

pub(crate) fn read_length_string(cursor: &mut Cursor<&[u8]>) -> Result<String, FormatError> {
    let len = cursor.read_u32::<LE>()? as usize;
    read_string(cursor, len)
}

pub(crate) fn read_vec3(cursor: &mut Cursor<&[u8]>) -> Result<Vec3, FormatError> {
    Ok([
        cursor.read_f32::<LE>()?,
        cursor.read_f32::<LE>()?,
        cursor.read_f32::<LE>()?,
    ])
}

pub(crate) fn version_at_least(version: (u8, u8), major: u8, minor: u8) -> bool {
    version.0 > major || (version.0 == major && version.1 >= minor)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: [u8; 4] = [255, 255, 255, 255];
    const BROWN: [u8; 4] = [120, 90, 60, 255];
    const CLEAR: [u8; 4] = [0, 0, 0, 0];

    fn image(w: usize, h: usize, fill: [u8; 4]) -> Vec<u8> {
        fill.repeat(w * h)
    }

    fn set(img: &mut [u8], w: usize, x: usize, y: usize, px: [u8; 4]) {
        img[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&px);
    }

    fn get(img: &[u8], w: usize, x: usize, y: usize) -> [u8; 4] {
        let i = (y * w + x) * 4;
        [img[i], img[i + 1], img[i + 2], img[i + 3]]
    }

    fn ring_image() -> Vec<u8> {
        let mut img = image(6, 4, WHITE);
        for y in 1..3 {
            for x in 1..5 {
                set(&mut img, 6, x, y, BROWN);
            }
        }
        img
    }

    #[test]
    fn white_edge_ring_becomes_transparent() {
        let mut img = ring_image();
        assert!(clear_white_edge_background(&mut img, 6, 4));
        for y in 0..4 {
            for x in 0..6 {
                let inner = (1..5).contains(&x) && (1..3).contains(&y);
                let expected = if inner { BROWN } else { CLEAR };
                assert_eq!(get(&img, 6, x, y), expected, "pixel {x},{y}");
            }
        }
    }

    #[test]
    fn white_edge_keeps_enclosed_white() {
        let mut img = image(5, 5, WHITE);
        for y in 1..4 {
            for x in 1..4 {
                set(&mut img, 5, x, y, BROWN);
            }
        }
        set(&mut img, 5, 2, 2, WHITE);
        assert!(clear_white_edge_background(&mut img, 5, 5));
        assert_eq!(get(&img, 5, 2, 2), WHITE);
        assert_eq!(get(&img, 5, 0, 0), CLEAR);
    }

    #[test]
    fn white_edge_skips_magenta_cornered_image() {
        let mut img = image(4, 4, BROWN);
        for (x, y) in [(0, 0), (3, 0), (0, 3), (3, 3)] {
            set(&mut img, 4, x, y, CLEAR);
        }
        for (x, y) in [(1, 0), (2, 0), (0, 1), (3, 2)] {
            set(&mut img, 4, x, y, [230, 230, 230, 255]);
        }
        let before = img.clone();
        assert!(!clear_white_edge_background(&mut img, 4, 4));
        assert_eq!(img, before);
    }

    #[test]
    fn white_edge_thresholds_and_stops_at_non_white() {
        let mut img = image(5, 3, WHITE);
        set(&mut img, 5, 1, 0, [226, 228, 229, 255]);
        set(&mut img, 5, 2, 0, [184, 182, 178, 255]);
        set(&mut img, 5, 3, 0, [230, 200, 170, 255]);
        for y in 1..3 {
            for x in 1..4 {
                set(&mut img, 5, x, y, BROWN);
            }
        }
        set(&mut img, 5, 2, 1, [250, 250, 250, 255]);
        assert!(clear_white_edge_background(&mut img, 5, 3));
        assert_eq!(get(&img, 5, 1, 0), CLEAR);
        assert_eq!(get(&img, 5, 2, 0), [184, 182, 178, 255]);
        assert_eq!(get(&img, 5, 3, 0), [230, 200, 170, 255]);
        assert_eq!(get(&img, 5, 2, 1), [250, 250, 250, 255]);
    }

    #[test]
    fn white_edge_rejects_bad_dimensions() {
        let mut img = image(4, 4, WHITE);
        let before = img.clone();
        assert!(!clear_white_edge_background(&mut img, 3, 4));
        assert!(!clear_white_edge_background(&mut img, 0, 4));
        assert!(!clear_white_edge_background(&mut img, 4, 0));
        assert_eq!(img, before);
        let mut empty: Vec<u8> = Vec::new();
        assert!(!clear_white_edge_background(&mut empty, 0, 0));
    }

    #[test]
    fn white_edge_large_image_is_iterative() {
        let mut img = image(1024, 1024, WHITE);
        assert!(clear_white_edge_background(&mut img, 1024, 1024));
        assert!(img.chunks_exact(4).all(|p| p == CLEAR));
    }

    #[test]
    fn near_magenta_keys_out_but_neighbouring_colours_stay() {
        let mut px = [
            255, 0, 255, 255, 252, 4, 252, 255, 248, 7, 248, 255, 247, 8, 247, 255, 255, 0, 200,
            255,
        ];
        apply_magenta_transparency(&mut px);
        assert_eq!(&px[0..4], &[0, 0, 0, 0]);
        assert_eq!(&px[4..8], &[0, 0, 0, 0]);
        assert_eq!(&px[8..12], &[0, 0, 0, 0]);
        assert_eq!(&px[12..16], &[247, 8, 247, 255]);
        assert_eq!(&px[16..20], &[255, 0, 200, 255]);
    }

    #[test]
    fn zlib_round_trip_small_buffer() {
        let data = b"BM emblem payload \x00\x01\x02\x03 magenta".to_vec();
        let compressed = zlib_compress(&data);
        assert_ne!(compressed, data);
        assert_eq!(zlib_decompress(&compressed), Some(data));
        assert_eq!(zlib_decompress(b"not zlib data"), None);
    }
}
