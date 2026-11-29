//! `grf-build` end to end: library function and the binary's exit codes.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use ragnarok_asset_names::{normalize, rename};
use ragnarok_formats::grf::GrfArchive;
use ragnarok_formats::lua_table::parse_item_res_table;
use ragnarok_formats::res_name_table::ResNameTable;
use ragnarok_game::sound::bgm_table::parse_mp3_name_table;
use ragnarok_tools::grf_build::{self, BuildError, Options, Summary, Tables};

/// Writes a GRF 0x200 the way the original tools do: names stored exactly as
/// given (EUC-KR, any case, any separator), in the order given.
fn write_raw_grf(path: &Path, files: &[(&str, &[u8])]) {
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
    for (name, data) in files {
        let compressed = zlib(data);
        let (encoded, _, _) = encoding_rs::EUC_KR.encode(name);
        table.extend_from_slice(&encoded);
        table.push(0);
        table.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        table.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        table.extend_from_slice(&(data.len() as u32).to_le_bytes());
        table.push(0x01);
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

fn file_hash(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_grf-build"))
}

const THREE: &[(&str, &[u8])] = &[
    ("data\\sprite\\몬스터\\Poring.SPR", b"spr-bytes"),
    ("data\\texture\\유저인터페이스\\A.BMP", b"bmp-bytes"),
    ("data/wav/_effect.wav", b"wav-bytes"),
];

#[test]
fn all_copies_every_entry_under_its_english_name() {
    let dir = Scratch::new("all");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, THREE);

    let summary = grf_build::build(&options(&[&source], &out)).unwrap();

    assert_eq!(summary.files, 3);
    assert_eq!(summary.dropped, 0);
    assert_eq!(summary.collisions, 0);
    assert!(summary.out_bytes > 0 && summary.source_bytes > 0);

    let built = GrfArchive::open(&out).unwrap();
    assert_eq!(built.file_count(), 3);
    assert!(built.entry_names().all(|n| n.is_ascii()));
    for (original, data) in THREE {
        let english = rename(original);
        assert!(built.entry_names().any(|n| n == english), "{english}");
        assert_eq!(&built.read_file(&english).unwrap(), data, "{original}");
        assert_eq!(&built.read_file(original).unwrap(), data, "{original}");
    }
}

#[test]
fn manifest_lists_original_and_new_sorted_by_new() {
    let dir = Scratch::new("manifest");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, THREE);

    let summary = grf_build::build(&options(&[&source], &out)).unwrap();

    assert_eq!(summary.manifest, dir.path("data.grf.manifest.tsv"));
    let text = std::fs::read_to_string(&summary.manifest).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");

    let mut expected: Vec<(String, String)> = THREE
        .iter()
        .map(|(original, _)| (normalize(original), original.to_string()))
        .collect();
    expected.sort();
    for (line, (new, original)) in lines.iter().zip(&expected) {
        assert_eq!(*line, format!("{original}\t{new}"));
    }
}

#[test]
fn manifest_path_can_be_chosen() {
    let dir = Scratch::new("manifest_path");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    let manifest = dir.path("names.tsv");
    write_raw_grf(&source, THREE);

    let mut opts = options(&[&source], &out);
    opts.manifest = Some(manifest.clone());
    let summary = grf_build::build(&opts).unwrap();

    assert_eq!(summary.manifest, manifest);
    assert!(manifest.is_file());
    assert!(!dir.path("data.grf.manifest.tsv").exists());
}

#[test]
fn default_manifest_path_appends_to_the_file_name() {
    assert_eq!(
        grf_build::default_manifest_path(Path::new("out/data.grf")),
        PathBuf::from("out/data.grf.manifest.tsv")
    );
    assert_eq!(
        grf_build::default_manifest_path(Path::new("data")),
        PathBuf::from("data.manifest.tsv")
    );
}

#[test]
fn source_is_never_modified() {
    let dir = Scratch::new("readonly_source");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, THREE);
    let before = file_hash(&source);

    grf_build::build(&options(&[&source], &out)).unwrap();

    assert_eq!(file_hash(&source), before);
}

