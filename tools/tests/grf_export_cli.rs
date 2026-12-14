//! `grf-export` end to end through the binary: files written, manifest, exit codes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use ragnarok_formats::grf::GrfArchive;

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "grf_export_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn make_grf(dir: &Scratch, files: &[(&str, &[u8])]) -> PathBuf {
    let path = dir.path("test.grf");
    let mut grf = GrfArchive::create(&path).unwrap();
    for (name, data) in files {
        grf.add_file(name, data).unwrap();
    }
    grf.save().unwrap();
    path
}

fn run(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grf-export"))
        .args(args)
        .output()
        .unwrap()
}

fn run_str(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grf-export"))
        .args(args)
        .output()
        .unwrap()
}

fn export(grf: &Path, out: &Path, extra: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_grf-export"));
    cmd.arg("export").arg(grf).arg(out).args(extra);
    cmd.output().unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn manifest_rows(out: &Path) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(out.join("manifest.tsv")).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("path\tsize\tstatus"));
    lines
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn status_of(rows: &[Vec<String>], path: &str) -> Vec<String> {
    rows.iter()
        .filter(|r| r[0] == path)
        .map(|r| r[2].clone())
        .collect()
}

const THREE: &[(&str, &[u8])] = &[
    ("data\\texture\\a.bmp", b"bmp-bytes"),
    ("data/wav/b.wav", b"wav-bytes"),
    ("data\\notes\\c.txt", b"txt-bytes"),
];

fn spr_bytes(images: &[(u16, u16, &[u8])], palette: &[(usize, [u8; 4])]) -> Vec<u8> {
    let mut out = b"SP".to_vec();
    out.extend_from_slice(&[1, 1]);
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());
    for (w, h, data) in images {
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.extend_from_slice(data);
    }
    let mut colors = [[0u8; 4]; 256];
    for (index, color) in palette {
        colors[*index] = *color;
    }
    for color in colors {
        out.extend_from_slice(&color);
    }
    out
}

fn two_image_spr() -> Vec<u8> {
    spr_bytes(
        &[(2, 1, &[1, 2]), (1, 2, &[2, 1])],
        &[(1, [10, 20, 30, 255]), (2, [40, 50, 60, 255])],
    )
}

fn pal_bytes(palette: &[(usize, [u8; 4])]) -> Vec<u8> {
    let mut out = vec![0u8; 1024];
    for (index, color) in palette {
        out[index * 4..index * 4 + 4].copy_from_slice(color);
    }
    out
}

#[test]
fn export_writes_files_and_manifest() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, THREE);
    let out = dir.path("out");
    let result = export(&grf_path, &out, &[]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));

    let grf = GrfArchive::open(&grf_path).unwrap();
    for (name, _) in THREE {
        let on_disk = out.join(name.replace('\\', "/"));
        assert_eq!(
            std::fs::read(&on_disk).unwrap(),
            grf.read_file(name).unwrap()
        );
    }
    let rows = manifest_rows(&out);
    let paths: Vec<&str> = rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(
        paths,
        ["data/notes/c.txt", "data/texture/a.bmp", "data/wav/b.wav"]
    );
    assert!(rows.iter().all(|r| r[2] == "written"));
    assert_eq!(rows[1][1], "9");
    assert!(stderr(&result).contains("written 3, skipped 0, png 0, errors 0"));
}

#[test]
fn export_skips_existing() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, THREE);
    let out = dir.path("out");
    export(&grf_path, &out, &[]);
    let second = export(&grf_path, &out, &[]);
    assert_eq!(second.status.code(), Some(0));
    let rows = manifest_rows(&out);
    assert!(rows.iter().all(|r| r[2] == "skipped"), "{rows:?}");
    assert!(stderr(&second).contains("written 0, skipped 3"));
    assert_eq!(
        std::fs::read(out.join("data/wav/b.wav")).unwrap(),
        b"wav-bytes"
    );
}

