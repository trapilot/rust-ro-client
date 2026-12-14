//! Lists, unpacks and bulk-exports the contents of a client GRF.

use ragnarok_formats::grf::GrfArchive;
use ragnarok_tools::grf_export::{self, ExportOptions, Filter, UnpackError};
use std::path::PathBuf;

const USAGE: &str = "\
usage:
  grf-export list   <archive.grf> [--prefix P]... [--ext E]... [--preset NAME]...
  grf-export unpack <archive.grf> <virtual-path> [--out FILE]
  grf-export export <archive.grf> <out-dir> [--preset NAME]... [--prefix P]... [--ext E]...
                    [--png] [--pal <virtual-path.pal>] [--force] [--dry-run]
                    [--manifest FILE]

  --preset NAME   asset group: sprite texture model map palette audio ui table
  --prefix P      virtual path prefix (case-insensitive, `/` or `\\`)
  --ext E         file extension (case-insensitive)
  --png           also write every .spr frame as <path without .spr>/<idx>.png
  --pal PATH      palette inside the archive that overrides the .spr palette
  --force         overwrite files that already exist (default: skip them)
  --dry-run       print the plan, write nothing

exit codes: 0 ok, 1 error, 2 `unpack` path not in the archive.
";

#[derive(Default)]
struct Selection {
    presets: Vec<String>,
    prefixes: Vec<String>,
    exts: Vec<String>,
}

impl Selection {
    fn filter(&self) -> Result<Filter, String> {
        let presets: Vec<&str> = self.presets.iter().map(String::as_str).collect();
        let prefixes: Vec<&str> = self.prefixes.iter().map(String::as_str).collect();
        let exts: Vec<&str> = self.exts.iter().map(String::as_str).collect();
        Filter::new(&presets, &prefixes, &exts)
    }
}

enum Command {
    List {
        archive: PathBuf,
        selection: Selection,
    },
    Unpack {
        archive: PathBuf,
        path: String,
        out: Option<PathBuf>,
    },
    Export {
        archive: PathBuf,
        out_dir: PathBuf,
        selection: Selection,
        png: bool,
        pal: Option<String>,
        force: bool,
        dry_run: bool,
        manifest: Option<PathBuf>,
    },
}

fn value(it: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    it.next()
        .ok_or_else(|| format!("{flag} needs a value\n\n{USAGE}"))
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut it = args.into_iter();
    let sub = it.next().ok_or_else(|| USAGE.to_string())?;
    if !matches!(sub.as_str(), "list" | "unpack" | "export") {
        return Err(format!("unknown command `{sub}`\n\n{USAGE}"));
    }
    let archive = PathBuf::from(it.next().ok_or_else(|| USAGE.to_string())?);
    let positional = match sub.as_str() {
        "unpack" | "export" => Some(it.next().ok_or_else(|| USAGE.to_string())?),
        _ => None,
    };

    let mut selection = Selection::default();
    let (mut png, mut force, mut dry_run) = (false, false, false);
    let (mut pal, mut manifest, mut out) = (None, None, None);
    while let Some(flag) = it.next() {
        match (sub.as_str(), flag.as_str()) {
            ("list" | "export", "--preset") => selection.presets.push(value(&mut it, &flag)?),
            ("list" | "export", "--prefix") => selection.prefixes.push(value(&mut it, &flag)?),
            ("list" | "export", "--ext") => selection.exts.push(value(&mut it, &flag)?),
            ("export", "--png") => png = true,
            ("export", "--force") => force = true,
            ("export", "--dry-run") => dry_run = true,
            ("export", "--pal") => pal = Some(value(&mut it, &flag)?),
            ("export", "--manifest") => manifest = Some(PathBuf::from(value(&mut it, &flag)?)),
            ("unpack", "--out") => out = Some(PathBuf::from(value(&mut it, &flag)?)),
            (_, other) => return Err(format!("unknown flag `{other}`\n\n{USAGE}")),
        }
    }

    Ok(match (sub.as_str(), positional) {
        ("list", _) => Command::List { archive, selection },
        ("unpack", Some(path)) => Command::Unpack { archive, path, out },
        (_, Some(out_dir)) => Command::Export {
            archive,
            out_dir: PathBuf::from(out_dir),
            selection,
            png,
            pal,
            force,
            dry_run,
            manifest,
        },
        _ => unreachable!("positional is set for unpack and export"),
    })
}

fn fail(msg: impl std::fmt::Display) -> ! {
    eprintln!("{msg}");
    std::process::exit(1);
}

fn open(path: &std::path::Path) -> GrfArchive {
    GrfArchive::open(path).unwrap_or_else(|e| fail(format!("cannot open {}: {e}", path.display())))
}

fn main() {
    let command = parse_args(std::env::args().skip(1)).unwrap_or_else(|msg| fail(msg));
    match command {
        Command::List { archive, selection } => {
            let filter = selection.filter().unwrap_or_else(|e| fail(e));
            let grf = open(&archive);
            let mut count = 0;
            for entry in grf_export::entries(&grf) {
                if filter.matches(&entry.path) {
                    println!("{}\t{}", entry.size, entry.path);
                    count += 1;
                }
            }
            eprintln!("{count} files");
        }
        Command::Unpack { archive, path, out } => {
            let grf = open(&archive);
            match grf_export::unpack(&grf, &path, out.as_deref()) {
                Ok(target) => eprintln!("wrote {}", target.display()),
                Err(UnpackError::Missing) => {
                    eprintln!("missing: {path}");
                    std::process::exit(2);
                }
                Err(UnpackError::UnsafePath) => fail(format!("unsafe path: {path}")),
                Err(UnpackError::Failed(msg)) => fail(format!("{path}: {msg}")),
            }
        }
        Command::Export {
            archive,
            out_dir,
            selection,
            png,
            pal,
            force,
            dry_run,
            manifest,
        } => {
            let filter = selection.filter().unwrap_or_else(|e| fail(e));
            let grf = open(&archive);
            let options = ExportOptions {
                filter,
                png,
                pal,
                force,
                dry_run,
                manifest,
            };
            let report = grf_export::export(&grf, &out_dir, &options)
                .unwrap_or_else(|e| fail(format!("export failed: {e}")));
            if dry_run {
                for row in &report.rows {
                    println!("{}\t{}", row.size, row.path);
                }
                eprintln!("{} files (dry run)", report.rows.len());
                return;
            }
            for row in report
                .rows
                .iter()
                .filter(|r| r.status.starts_with("error:"))
            {
                eprintln!("{}: {}", row.path, &row.status["error:".len()..]);
            }
            eprintln!(
                "written {}, skipped {}, png {}, errors {}",
                report.written, report.skipped, report.png, report.errors
            );
            if report.errors > 0 {
                std::process::exit(1);
            }
        }
    }
}