#[test]
fn collision_fails_and_writes_nothing() {
    let dir = Scratch::new("collision");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, &[("a/X.spr", b"first"), ("a/x.spr", b"second")]);

    let err = grf_build::build(&options(&[&source], &out)).unwrap_err();

    match err {
        BuildError::Collisions(list) => assert_eq!(
            list,
            vec![(
                "a/x.spr".to_string(),
                "a/X.spr".to_string(),
                "a/x.spr".to_string()
            )]
        ),
        other => panic!("expected collisions, got {other:?}"),
    }
    assert!(!out.exists());
    assert!(!dir.path("data.grf.manifest.tsv").exists());
}

#[test]
fn collision_between_overlay_entries_also_fails() {
    let dir = Scratch::new("collision_layer");
    let primary = dir.path("p.grf");
    let overlay = dir.path("o.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&primary, &[("data/ok.txt", b"1")]);
    write_raw_grf(&overlay, &[("data/D.txt", b"2"), ("data/d.txt", b"3")]);

    let err = grf_build::build(&options(&[&primary, &overlay], &out)).unwrap_err();

    assert!(
        matches!(err, BuildError::Collisions(ref l) if l.len() == 1),
        "{err:?}"
    );
    assert!(!out.exists());
}

#[test]
fn allow_collisions_keeps_the_first_entry() {
    let dir = Scratch::new("allow_collision");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, &[("a/X.spr", b"first"), ("a/x.spr", b"second")]);

    let mut opts = options(&[&source], &out);
    opts.allow_collisions = true;
    let summary = grf_build::build(&opts).unwrap();

    assert_eq!(summary.files, 1);
    assert_eq!(summary.collisions, 1);
    let built = GrfArchive::open(&out).unwrap();
    assert_eq!(built.read_file("a/x.spr").unwrap(), b"first");
}

#[test]
fn out_equal_to_a_source_is_refused_and_the_source_is_untouched() {
    let dir = Scratch::new("same_path");
    let source = dir.path("old.grf");
    write_raw_grf(&source, THREE);
    let before = file_hash(&source);

    let err = grf_build::build(&options(&[&source], &source)).unwrap_err();

    assert!(matches!(err, BuildError::Failed(_)), "{err:?}");
    assert_eq!(file_hash(&source), before);
}

#[test]
fn out_that_reaches_a_source_through_dots_is_refused() {
    let dir = Scratch::new("same_path_dots");
    let source = dir.path("old.grf");
    write_raw_grf(&source, THREE);
    let before = file_hash(&source);
    let sneaky = dir.path("sub/../old.grf");
    std::fs::create_dir_all(dir.path("sub")).unwrap();

    let err = grf_build::build(&options(&[&source], &sneaky)).unwrap_err();

    assert!(matches!(err, BuildError::Failed(_)), "{err:?}");
    assert_eq!(file_hash(&source), before);
}

#[test]
fn existing_out_file_is_not_overwritten() {
    let dir = Scratch::new("existing_out");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, THREE);
    std::fs::write(&out, b"precious").unwrap();

    let err = grf_build::build(&options(&[&source], &out)).unwrap_err();

    assert!(matches!(err, BuildError::Failed(_)), "{err:?}");
    assert_eq!(std::fs::read(&out).unwrap(), b"precious");
}

#[test]
fn missing_or_corrupt_source_fails_without_output() {
    let dir = Scratch::new("bad_source");
    let out = dir.path("data.grf");

    let err = grf_build::build(&options(&[&dir.path("nope.grf")], &out)).unwrap_err();
    assert!(matches!(err, BuildError::Failed(_)), "{err:?}");

    let junk = dir.path("junk.grf");
    std::fs::write(&junk, b"not a grf at all").unwrap();
    let err = grf_build::build(&options(&[&junk], &out)).unwrap_err();
    assert!(matches!(err, BuildError::Failed(_)), "{err:?}");

    assert!(!out.exists());
}