#[test]
fn export_force_overwrites() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, THREE);
    let out = dir.path("out");
    export(&grf_path, &out, &[]);
    std::fs::write(out.join("data/wav/b.wav"), b"edited").unwrap();
    let forced = export(&grf_path, &out, &["--force"]);
    assert_eq!(forced.status.code(), Some(0));
    assert_eq!(
        std::fs::read(out.join("data/wav/b.wav")).unwrap(),
        b"wav-bytes"
    );
    assert!(manifest_rows(&out).iter().all(|r| r[2] == "written"));
}

#[test]
fn export_dry_run_writes_nothing() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, THREE);
    let out = dir.path("out");
    let result = export(&grf_path, &out, &["--dry-run"]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    assert!(!out.join("manifest.tsv").exists());
    let leftovers = std::fs::read_dir(&out).map(|d| d.count()).unwrap_or(0);
    assert_eq!(leftovers, 0);
    let stdout = String::from_utf8_lossy(&result.stdout).into_owned();
    assert!(stdout.contains("data/wav/b.wav"));
}

#[test]
fn export_png_frames_from_spr() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, &[("data\\sprite\\foo\\bar.spr", &two_image_spr())]);
    let out = dir.path("out");
    let result = export(&grf_path, &out, &["--png"]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));

    assert!(out.join("data/sprite/foo/bar.spr").exists());
    let first = image::open(out.join("data/sprite/foo/bar/000.png")).unwrap();
    let second = image::open(out.join("data/sprite/foo/bar/001.png")).unwrap();
    assert_eq!((first.width(), first.height()), (2, 1));
    assert_eq!((second.width(), second.height()), (1, 2));
    let rows = manifest_rows(&out);
    assert_eq!(
        status_of(&rows, "data/sprite/foo/bar.spr"),
        ["png:2", "written"]
    );
    assert!(stderr(&result).contains("png 2"));
}

#[test]
fn export_png_uses_palette_override() {
    let dir = Scratch::new();
    let pal = pal_bytes(&[(1, [200, 100, 50, 0])]);
    let grf_path = make_grf(
        &dir,
        &[
            ("data\\sprite\\foo\\bar.spr", &two_image_spr()),
            ("data\\palette\\x.pal", &pal),
        ],
    );
    let out = dir.path("out");
    let result = export(&grf_path, &out, &["--png", "--pal", "data/palette/x.pal"]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    let frame = image::open(out.join("data/sprite/foo/bar/000.png"))
        .unwrap()
        .to_rgba8();
    assert_eq!(frame.get_pixel(0, 0).0, [200, 100, 50, 255]);
}

#[test]
fn export_corrupt_spr_reports_and_continues() {
    let dir = Scratch::new();
    let grf_path = make_grf(
        &dir,
        &[
            ("data\\sprite\\bad.spr", b"SP\x01\x01\x01\x00\x05"),
            ("data\\texture\\a.bmp", b"bmp-bytes"),
        ],
    );
    let out = dir.path("out");
    let result = export(&grf_path, &out, &["--png"]);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(
        std::fs::read(out.join("data/sprite/bad.spr")).unwrap(),
        b"SP\x01\x01\x01\x00\x05"
    );
    assert_eq!(
        std::fs::read(out.join("data/texture/a.bmp")).unwrap(),
        b"bmp-bytes"
    );
    let rows = manifest_rows(&out);
    assert!(
        status_of(&rows, "data/sprite/bad.spr")
            .iter()
            .any(|s| s.starts_with("error:"))
    );
    assert_eq!(status_of(&rows, "data/texture/a.bmp"), ["written"]);
}

#[test]
fn cli_unpack_case_insensitive() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, &[("data\\foo.txt", b"hello")]);
    let target = dir.path("picked.txt");
    let result = run(&[
        Path::new("unpack"),
        &grf_path,
        Path::new("DATA/foo.TXT"),
        Path::new("--out"),
        &target,
    ]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    assert_eq!(std::fs::read(&target).unwrap(), b"hello");
}

