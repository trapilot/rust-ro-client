//! Copies a map's geometry and minimap under another name.

use ragnarok_formats::FormatError;
use ragnarok_formats::grf::GrfArchive;
use ragnarok_formats::rsw::RswFile;
use ragnarok_resources::map;
use ragnarok_resources::ui::minimap;

const RSW_NAME_FIELD_LEN: usize = 40;

/// Returns `(path relative to the data directory, bytes)` for every file of `dst`.
pub fn clone_map(
    grf: &GrfArchive,
    src: &str,
    dst: &str,
) -> Result<Vec<(String, Vec<u8>)>, FormatError> {
    let gat = grf.read_file(&map::gat(src))?;
    let gnd = grf.read_file(&map::gnd(src))?;
    let mut rsw = grf.read_file(&map::rsw(src))?;
    rename_rsw_references(&mut rsw, src, dst)?;

    let mut files = vec![
        (format!("{dst}.gat"), gat),
        (format!("{dst}.gnd"), gnd),
        (format!("{dst}.rsw"), rsw),
    ];
    if let Ok(bmp) = grf.read_file(&minimap::of(src)) {
        let path = minimap::of(dst);
        let relative = path.strip_prefix("data/").unwrap_or(&path);
        files.push((relative.to_string(), bmp));
    }
    Ok(files)
}

