//! RO QA adversarial tests for PL-22 grf-build (post-merge review of PL-19)
//! and for the PL-29 resource-name table rewrite.

use std::io::Write;
use std::path::{Path, PathBuf};

use ragnarok_asset_names::normalize;
use ragnarok_formats::grf::GrfArchive;
use ragnarok_game::data_table::item_resource_table::ItemResourceTable;
use ragnarok_tools::grf_build::{self, BuildError, Options};

/// Writes a GRF 0x200 the way the original tools do: names stored exactly as
/// given (EUC-KR, any case, any separator), in the order given.
fn write_raw_grf_flags(path: &Path, files: &[(&str, &[u8], u8)]) {
    use flate2::Compression;
    use flate2::write::ZlibEncoder;

    const HEADER: usize = 46;
    let zlib = |data: &[u8]| {
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    };

    let mut body = Vec::new();
    let mut table = Vec::new();
    for (name, data, flags) in files {
        let compressed = zlib(data);
        let (encoded, _, _) = encoding_rs::EUC_KR.encode(name);
        table.extend_from_slice(&encoded);
        table.push(0);
        table.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        table.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        table.extend_from_slice(&(data.len() as u32).to_le_bytes());
        table.push(*flags);
        table.extend_from_slice(&(body.len() as u32).to_le_bytes());
        body.extend_from_slice(&compressed);
    }
    let table_compressed = zlib(&table);

    let mut header = [0u8; HEADER];
    header[..16].copy_from_slice(b"Master of Magic\0");
    header[30..34].copy_from_slice(&(body.len() as u32).to_le_bytes());
    header[38..42].copy_from_slice(&((files.len() + 7) as u32).to_le_bytes());
    header[42..46].copy_from_slice(&0x200u32.to_le_bytes());

    let mut out = Vec::new();
    out.extend_from_slice(&header);
    out.extend_from_slice(&body);
    out.extend_from_slice(&(table_compressed.len() as u32).to_le_bytes());
    out.extend_from_slice(&(table.len() as u32).to_le_bytes());
    out.extend_from_slice(&table_compressed);
    std::fs::write(path, out).unwrap();
}

/// A scratch directory removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("grf_build_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn path(&self, file: &str) -> PathBuf {
        self.0.join(file)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn options(sources: &[&Path], out: &Path) -> Options {
    Options {
        sources: sources.iter().map(|p| p.to_path_buf()).collect(),
        out: out.to_path_buf(),
        all: true,
        server: None,
        keep: Vec::new(),
        manifest: None,
        allow_collisions: false,
    }
}

/// AC 11 says a collision is two *different* original names. The same name
/// stored twice (an appended patch) is not a rename collision and must not
/// make grf-build exit 2.
#[test]
fn qa_same_original_name_twice_is_not_a_collision() {
    let dir = Scratch::new("qa_dup_same");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf_flags(
        &source,
        &[("data\\a.txt", b"old", 0x01), ("data\\a.txt", b"new", 0x01)],
    );

    let grf = GrfArchive::open(&source).unwrap();
    assert!(
        grf.name_collisions().is_empty(),
        "identical names reported as collision: {:?}",
        grf.name_collisions()
    );
    let result = grf_build::build(&options(&[&source], &out));
    assert!(result.is_ok(), "{result:?}");
}

/// Before PL-22 a duplicated name resolved to the *last* entry of the table
/// (HashMap::insert). PL-22 silently switched it to the first one.
#[test]
fn qa_same_original_name_twice_keeps_pre_pl22_winner() {
    let dir = Scratch::new("qa_dup_winner");
    let source = dir.path("old.grf");
    write_raw_grf_flags(
        &source,
        &[("data\\a.txt", b"old", 0x01), ("data\\a.txt", b"new", 0x01)],
    );
    let grf = GrfArchive::open(&source).unwrap();
    assert_eq!(grf.read_file("data/a.txt").unwrap(), b"new");
}

/// A GRF table can hold directory entries (no FILE flag 0x01, size 0).
/// grf-build must skip them instead of failing the whole build.
#[test]
fn qa_directory_entry_does_not_fail_the_build() {
    let dir = Scratch::new("qa_dir_entry");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf_flags(
        &source,
        &[
            ("data\\sprite\\몬스터", b"", 0x00),
            ("data\\sprite\\몬스터\\poring.spr", b"spr", 0x01),
        ],
    );
    let result = grf_build::build(&options(&[&source], &out));
    assert!(result.is_ok(), "{result:?}");
    let built = GrfArchive::open(&out).unwrap();
    assert_eq!(
        built
            .read_file(&normalize("data/sprite/몬스터/poring.spr"))
            .unwrap(),
        b"spr"
    );
}

/// Romanization is lossy (닥 and 닭 both give `dak`): two real names that
/// romanize alike must be reported, never merged silently.
#[test]
fn qa_romanization_ambiguity_is_reported_as_collision() {
    assert_eq!(normalize("닥"), normalize("닭"), "precondition");
    let dir = Scratch::new("qa_roman");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf_flags(
        &source,
        &[("data\\닥.bmp", b"1", 0x01), ("data\\닭.bmp", b"2", 0x01)],
    );
    let err = grf_build::build(&options(&[&source], &out)).unwrap_err();
    assert!(
        matches!(err, BuildError::Collisions(ref l) if l.len() == 1),
        "{err:?}"
    );
    assert!(!out.exists());
}

