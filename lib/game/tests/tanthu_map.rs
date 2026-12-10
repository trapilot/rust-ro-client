use std::path::{Path, PathBuf};

use ragnarok_formats::gat::GatFile;
use ragnarok_formats::gnd::GndFile;
use ragnarok_formats::grf::GrfArchive;
use ragnarok_formats::rsw::RswFile;

struct TempGrf(PathBuf);

impl Drop for TempGrf {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// An empty archive under the repository's committed `data/extracted`.
fn committed_data(test: &str) -> (TempGrf, GrfArchive) {
    let path =
        std::env::temp_dir().join(format!("ro_tanthu_{}_{test}.grf", std::process::id()));
    let _ = std::fs::remove_file(&path);
    GrfArchive::create(&path)
        .and_then(|mut grf| grf.save())
        .expect("create empty grf");
    let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/extracted");
    let grf = GrfArchive::open_layered(
        &[path.to_string_lossy().into_owned()],
        Some(data_dir.as_path()),
    )
    .expect("open layered");
    (TempGrf(path), grf)
}

fn read(grf: &GrfArchive, name: &str) -> Vec<u8> {
    grf.read_file(name)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn committed_tanthu_files_load_from_data_dir() {
    let (_tmp, grf) = committed_data("load");

    let rsw = RswFile::parse(&read(&grf, &ragnarok_resources::map::rsw("tanthu"))).unwrap();
    GndFile::parse(&read(&grf, &ragnarok_resources::map::gnd("tanthu"))).unwrap();
    let gat = GatFile::parse(&read(&grf, &ragnarok_resources::map::gat("tanthu"))).unwrap();
    let minimap = read(&grf, &ragnarok_resources::ui::minimap::of("tanthu"));

    assert_eq!((gat.width, gat.height), (300, 360));
    assert_eq!(rsw.gnd_file, "tanthu.gnd");
    assert_eq!(rsw.gat_file, "tanthu.gat");
    assert!(minimap.starts_with(b"BM"));
}

#[test]
fn committed_tanthu_spawn_matches_server() {
    let (_tmp, grf) = committed_data("spawn");

    let gat = GatFile::parse(&read(&grf, &ragnarok_resources::map::gat("tanthu"))).unwrap();

    for y in 232..=234 {
        for x in 161..=163 {
            assert!(gat.is_walkable(x, y), "({x},{y}) must be walkable");
        }
    }
    assert!(!gat.is_walkable(32, 32));
}