#[test]
fn corrupt_overlay_is_an_error_not_a_silent_skip() {
    // `open_layered` only logs an overlay it cannot open; a build that quietly
    // lacked a source would produce an incomplete data.grf.
    let dir = Scratch::new("bad_overlay");
    let primary = dir.path("p.grf");
    let junk = dir.path("junk.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&primary, THREE);
    std::fs::write(&junk, b"not a grf at all").unwrap();

    let err = grf_build::build(&options(&[&primary, &junk], &out)).unwrap_err();

    assert!(matches!(err, BuildError::Failed(_)), "{err:?}");
    assert!(!out.exists());
}

#[test]
fn no_sources_is_an_error() {
    let dir = Scratch::new("no_sources");
    let err = grf_build::build(&options(&[], &dir.path("data.grf"))).unwrap_err();
    assert!(matches!(err, BuildError::Failed(_)), "{err:?}");
}

#[test]
fn empty_source_builds_an_empty_archive() {
    let dir = Scratch::new("empty");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, &[]);

    let summary = grf_build::build(&options(&[&source], &out)).unwrap();

    assert_eq!(summary.files, 0);
    assert_eq!(GrfArchive::open(&out).unwrap().file_count(), 0);
    assert_eq!(std::fs::read_to_string(&summary.manifest).unwrap(), "");
}

#[test]
fn layered_sources_use_the_first_archive_for_shared_names() {
    let dir = Scratch::new("layers");
    let primary = dir.path("p.grf");
    let overlay = dir.path("o.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&primary, &[("data/shared.txt", b"primary")]);
    write_raw_grf(
        &overlay,
        &[("data/shared.txt", b"overlay"), ("data/only.txt", b"only")],
    );

    let summary = grf_build::build(&options(&[&primary, &overlay], &out)).unwrap();

    assert_eq!(summary.files, 2);
    let built = GrfArchive::open(&out).unwrap();
    assert_eq!(built.read_file("data/shared.txt").unwrap(), b"primary");
    assert_eq!(built.read_file("data/only.txt").unwrap(), b"only");
}

#[test]
fn default_mode_drops_unreferenced_textures_and_keep_protects_them() {
    let dir = Scratch::new("prune");
    let source = dir.path("old.grf");
    let cursors = ragnarok_resources::sprite::CURSORS_SPR;
    let animation = ragnarok_resources::sprite::CURSORS_ACT;
    write_raw_grf(
        &source,
        &[
            (cursors, b"spr"),
            (animation, b"act"),
            ("data/texture/nobody_wants_me.bmp", b"bmp"),
            ("data/texture/kept_by_flag.bmp", b"bmp"),
        ],
    );

    let mut opts = options(&[&source], &dir.path("pruned.grf"));
    opts.all = false;
    opts.keep = vec![normalize("data/texture/kept_by_flag")];
    let summary = grf_build::build(&opts).unwrap();

    assert_eq!(summary.dropped, 1);
    assert_eq!(summary.files, 3);
    let built = GrfArchive::open(&dir.path("pruned.grf")).unwrap();
    assert!(built.file_exists(cursors));
    assert!(built.file_exists(animation));
    assert!(built.file_exists("data/texture/kept_by_flag.bmp"));
    assert!(!built.file_exists("data/texture/nobody_wants_me.bmp"));

    let mut opts = options(&[&source], &dir.path("everything.grf"));
    opts.all = true;
    let summary = grf_build::build(&opts).unwrap();
    assert_eq!(summary.files, 4);
}

#[test]
fn ui_artwork_with_a_korean_source_name_is_kept_by_default() {
    // Interface art cannot be enumerated, so the default mode must not drop it
    // even though its name is English once normalized (and no registry entry
    // names this file, so only the category keeps it).
    let dir = Scratch::new("ui_kept");
    let source = dir.path("old.grf");
    write_raw_grf(
        &source,
        &[("data\\texture\\유저인터페이스\\zz_unlisted_art.bmp", b"ui")],
    );

    let mut opts = options(&[&source], &dir.path("out.grf"));
    opts.all = false;
    let summary = grf_build::build(&opts).unwrap();

    assert_eq!(summary.files, 1);
    assert_eq!(summary.dropped, 0);
}

#[test]
fn binary_builds_and_reports_a_summary() {
    let dir = Scratch::new("bin_ok");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, THREE);

    let result = bin()
        .arg(&source)
        .arg("--out")
        .arg(&out)
        .arg("--all")
        .output()
        .unwrap();

    assert!(result.status.success(), "{result:?}");
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(stdout.contains("3 files"), "{stdout}");
    assert_eq!(GrfArchive::open(&out).unwrap().file_count(), 3);
}