#[allow(dead_code)]
fn _unused(_: PathBuf) {}

fn euc_kr(text: &str) -> Vec<u8> {
    let (bytes, _, had_errors) = encoding_rs::EUC_KR.encode(text);
    assert!(!had_errors, "{text}");
    bytes.into_owned()
}

/// PL-29: what matters to the client is not the table text but that the
/// resource a row names still opens. Goes through the client's own loader and
/// path builder, with the Korean names only in the source archive.
#[test]
fn qa_tables_rewritten_item_row_still_opens_its_icon() {
    let dir = Scratch::new("qa_tables_icon");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf_flags(
        &source,
        &[
            (
                "data\\idnum2itemresnametable.txt",
                &euc_kr("501#빨간포션#\r\n"),
                0x01,
            ),
            (
                "data\\texture\\유저인터페이스\\item\\빨간포션.bmp",
                b"icon",
                0x01,
            ),
        ],
    );

    grf_build::build(&options(&[&source], &out)).unwrap();

    let built = GrfArchive::open(&out).unwrap();
    let table = ItemResourceTable::load(&built);
    let icon = table.item_icon_path(501).expect("row 501 parsed");
    assert!(icon.is_ascii(), "{icon}");
    assert_eq!(built.read_file(&icon).unwrap(), b"icon");
}

/// PL-29 AC 2 end to end: after both columns are rewritten, a request for the
/// original Korean path still follows the alias to the target's bytes.
#[test]
fn qa_tables_rewritten_alias_still_resolves_the_korean_request() {
    let dir = Scratch::new("qa_tables_alias");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf_flags(
        &source,
        &[
            (
                "data\\resnametable.txt",
                &euc_kr("유저인터페이스\\map\\초보자.bmp#유저인터페이스\\map\\프론테라.bmp#\r\n"),
                0x01,
            ),
            (
                "data\\texture\\유저인터페이스\\map\\프론테라.bmp",
                b"prontera",
                0x01,
            ),
        ],
    );

    grf_build::build(&options(&[&source], &out)).unwrap();

    let built = GrfArchive::open(&out).unwrap();
    let table = built.read_file("data/resnametable.txt").unwrap();
    assert!(table.is_ascii(), "{table:?}");
    assert_eq!(
        built
            .read_file("data\\texture\\유저인터페이스\\map\\초보자.bmp")
            .unwrap(),
        b"prontera"
    );
}

/// Old Mac line endings: every row is still found and the `\r`s are kept.
#[test]
fn qa_tables_cr_only_line_endings_rewrite_every_row() {
    let dir = Scratch::new("qa_tables_cr");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    let table = euc_kr("501#빨간포션#\r502#하얀포션#\r");
    write_raw_grf_flags(&source, &[("data\\num2itemresnametable.txt", &table, 0x01)]);

    let summary = grf_build::build(&options(&[&source], &out)).unwrap();

    let built = GrfArchive::open(&out)
        .unwrap()
        .read_file("data/num2itemresnametable.txt")
        .unwrap();
    let expected = format!(
        "501#{}#\r502#{}#\r",
        normalize("빨간포션"),
        normalize("하얀포션")
    );
    assert_eq!(String::from_utf8_lossy(&built), expected);
    assert_eq!((summary.tables, summary.table_rows), (1, 2));
}

/// Running grf-build again on its own output must be a no-op for the tables:
/// a second pass that changed them again would mean `rename` is not stable.
#[test]
fn qa_tables_rebuilding_an_english_archive_changes_nothing() {
    let dir = Scratch::new("qa_tables_twice");
    let source = dir.path("old.grf");
    let first = dir.path("first.grf");
    let second = dir.path("second.grf");
    let files: Vec<(&str, Vec<u8>)> = vec![
        (
            "data\\idnum2itemresnametable.txt",
            euc_kr("// 아이템\r\n501#빨간포션#\r\n502#주홍 포션#\r\n"),
        ),
        (
            "data\\resnametable.txt",
            euc_kr("유저인터페이스\\Map\\초보자.BMP#유저인터페이스\\map\\프론테라.bmp#\n"),
        ),
        (
            "data\\mp3nametable.txt",
            euc_kr("prontera.rsw#bgm\\\\브금 01.mp3#\n"),
        ),
    ];
    let raw: Vec<(&str, &[u8], u8)> = files
        .iter()
        .map(|(name, data)| (*name, data.as_slice(), 0x01))
        .collect();
    write_raw_grf_flags(&source, &raw);

    let once = grf_build::build(&options(&[&source], &first)).unwrap();
    let twice = grf_build::build(&options(&[&first], &second)).unwrap();

    assert_eq!((once.tables, once.table_rows), (3, 4));
    assert_eq!((twice.tables, twice.table_rows), (0, 0));
    let a = GrfArchive::open(&first).unwrap();
    let b = GrfArchive::open(&second).unwrap();
    for name in [
        "data/idnum2itemresnametable.txt",
        "data/resnametable.txt",
        "data/mp3nametable.txt",
    ] {
        assert_eq!(
            a.read_file(name).unwrap(),
            b.read_file(name).unwrap(),
            "{name}"
        );
    }
}