#[test]
fn cli_unpack_missing_exit_2() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, &[("data\\foo.txt", b"hello")]);
    let target = dir.path("nope.txt");
    let result = run(&[
        Path::new("unpack"),
        &grf_path,
        Path::new("data/none.txt"),
        Path::new("--out"),
        &target,
    ]);
    assert_eq!(result.status.code(), Some(2));
    assert!(stderr(&result).contains("missing: data/none.txt"));
    assert!(!target.exists());
}

#[test]
fn cli_list_preset_texture() {
    let dir = Scratch::new();
    let grf_path = make_grf(
        &dir,
        &[
            ("data\\texture\\b.bmp", b"22"),
            ("data\\texture\\a.tga", b"1"),
            ("data\\wav\\c.wav", b"333"),
            ("data\\texture\\readme.txt", b"4444"),
        ],
    );
    let result = run(&[
        Path::new("list"),
        &grf_path,
        Path::new("--preset"),
        Path::new("texture"),
    ]);
    assert_eq!(result.status.code(), Some(0), "{}", stderr(&result));
    let stdout = String::from_utf8_lossy(&result.stdout).into_owned();
    assert_eq!(stdout, "1\tdata/texture/a.tga\n2\tdata/texture/b.bmp\n");
    assert!(stderr(&result).contains("2 files"));
}

#[test]
fn cli_bad_input_exit_1() {
    let dir = Scratch::new();
    let garbage = dir.path("garbage.grf");
    std::fs::write(&garbage, b"this is not a grf").unwrap();
    let good_dir = Scratch::new();
    let good = make_grf(&good_dir, &[("data\\a.txt", b"a")]);
    let good_str = good.to_str().unwrap();
    let missing = dir.path("missing.grf");
    let missing_str = missing.to_str().unwrap();
    let cases: Vec<Vec<&str>> = vec![
        vec![],
        vec!["frobnicate"],
        vec!["list"],
        vec!["list", missing_str],
        vec!["list", garbage.to_str().unwrap()],
        vec!["list", good_str, "--bogus"],
        vec!["list", good_str, "--preset", "nope"],
        vec!["export", good_str],
        vec!["unpack", good_str],
    ];
    for args in cases {
        let result = run_str(&args);
        assert_eq!(
            result.status.code(),
            Some(1),
            "{args:?}: {}",
            stderr(&result)
        );
        assert!(!stderr(&result).contains("panicked"), "{args:?}");
    }
}

#[test]
fn export_unsafe_entry_skipped_and_fails() {
    let dir = Scratch::new();
    let grf_path = make_grf(
        &dir,
        &[
            ("..\\evil.txt", b"evil"),
            ("data\\a\\..\\..\\evil2.txt", b"evil"),
            ("data\\ok.txt", b"fine"),
        ],
    );
    let out = dir.path("nest/out");
    let result = export(&grf_path, &out, &[]);
    assert_eq!(result.status.code(), Some(1), "{}", stderr(&result));

    assert_eq!(std::fs::read(out.join("data/ok.txt")).unwrap(), b"fine");
    assert!(!dir.path("nest/evil.txt").exists());
    assert!(!dir.path("nest/evil2.txt").exists());
    assert!(!dir.path("evil.txt").exists());
    let rows = manifest_rows(&out);
    assert_eq!(status_of(&rows, "../evil.txt"), ["error:unsafe-path"]);
    assert_eq!(status_of(&rows, "data/ok.txt"), ["written"]);
    assert!(stderr(&result).contains("errors 2"));
}

#[test]
fn cli_unpack_unsafe_path_exit_1() {
    let dir = Scratch::new();
    let grf_path = make_grf(&dir, &[("..\\evil.txt", b"evil")]);
    let cwd = dir.path("cwd");
    std::fs::create_dir_all(&cwd).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_grf-export"))
        .current_dir(&cwd)
        .args(["unpack"])
        .arg(&grf_path)
        .arg("..\\evil.txt")
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{}", stderr(&result));
    assert!(!dir.path("evil.txt").exists());
}
