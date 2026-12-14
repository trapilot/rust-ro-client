//! Bulk extraction of a client GRF: listing, single-file unpack, and export of
//! selected asset groups with optional SPR to PNG conversion.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ragnarok_formats::Color;
use ragnarok_formats::grf::GrfArchive;
use ragnarok_formats::pal::PalFile;
use ragnarok_formats::spr::SprFile;

pub const PRESETS: &[(&str, &[&str], &[&str])] = &[
    ("sprite", &["data/sprite/"], &["spr", "act"]),
    ("texture", &["data/texture/"], &["bmp", "tga", "jpg", "png"]),
    ("model", &["data/model/"], &["rsm", "rsm2"]),
    ("map", &["data/"], &["rsw", "gnd", "gat"]),
    ("palette", &["data/palette/"], &["pal"]),
    ("audio", &["data/wav/"], &["wav", "mp3"]),
    (
        "ui",
        &[
            "data/texture/유저인터페이스/",
            "data/texture/user_interface/",
        ],
        &["bmp", "tga", "png"],
    ),
    ("table", &["data/"], &["txt", "lua", "lub", "xml"]),
];

#[derive(Debug, Clone, Default)]
pub struct Filter {
    presets: Vec<usize>,
    prefixes: Vec<String>,
    exts: Vec<String>,
}

impl Filter {
    pub fn new(presets: &[&str], prefixes: &[&str], exts: &[&str]) -> Result<Filter, String> {
        let mut indices = Vec::new();
        for name in presets {
            let index = PRESETS
                .iter()
                .position(|(preset, _, _)| preset.eq_ignore_ascii_case(name))
                .ok_or_else(|| {
                    let valid: Vec<&str> = PRESETS.iter().map(|(n, _, _)| *n).collect();
                    format!(
                        "unknown preset `{name}`; valid presets: {}",
                        valid.join(", ")
                    )
                })?;
            indices.push(index);
        }
        Ok(Filter {
            presets: indices,
            prefixes: prefixes.iter().map(|p| canonical(p)).collect(),
            exts: exts
                .iter()
                .map(|e| e.trim_start_matches('.').to_lowercase())
                .collect(),
        })
    }

    pub fn matches(&self, path: &str) -> bool {
        let path = canonical(path);
        let conditions = !self.prefixes.is_empty() || !self.exts.is_empty();
        if self.presets.is_empty() && !conditions {
            return true;
        }
        let ext = extension(&path);
        let preset_hit = self.presets.iter().any(|&i| {
            let (_, prefixes, exts) = PRESETS[i];
            prefixes.iter().any(|p| path.starts_with(p)) && exts.contains(&ext)
        });
        let condition_hit = conditions
            && (self.prefixes.is_empty() || self.prefixes.iter().any(|p| path.starts_with(p)))
            && (self.exts.is_empty() || self.exts.iter().any(|e| e == ext));
        preset_hit || condition_hit
    }
}