#[test]
fn binary_exits_2_on_collision_and_writes_nothing() {
    let dir = Scratch::new("bin_collision");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, &[("a/X.spr", b"1"), ("a/x.spr", b"2")]);

    let result = bin()
        .arg(&source)
        .arg("--out")
        .arg(&out)
        .arg("--all")
        .output()
        .unwrap();

    assert_eq!(result.status.code(), Some(2), "{result:?}");
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(
        stderr.contains("a/X.spr") && stderr.contains("a/x.spr"),
        "{stderr}"
    );
    assert!(!out.exists());
    assert!(!dir.path("data.grf.manifest.tsv").exists());

    let allowed = bin()
        .arg(&source)
        .arg("--out")
        .arg(&out)
        .arg("--all")
        .arg("--allow-collisions")
        .output()
        .unwrap();
    assert!(allowed.status.success(), "{allowed:?}");
}

#[test]
fn binary_exits_1_when_out_is_a_source() {
    let dir = Scratch::new("bin_same");
    let source = dir.path("old.grf");
    write_raw_grf(&source, THREE);
    let before = file_hash(&source);

    let result = bin()
        .arg(&source)
        .arg("--out")
        .arg(&source)
        .arg("--all")
        .output()
        .unwrap();

    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert_eq!(file_hash(&source), before);
}

#[test]
fn binary_exits_64_on_usage_errors() {
    let dir = Scratch::new("bin_usage");
    let source = dir.path("old.grf");
    write_raw_grf(&source, THREE);

    for args in [
        vec![],
        vec!["--out".to_string(), "x.grf".to_string()],
        vec![source.to_string_lossy().into_owned()],
        vec![source.to_string_lossy().into_owned(), "--out".to_string()],
        vec![
            source.to_string_lossy().into_owned(),
            "--out".to_string(),
            "x.grf".to_string(),
            "--bogus".to_string(),
        ],
    ] {
        let result = bin().args(&args).output().unwrap();
        assert_eq!(result.status.code(), Some(64), "{args:?}: {result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains("usage:"),
            "{args:?}"
        );
    }
}

#[test]
fn a_name_stored_twice_builds_one_entry_with_the_last_data() {
    let dir = Scratch::new("dup_same_name");
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, &[("data\\a.txt", b"old"), ("data\\a.txt", b"new")]);

    let summary = grf_build::build(&options(&[&source], &out)).unwrap();

    assert_eq!(summary.files, 1);
    assert_eq!(summary.collisions, 0);
    let built = GrfArchive::open(&out).unwrap();
    assert_eq!(built.file_count(), 1);
    assert_eq!(built.read_file("data/a.txt").unwrap(), b"new");
    let manifest = std::fs::read_to_string(&summary.manifest).unwrap();
    assert_eq!(manifest.lines().count(), 1, "{manifest}");
}

#[test]
fn binary_help_prints_usage_to_stdout_and_exits_0() {
    for flag in ["--help", "-h"] {
        let result = bin().arg(flag).output().unwrap();
        assert_eq!(result.status.code(), Some(0), "{flag}: {result:?}");
        assert!(
            String::from_utf8_lossy(&result.stdout).contains("usage: grf-build"),
            "{flag}: {result:?}"
        );
        assert!(result.stderr.is_empty(), "{flag}: {result:?}");
    }
}

fn euc_kr(text: &str) -> Vec<u8> {
    let (bytes, _, had_errors) = encoding_rs::EUC_KR.encode(text);
    assert!(!had_errors, "{text}");
    bytes.into_owned()
}

