//! Writes the resource-name columns of the name tables in English, so that a
//! rebuilt archive holds no Korean resource name.
//!
//! Only the tables listed in `layout_of` are touched; display text tables and
//! `.lub` files are not. A table is edited as bytes: everything but a rewritten
//! column, including comments, lines that are not rows and line endings, stays
//! as it was.

use ragnarok_asset_names::rename;
use ragnarok_formats::lua_table::decode_euc_kr;
use ragnarok_resources::table;

/// UTF-8, UTF-16LE and UTF-16BE: the marks that make `decode_euc_kr` read its
/// input as Unicode instead.
const BYTE_ORDER_MARKS: [&[u8]; 3] = [b"\xef\xbb\xbf", b"\xff\xfe", b"\xfe\xff"];

fn has_byte_order_mark(bytes: &[u8]) -> bool {
    BYTE_ORDER_MARKS.iter().any(|mark| bytes.starts_with(mark))
}

#[derive(Clone, Copy)]
enum Layout {
    /// `id#name#`
    IdName,
    /// `requested#opened#`
    Alias,
    /// `map.rsw#bgm\track.mp3#`
    Bgm,
}

/// `name` is an entry's normalized name.
fn layout_of(name: &str) -> Option<Layout> {
    match name {
        table::IDENTIFIED_ITEM_RESOURCE
        | table::UNIDENTIFIED_ITEM_RESOURCE
        | table::CARD_ILLUSTRATION_NAME => Some(Layout::IdName),
        table::RES_NAME => Some(Layout::Alias),
        table::MP3_NAME => Some(Layout::Bgm),
        _ => None,
    }
}

/// The new content of the entry `name` and the number of changed rows, or
/// `None` when it is not a resource-name table.
pub(super) fn rewrite(name: &str, data: &[u8]) -> Option<(Vec<u8>, usize)> {
    let layout = layout_of(name)?;
    // The client decodes a file with a byte order mark as Unicode, so it must
    // not be split into CP949 columns.
    if has_byte_order_mark(data) {
        return Some((data.to_vec(), 0));
    }

    let is_break = |b: &u8| matches!(b, b'\r' | b'\n');
    let mut out = Vec::with_capacity(data.len());
    let mut rows = 0;
    for chunk in data.split_inclusive(is_break) {
        let end = chunk.iter().position(is_break).unwrap_or(chunk.len());
        let (line, ending) = chunk.split_at(end);
        match rewrite_line(layout, line) {
            Some(new) if new != line => {
                out.extend_from_slice(&new);
                rows += 1;
            }
            _ => out.extend_from_slice(line),
        }
        out.extend_from_slice(ending);
    }
    Some((out, rows))
}

/// `None` when `line` is not a row of this layout.
///
/// `#` is never part of a CP949 character, so the columns can be split as bytes.
fn rewrite_line(layout: Layout, line: &[u8]) -> Option<Vec<u8>> {
    if line.trim_ascii_start().starts_with(b"//") {
        return None;
    }
    let mut parts = line.splitn(3, |&b| b == b'#');
    // A third part exists only when the second column is closed by a `#`.
    let (first, second, rest) = (parts.next()?, parts.next()?, parts.next()?);

    let (first, second) = match layout {
        Layout::IdName => {
            let id = first.trim_ascii();
            if id.is_empty() || !id.iter().all(u8::is_ascii_digit) {
                return None;
            }
            (first.to_vec(), english(second)?)
        }
        // `ResNameTable` takes both columns as they are, padding included.
        Layout::Alias => (english(first)?, english(second)?),
        Layout::Bgm => {
            if first.trim_ascii().is_empty() {
                return None;
            }
            // `parse_mp3_name_table` trims the value, so the padding must not
            // become part of the track name.
            let value = second.trim_ascii();
            let lead = second.len() - second.trim_ascii_start().len();
            let padded = [
                &second[..lead],
                &english(value)?,
                &second[lead + value.len()..],
            ]
            .concat();
            (first.to_vec(), padded)
        }
    };
    Some([&first[..], b"#", &second[..], b"#", rest].concat())
}

/// A column's English bytes. `None` for an empty column, and for bytes that are
/// not CP949, which renaming would destroy. A column that starts with a byte
/// order mark is not CP949 either.
fn english(column: &[u8]) -> Option<Vec<u8>> {
    if column.is_empty() || has_byte_order_mark(column) {
        return None;
    }
    let text = decode_euc_kr(column);
    if text.contains(char::REPLACEMENT_CHARACTER) {
        return None;
    }
    Some(rename(&text).into_bytes())
}