fn canonical(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

fn extension(canonical_path: &str) -> &str {
    let file = canonical_path.rsplit('/').next().unwrap_or("");
    file.rsplit_once('.').map_or("", |(_, ext)| ext)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub size: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnsafePath;

pub fn safe_relative_path(name: &str) -> Result<PathBuf, UnsafePath> {
    let unified = name.replace('\\', "/");
    let bytes = unified.as_bytes();
    if unified.starts_with('/') || (bytes.len() >= 2 && bytes[1] == b':') || unified.contains('\0')
    {
        return Err(UnsafePath);
    }
    let mut relative = PathBuf::new();
    for part in unified.split('/') {
        match part {
            "" | "." => {}
            ".." => return Err(UnsafePath),
            part => relative.push(part),
        }
    }
    if relative.as_os_str().is_empty() {
        return Err(UnsafePath);
    }
    Ok(relative)
}

pub fn entries(grf: &GrfArchive) -> Vec<Entry> {
    let sizes: HashMap<String, u32> = grf
        .file_list()
        .into_iter()
        .map(|info| (info.name, info.uncompressed_size))
        .collect();
    let mut list: Vec<Entry> = grf
        .entries_with_original_names()
        .map(|(key, original)| Entry {
            path: original.replace('\\', "/"),
            size: sizes.get(key).copied().unwrap_or(0),
        })
        .collect();
    list.sort_by(|a, b| a.path.cmp(&b.path));
    list
}

pub struct ExportOptions {
    pub filter: Filter,
    pub png: bool,
    pub pal: Option<String>,
    pub force: bool,
    pub dry_run: bool,
    pub manifest: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub path: String,
    pub size: u32,
    pub status: String,
}

#[derive(Debug, Default)]
pub struct Report {
    pub rows: Vec<Row>,
    pub written: usize,
    pub skipped: usize,
    pub png: usize,
    pub errors: usize,
}

pub fn export(
    grf: &GrfArchive,
    out_dir: &Path,
    options: &ExportOptions,
) -> std::io::Result<Report> {
    let selected: Vec<Entry> = entries(grf)
        .into_iter()
        .filter(|entry| options.filter.matches(&entry.path))
        .collect();
    let mut report = Report::default();

    if options.dry_run {
        report.rows = selected
            .into_iter()
            .map(|entry| Row {
                path: entry.path,
                size: entry.size,
                status: "dry-run".to_string(),
            })
            .collect();
        return Ok(report);
    }

    let palette = match &options.pal {
        Some(path) => Some(load_palette(grf, path)?),
        None => None,
    };
    std::fs::create_dir_all(out_dir)?;

    for entry in &selected {
        export_entry(grf, entry, out_dir, options, palette.as_ref(), &mut report);
    }

    report
        .rows
        .sort_by(|a, b| (&a.path, &a.status).cmp(&(&b.path, &b.status)));
    let manifest = options
        .manifest
        .clone()
        .unwrap_or_else(|| out_dir.join("manifest.tsv"));
    let mut text = String::from("path\tsize\tstatus\n");
    for row in &report.rows {
        text.push_str(&format!("{}\t{}\t{}\n", row.path, row.size, row.status));
    }
    std::fs::write(manifest, text)?;
    Ok(report)
}

fn load_palette(grf: &GrfArchive, path: &str) -> std::io::Result<[Color; 256]> {
    let invalid = |msg: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, msg);
    let data = grf
        .read_file(path)
        .map_err(|e| invalid(format!("--pal {path}: {e}")))?;
    let pal = PalFile::parse(&data).map_err(|e| invalid(format!("--pal {path}: {e}")))?;
    Ok(pal.colors)
}

fn export_entry(
    grf: &GrfArchive,
    entry: &Entry,
    out_dir: &Path,
    options: &ExportOptions,
    palette: Option<&[Color; 256]>,
    report: &mut Report,
) {
    let push = |report: &mut Report, status: String| {
        if status.starts_with("error:") {
            report.errors += 1;
        }
        report.rows.push(Row {
            path: entry.path.clone(),
            size: entry.size,
            status,
        });
    };

    let Ok(relative) = safe_relative_path(&entry.path) else {
        push(report, "error:unsafe-path".to_string());
        return;
    };
    let target = out_dir.join(&relative);
    let wants_png = options.png && extension(&canonical(&entry.path)) == "spr";
    let mut data: Option<Vec<u8>> = None;

    if target.exists() && !options.force {
        report.skipped += 1;
        push(report, "skipped".to_string());
    } else {
        match grf.read_file(&entry.path) {
            Err(e) => {
                push(report, error_status(&e.to_string()));
                return;
            }
            Ok(bytes) => {
                match write_file(&target, &bytes) {
                    Ok(()) => {
                        report.written += 1;
                        push(report, "written".to_string());
                    }
                    Err(e) => {
                        push(report, error_status(&e.to_string()));
                        return;
                    }
                }
                data = Some(bytes);
            }
        }
    }

    if !wants_png {
        return;
    }
    let bytes = match data {
        Some(bytes) => bytes,
        None => match grf.read_file(&entry.path) {
            Ok(bytes) => bytes,
            Err(e) => {
                push(report, error_status(&e.to_string()));
                return;
            }
        },
    };
    let frames_dir = target.with_extension("");
    match write_png_frames(&bytes, &frames_dir, palette, options.force) {
        Ok(count) => {
            report.png += count;
            push(report, format!("png:{count}"));
        }
        Err(msg) => push(report, error_status(&msg)),
    }
}

fn write_file(target: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(target, bytes)
}

fn error_status(msg: &str) -> String {
    let flat: String = msg
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    format!("error:{flat}")
}

fn write_png_frames(
    data: &[u8],
    dir: &Path,
    palette: Option<&[Color; 256]>,
    force: bool,
) -> Result<usize, String> {
    let decoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let spr = SprFile::parse(data).map_err(|e| e.to_string())?;
        if palette.is_none() && spr.palette.is_none() {
            return Err("spr has no palette; pass --pal".to_string());
        }
        Ok(spr.to_rgba_images_with_palette(palette).0)
    }))
    .unwrap_or_else(|_| Err("spr decode failed".to_string()))?;

    let mut written = 0;
    for (index, frame) in decoded.into_iter().enumerate() {
        let path = dir.join(format!("{index:03}.png"));
        if path.exists() && !force {
            continue;
        }
        let image = image::RgbaImage::from_raw(frame.width, frame.height, frame.data)
            .ok_or_else(|| format!("frame {index}: bad pixel buffer"))?;
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        image
            .save_with_format(&path, image::ImageFormat::Png)
            .map_err(|e| format!("frame {index}: {e}"))?;
        written += 1;
    }
    Ok(written)
}