fn rename_rsw_references(rsw: &mut [u8], src: &str, dst: &str) -> Result<(), FormatError> {
    let header = RswFile::parse(rsw)?;
    let names_start = match header.version {
        version if version >= (2, 5) => 11,
        version if version >= (2, 2) => 7,
        _ => 6,
    };
    let field_count = 3 + usize::from(header.source_file.is_some());

    let names = &mut rsw[names_start..names_start + field_count * RSW_NAME_FIELD_LEN];
    for field in names.chunks_exact_mut(RSW_NAME_FIELD_LEN) {
        let value = field.split(|&b| b == 0).next().unwrap_or_default();
        let Some(dot) = value.iter().rposition(|&b| b == b'.') else {
            continue;
        };
        if !value[..dot].eq_ignore_ascii_case(src.as_bytes()) {
            continue;
        }
        let renamed = [dst.as_bytes(), &value[dot..]].concat();
        if !dst.is_ascii() || renamed.len() >= RSW_NAME_FIELD_LEN {
            return Err(FormatError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("map name {dst} must be ASCII and fit an RSW name field"),
            )));
        }
        field.fill(0);
        field[..renamed.len()].copy_from_slice(&renamed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ragnarok_formats::rsw::{RswFile, RswObject};
    use std::path::PathBuf;

    const GAT: &[u8] = b"gat-bytes\0\x01\x02";
    const GND: &[u8] = b"gnd-bytes\0\x03\x04";
    const BMP: &[u8] = b"BMminimap";
    const MINIMAP: &str = "data/texture/user_interface/map/src.bmp";

    struct TempGrf(PathBuf);

    impl TempGrf {
        fn create(test: &str, files: &[(&str, &[u8])]) -> (Self, GrfArchive) {
            let path = std::env::temp_dir().join(format!(
                "ro_map_clone_{}_{test}.grf",
                std::process::id()
            ));
            let _ = std::fs::remove_file(&path);
            let mut grf = GrfArchive::create(&path).expect("create temp grf");
            for (name, data) in files {
                grf.add_file(name, data).expect("add file");
            }
            grf.save().expect("save temp grf");
            (Self(path), grf)
        }
    }

    impl Drop for TempGrf {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn put_name(out: &mut Vec<u8>, value: &str, len: usize) {
        let mut field = value.as_bytes().to_vec();
        field.resize(len, 0);
        out.extend(field);
    }

    fn put_floats(out: &mut Vec<u8>, values: &[f32]) {
        for v in values {
            out.extend(v.to_le_bytes());
        }
    }

    fn put_ints(out: &mut Vec<u8>, values: &[i32]) {
        for v in values {
            out.extend(v.to_le_bytes());
        }
    }

    /// An RSW with water, light, one model and one light object.
    fn rsw_bytes(version: (u8, u8), names: [&str; 4]) -> Vec<u8> {
        let mut out = b"GRSW".to_vec();
        out.extend([version.0, version.1]);
        if version >= (2, 5) {
            put_ints(&mut out, &[130]);
        }
        if version >= (2, 2) {
            out.push(7);
        }
        for name in names {
            put_name(&mut out, name, 40);
        }
        put_floats(&mut out, &[12.5]);
        put_ints(&mut out, &[1]);
        put_floats(&mut out, &[1.0, 2.0, 50.0]);
        put_ints(&mut out, &[3, 45, 60]);
        put_floats(&mut out, &[1.0, 0.9, 0.8, 0.3, 0.2, 0.1, 0.5]);
        put_ints(&mut out, &[-500, 500, -500, 500]);
        put_ints(&mut out, &[2, 1]);
        put_name(&mut out, "tree", 40);
        put_ints(&mut out, &[0]);
        put_floats(&mut out, &[1.0]);
        put_ints(&mut out, &[0]);
        put_name(&mut out, "src\\tree.rsm", 80);
        put_name(&mut out, "root", 80);
        put_floats(&mut out, &[1.0, 2.0, 3.0, 0.0, 90.0, 0.0, 1.0, 1.0, 1.0]);
        put_ints(&mut out, &[2]);
        put_name(&mut out, "lamp", 80);
        put_floats(&mut out, &[4.0, 5.0, 6.0, 1.0, 0.5, 0.25, 30.0]);
        out
    }

    fn standard_rsw() -> Vec<u8> {
        rsw_bytes((1, 9), ["src.ini", "src.gnd", "src.gat", ""])
    }

    fn output<'a>(files: &'a [(String, Vec<u8>)], path: &str) -> &'a [u8] {
        &files
            .iter()
            .find(|(name, _)| name == path)
            .unwrap_or_else(|| panic!("missing output {path}"))
            .1
    }

    #[test]
    fn clone_map_copies_terrain_and_minimap() {
        let rsw = standard_rsw();
        let (_tmp, grf) = TempGrf::create(
            "copies",
            &[
                ("data/src.gat", GAT),
                ("data/src.gnd", GND),
                ("data/src.rsw", &rsw),
                (MINIMAP, BMP),
            ],
        );

        let files = clone_map(&grf, "src", "dst").unwrap();

        assert_eq!(files.len(), 4);
        assert_eq!(output(&files, "dst.gat"), GAT);
        assert_eq!(output(&files, "dst.gnd"), GND);
        assert_eq!(output(&files, "texture/user_interface/map/dst.bmp"), BMP);
    }

    #[test]
    fn clone_map_renames_rsw_references() {
        let rsw = standard_rsw();
        let (_tmp, grf) = TempGrf::create(
            "renames",
            &[
                ("data/src.gat", GAT),
                ("data/src.gnd", GND),
                ("data/src.rsw", &rsw),
            ],
        );

        let files = clone_map(&grf, "src", "dst").unwrap();

        let cloned = output(&files, "dst.rsw");
        let expected = rsw_bytes((1, 9), ["dst.ini", "dst.gnd", "dst.gat", ""]);
        assert_eq!(cloned, expected);
        let parsed = RswFile::parse(cloned).unwrap();
        assert_eq!(parsed.gnd_file, "dst.gnd");
        assert_eq!(parsed.gat_file, "dst.gat");
        assert_eq!(parsed.water.level, Some(12.5));
        assert_eq!(parsed.light.latitude, Some(60));
        assert!(matches!(
            parsed.objects.as_slice(),
            [RswObject::Model(m), RswObject::Light(l)]
                if m.model_name == "src\\tree.rsm" && l.range == 30.0
        ));
    }

    #[test]
    fn clone_map_handles_rsw_header_versions() {
        for (version, test) in [((2, 2), "v22"), ((2, 5), "v25")] {
            let rsw = rsw_bytes(version, ["other.ini", "SRC.gnd", "src.gat", "src.gat"]);
            let (_tmp, grf) = TempGrf::create(
                test,
                &[
                    ("data/src.gat", GAT),
                    ("data/src.gnd", GND),
                    ("data/src.rsw", &rsw),
                ],
            );

            let files = clone_map(&grf, "src", "dst").unwrap();

            let expected = rsw_bytes(version, ["other.ini", "dst.gnd", "dst.gat", "dst.gat"]);
            assert_eq!(output(&files, "dst.rsw"), expected, "version {version:?}");
        }
    }

    #[test]
    fn clone_map_fails_when_source_file_missing() {
        let rsw = standard_rsw();
        let all: [(&str, &[u8]); 3] = [
            ("data/src.gat", GAT),
            ("data/src.gnd", GND),
            ("data/src.rsw", &rsw),
        ];
        for (missing, (name, _)) in all.iter().enumerate() {
            let mut files = all.to_vec();
            files.remove(missing);
            let (_tmp, grf) = TempGrf::create(&format!("missing{missing}"), &files);

            assert!(clone_map(&grf, "src", "dst").is_err(), "without {name}");
        }
    }

    #[test]
    fn clone_map_without_minimap() {
        let rsw = standard_rsw();
        let (_tmp, grf) = TempGrf::create(
            "nominimap",
            &[
                ("data/src.gat", GAT),
                ("data/src.gnd", GND),
                ("data/src.rsw", &rsw),
            ],
        );

        let files = clone_map(&grf, "src", "dst").unwrap();

        let mut names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["dst.gat", "dst.gnd", "dst.rsw"]);
    }

    #[test]
    fn clone_map_rejects_too_long_name() {
        let rsw = standard_rsw();
        let (_tmp, grf) = TempGrf::create(
            "longname",
            &[
                ("data/src.gat", GAT),
                ("data/src.gnd", GND),
                ("data/src.rsw", &rsw),
            ],
        );

        assert!(clone_map(&grf, "src", &"d".repeat(36)).is_err());
        assert!(clone_map(&grf, "src", &"d".repeat(35)).is_ok());
    }
}