/// Builds a one-source archive holding `files` and returns what each of them
/// became.
fn build_tables(name: &str, files: &[(&str, &[u8])], tables: Tables) -> (Vec<Vec<u8>>, Summary) {
    let dir = Scratch::new(name);
    let source = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&source, files);

    let summary = grf_build::build_with(&options(&[&source], &out), tables).unwrap();

    let built = GrfArchive::open(&out).unwrap();
    let contents = files
        .iter()
        .map(|(file, _)| built.read_file(file).unwrap())
        .collect();
    (contents, summary)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn korean_compat_item_table_names_are_rewritten_to_english() {
    let source = euc_kr("// item resources\r\n501#빨간포션#\r\n");
    let dir = Scratch::new("tables_item");
    let grf = dir.path("old.grf");
    let out = dir.path("data.grf");
    write_raw_grf(&grf, &[("data\\idnum2itemresnametable.txt", &source)]);

    // `build` is the default: tables are rewritten without asking.
    let summary = grf_build::build(&options(&[&grf], &out)).unwrap();

    let built = GrfArchive::open(&out).unwrap();
    let rewritten = built.read_file("data/idnum2itemresnametable.txt").unwrap();
    assert_eq!(
        text(&rewritten),
        format!("// item resources\r\n501#{}#\r\n", rename("빨간포션"))
    );
    assert!(rewritten.is_ascii());
    assert_eq!((summary.tables, summary.table_rows), (1, 1));
}

#[test]
fn korean_compat_every_id_table_parses_to_the_normalized_names() {
    let source = euc_kr("501#빨간포션#\n502#주홍 포션#\n1201#Knife#\n4001#포링카드#\n");
    let names = [
        "data/idnum2itemresnametable.txt",
        "data/num2itemresnametable.txt",
        "data/num2cardillustnametable.txt",
    ];
    let files: Vec<(&str, &[u8])> = names.iter().map(|n| (*n, source.as_slice())).collect();

    let (built, summary) = build_tables("tables_ids", &files, Tables::Rewrite);

    let expected: std::collections::HashMap<u16, String> = parse_item_res_table(&source)
        .into_iter()
        .map(|(id, name)| (id, normalize(&name)))
        .collect();
    assert_eq!(expected.len(), 4);
    for (name, bytes) in names.iter().zip(&built) {
        assert!(bytes.is_ascii(), "{name}");
        assert_eq!(parse_item_res_table(bytes), expected, "{name}");
    }
    assert_eq!((summary.tables, summary.table_rows), (3, 12));
}

#[test]
fn korean_compat_resnametable_rewrites_both_columns() {
    let source = euc_kr("유저인터페이스\\map\\초보자.bmp#유저인터페이스\\map\\프론테라.bmp#\r\n");

    let (built, summary) = build_tables(
        "tables_res",
        &[("data/resnametable.txt", &source)],
        Tables::Rewrite,
    );

    let from = rename("유저인터페이스\\map\\초보자.bmp");
    let to = rename("유저인터페이스\\map\\프론테라.bmp");
    assert_eq!(text(&built[0]), format!("{from}#{to}#\r\n"));
    assert!(built[0].is_ascii());
    assert_eq!(
        ResNameTable::parse(&built[0]).resolve(&format!("data/texture/{from}")),
        Some(format!("data/texture/{to}"))
    );
    assert_eq!((summary.tables, summary.table_rows), (1, 1));
}

#[test]
fn korean_compat_mp3_table_rewrites_only_the_track_column() {
    // The shipped file writes a doubled backslash; some lines pad the value.
    let source = euc_kr(
        "// bgm\n\
         Prontera.rsw#bgm\\\\브금.mp3#\n\
         geffen.rsw# BGM\\05.mp3 #\n",
    );

    let (built, summary) = build_tables(
        "tables_mp3",
        &[("data/mp3nametable.txt", &source)],
        Tables::Rewrite,
    );

    assert_eq!(
        text(&built[0]),
        format!(
            "// bgm\nProntera.rsw#bgm//{}.mp3#\ngeffen.rsw# bgm/05.mp3 #\n",
            rename("브금")
        )
    );
    let parsed = parse_mp3_name_table(&text(&built[0]));
    assert_eq!(parsed["prontera.rsw"], normalize("브금.mp3"));
    assert_eq!(parsed["geffen.rsw"], "05.mp3");
    assert_eq!((summary.tables, summary.table_rows), (1, 2));
}