#[derive(Debug)]
pub enum UnpackError {
    Missing,
    UnsafePath,
    Failed(String),
}

pub fn unpack(grf: &GrfArchive, path: &str, out: Option<&Path>) -> Result<PathBuf, UnpackError> {
    let key = ragnarok_asset_names::normalize(path);
    let original = grf
        .entries_with_original_names()
        .find(|(entry_key, _)| *entry_key == key)
        .map(|(_, original)| original.replace('\\', "/"));
    if original.is_none() && !grf.file_exists(path) {
        return Err(UnpackError::Missing);
    }
    let data = grf
        .read_file(path)
        .map_err(|e| UnpackError::Failed(e.to_string()))?;
    let target = match out {
        Some(out) => out.to_path_buf(),
        None => safe_relative_path(&original.unwrap_or_else(|| path.to_string()))
            .map_err(|_| UnpackError::UnsafePath)?,
    };
    write_file(&target, &data).map_err(|e| UnpackError::Failed(e.to_string()))?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filter(presets: &[&str], prefixes: &[&str], exts: &[&str]) -> Filter {
        Filter::new(presets, prefixes, exts).unwrap()
    }

    #[test]
    fn filter_preset_sprite_selects_spr_act() {
        let f = filter(&["sprite"], &[], &[]);
        assert!(f.matches("data\\sprite\\몬스터\\poring.spr"));
        assert!(f.matches("data/sprite/a/b.act"));
        assert!(!f.matches("data/sprite/a/b.pal"));
        assert!(!f.matches("data/texture/a.spr"));
        assert!(!f.matches("data/wav/a.wav"));
    }

    #[test]
    fn filter_prefix_ext_case_insensitive() {
        let f = filter(&[], &["DATA\\Sprite"], &["SPR"]);
        assert!(f.matches("data/sprite/x/y.spr"));
        assert!(f.matches("Data\\SPRITE\\X\\Y.Spr"));
        assert!(!f.matches("data/sprite/x/y.act"));
        assert!(!f.matches("data/texture/y.spr"));
    }

    #[test]
    fn filter_presets_union_prefix_ext_and() {
        let f = filter(&["palette"], &["data/wav/"], &["mp3"]);
        assert!(f.matches("data/palette/a.pal"));
        assert!(f.matches("data/wav/a.mp3"));
        assert!(!f.matches("data/wav/a.wav"));
        assert!(!f.matches("data/bgm/a.mp3"));
        let two_ext = filter(&[], &["data/wav/"], &["mp3", ".wav"]);
        assert!(two_ext.matches("data/wav/a.wav"));
        assert!(two_ext.matches("data/wav/a.mp3"));
    }

    #[test]
    fn filter_unknown_preset_errors() {
        let err = Filter::new(&["nope"], &[], &[]).unwrap_err();
        assert!(err.contains("nope"));
        for (name, _, _) in PRESETS {
            assert!(err.contains(name), "{err} lacks {name}");
        }
    }

    #[test]
    fn filter_none_selects_all() {
        let f = filter(&[], &[], &[]);
        assert!(f.matches("data/anything/at/all.bin"));
        assert!(f.matches("README"));
    }

    fn unsafe_path(name: &str) {
        assert_eq!(safe_relative_path(name), Err(UnsafePath), "{name}");
    }

    #[test]
    fn path_normalizes_backslash() {
        let path = safe_relative_path("data\\sprite\\a.spr").unwrap();
        assert_eq!(path, PathBuf::from("data/sprite/a.spr"));
        let out = Path::new("/out");
        assert_eq!(out.join(path), PathBuf::from("/out/data/sprite/a.spr"));
    }

    #[test]
    fn path_rejects_parent_dir() {
        unsafe_path("..\\..\\evil.txt");
        unsafe_path("../evil.txt");
        unsafe_path("..");
    }

    #[test]
    fn path_rejects_absolute() {
        unsafe_path("/etc/x");
        unsafe_path("C:\\x");
        unsafe_path("c:/x");
        unsafe_path("\\\\srv\\x");
        unsafe_path("\\x");
    }

    #[test]
    fn path_rejects_inner_parent() {
        unsafe_path("data/../../x");
        unsafe_path("data\\sprite\\..\\..\\..\\x");
        unsafe_path("data/a/../b");
    }
}
