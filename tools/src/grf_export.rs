//! Bulk extraction of a client GRF: listing, single-file unpack, and export of
//! selected asset groups with optional SPR to PNG conversion.

use std::path::{Path, PathBuf};

use ragnarok_formats::grf::GrfArchive;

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
    let _ = grf;
    todo!()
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
    let _ = (grf, out_dir, options);
    todo!()
}

#[derive(Debug)]
pub enum UnpackError {
    Missing,
    UnsafePath,
    Failed(String),
}

pub fn unpack(grf: &GrfArchive, path: &str, out: Option<&Path>) -> Result<PathBuf, UnpackError> {
    let _ = (grf, path, out);
    todo!()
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
