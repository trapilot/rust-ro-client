use std::path::Path;

use ragnarok_formats::grf::GrfArchive;
use ragnarok_tools::map_clone::clone_map;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [grf_path, src, dst, out_dir] = args.as_slice() else {
        return Err("usage: map-clone <grf> <src_map> <dst_map> <out_dir>".into());
    };

    let grf = GrfArchive::open(Path::new(grf_path))?;
    for (relative, bytes) in clone_map(&grf, src, dst)? {
        let path = Path::new(out_dir).join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, &bytes)?;
        println!("{} ({} bytes)", path.display(), bytes.len());
    }
    Ok(())
}