#[test]
fn korean_compat_lines_that_are_not_rows_are_kept_byte_for_byte() {
    let kept: &[&str] = &[
        "// 501#빨간포션#",
        "  // 빨간포션#주홍포션#",
        "",
        "   ",
        "501#빨간포션",
        "빨간포션",
        "abc#빨간포션#",
        "#빨간포션#",
        "502##",
    ];
    let mut source = Vec::new();
    for line in kept {
        source.extend(euc_kr(line));
        source.extend_from_slice(b"\r\n");
    }
    // Not CP949: renaming it would destroy the bytes.
    source.extend_from_slice(b"503#\xff\xff#\n");
    let mut expected = source.clone();
    // One real row, with a trailing remark and no newline at the end.
    source.extend(euc_kr("504#하얀포션# // 하얀"));
    expected.extend_from_slice(format!("504#{}#", rename("하얀포션")).as_bytes());
    expected.extend(euc_kr(" // 하얀"));

    let (built, summary) = build_tables(
        "tables_malformed",
        &[("data/idnum2itemresnametable.txt", &source)],
        Tables::Rewrite,
    );

    assert_eq!(built[0], expected);
    assert_eq!((summary.tables, summary.table_rows), (1, 1));
}

#[test]
fn korean_compat_incomplete_alias_and_bgm_rows_are_kept() {
    let alias = euc_kr("초보자.rsw#\n#초보자.rsw#\n초보자.rsw##\n초보자.rsw\n");
    let bgm = euc_kr("#bgm\\브금.mp3#\nprontera.rsw##\nprontera.rsw#bgm\\브금.mp3\n");

    let (built, summary) = build_tables(
        "tables_incomplete",
        &[
            ("data/resnametable.txt", &alias),
            ("data/mp3nametable.txt", &bgm),
        ],
        Tables::Rewrite,
    );

    assert_eq!(built, vec![alias, bgm]);
    assert_eq!((summary.tables, summary.table_rows), (0, 0));
}

#[test]
fn korean_compat_table_with_a_byte_order_mark_is_left_alone() {
    // The client decodes such a file as UTF-8; reading its columns as CP949
    // would turn the names into something else.
    let mut source = b"\xef\xbb\xbf".to_vec();
    source.extend_from_slice("// c\n501#빨간포션#\n".as_bytes());

    let (built, summary) = build_tables(
        "tables_bom",
        &[("data/idnum2itemresnametable.txt", &source)],
        Tables::Rewrite,
    );

    assert_eq!(built[0], source);
    assert_eq!((summary.tables, summary.table_rows), (0, 0));
}

#[test]
fn korean_compat_table_is_recognised_by_its_normalized_name() {
    let source = euc_kr("501#빨간포션#\n");

    let (built, summary) = build_tables(
        "tables_name_case",
        &[("DATA\\IdNum2ItemResNameTable.TXT", &source)],
        Tables::Rewrite,
    );

    assert_eq!(text(&built[0]), format!("501#{}#\n", rename("빨간포션")));
    assert_eq!(summary.tables, 1);
}

#[test]
fn korean_compat_display_tables_and_other_files_are_byte_for_byte() {
    let source = euc_kr("501#빨간포션#\n");
    let names = [
        "data/idnum2itemdisplaynametable.txt",
        "data/num2itemdisplaynametable.txt",
        "data/itemdisplaynametable.txt",
        "data/idnum2itemdesctable.txt",
        "data/msgstringtable.txt",
        "data/skillnametable.txt",
        "data/mapnametable.txt",
        "data/luafiles514/lua files/datainfo/accname.lub",
        "data/sub/idnum2itemresnametable.txt",
    ];
    let files: Vec<(&str, &[u8])> = names.iter().map(|n| (*n, source.as_slice())).collect();

    let (built, summary) = build_tables("tables_display", &files, Tables::Rewrite);

    for (name, bytes) in names.iter().zip(&built) {
        assert_eq!(bytes, &source, "{name}");
    }
    assert_eq!((summary.tables, summary.table_rows), (0, 0));
}

#[test]
fn korean_compat_keeping_the_tables_copies_them_byte_for_byte() {
    let ids = euc_kr("501#빨간포션#\r\n");
    let alias = euc_kr("초보자.rsw#프론테라.rsw#\r\n");

    let (built, summary) = build_tables(
        "tables_keep",
        &[
            ("data/idnum2itemresnametable.txt", &ids),
            ("data/resnametable.txt", &alias),
        ],
        Tables::Keep,
    );

    assert_eq!(built, vec![ids, alias]);
    assert_eq!((summary.tables, summary.table_rows), (0, 0));
}

#[test]
fn empty_and_already_english_tables_count_as_unchanged() {
    let (built, summary) = build_tables(
        "tables_unchanged",
        &[
            ("data/idnum2itemresnametable.txt", b""),
            ("data/num2itemresnametable.txt", b"501#red_potion#\r\n"),
            ("data/resnametable.txt", b"a.rsw#b.rsw#\n"),
        ],
        Tables::Rewrite,
    );

    assert_eq!(built[0], b"");
    assert_eq!(built[1], b"501#red_potion#\r\n");
    assert_eq!(built[2], b"a.rsw#b.rsw#\n");
    assert_eq!((summary.tables, summary.table_rows), (0, 0));
}

#[test]
fn korean_compat_binary_rewrites_tables_unless_keep_tables() {
    let dir = Scratch::new("bin_tables");
    let source = dir.path("old.grf");
    let table = euc_kr("501#빨간포션#\n502#주홍포션#\n");
    write_raw_grf(&source, &[("data/idnum2itemresnametable.txt", &table)]);

    let run = |out: &Path, extra: &[&str]| {
        let result = bin()
            .arg(&source)
            .arg("--out")
            .arg(out)
            .arg("--all")
            .args(extra)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        let stored = GrfArchive::open(out)
            .unwrap()
            .read_file("data/idnum2itemresnametable.txt")
            .unwrap();
        (stored, text(&result.stdout))
    };

    let (stored, stdout) = run(&dir.path("english.grf"), &[]);
    assert!(stored.is_ascii(), "{stored:?}");
    assert!(
        stdout.contains("name tables: 1 changed, 2 rows"),
        "{stdout}"
    );

    let (stored, stdout) = run(&dir.path("kept.grf"), &["--keep-tables"]);
    assert_eq!(stored, table);
    assert!(
        stdout.contains("name tables: 0 changed, 0 rows"),
        "{stdout}"
    );

    let help = bin().arg("--help").output().unwrap();
    assert!(text(&help.stdout).contains("--keep-tables"), "{help:?}");
}

/// `text` as UTF-16 with its byte order mark.
fn utf16(text: &str, unit_bytes: fn(u16) -> [u8; 2]) -> Vec<u8> {
    std::iter::once(0xfeff)
        .chain(text.encode_utf16())
        .flat_map(unit_bytes)
        .collect()
}

#[test]
fn korean_compat_utf16_tables_are_left_alone() {
    // The client's decoder follows a UTF-16 byte order mark, so such a table
    // reads fine as it is and must not be edited as bytes.
    let text = "PVP_N_1-1.rsw#KOKOTEWA.rsw#\r\nPVP_N_2-1.rsw#초보자.rsw#\r\n";
    for (name, source) in [
        ("tables_utf16le", utf16(text, u16::to_le_bytes)),
        ("tables_utf16be", utf16(text, u16::to_be_bytes)),
    ] {
        let (built, summary) =
            build_tables(name, &[("data/resnametable.txt", &source)], Tables::Rewrite);

        assert_eq!(built[0], source, "{name}");
        assert_eq!((summary.tables, summary.table_rows), (0, 0), "{name}");
        assert_eq!(
            ResNameTable::parse(&built[0]).resolve("data/pvp_n_1-1.rsw"),
            Some("data/kokotewa.rsw".to_string()),
            "{name}"
        );
    }
}

#[test]
fn column_starting_with_a_byte_order_mark_is_kept() {
    // Inside a CP949 table these bytes are not a mark: decoding the column on
    // its own must not switch it to Unicode.
    let source = b"501#\xff\xfeA\0#\n502#\xfe\xff\0A#\n503#\xef\xbb\xbfRed#\n";

    let (built, summary) = build_tables(
        "tables_column_bom",
        &[("data/idnum2itemresnametable.txt", source)],
        Tables::Rewrite,
    );

    assert_eq!(built[0], source);
    assert_eq!((summary.tables, summary.table_rows), (0, 0));
}
