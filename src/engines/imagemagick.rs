use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::Result;

use super::run_tool;
use crate::paths;

pub fn convert(input: &Path, output: &Path, target: &str) -> Result<()> {
    let mut cmd = Command::new(paths::engine_exe("imagemagick", "magick.exe"));

    // Cap RAM use for low-memory PCs; ImageMagick uses disk beyond this.
    cmd.args(["-limit", "memory", "256MiB", "-limit", "map", "512MiB"]);

    // Formats that can't hold several frames get only the first frame of an
    // animated GIF / multi-page TIFF, instead of one file per frame.
    let keeps_all_frames = matches!(target, "gif" | "tiff" | "pdf" | "webp");
    let mut source = input.as_os_str().to_owned();
    if !keeps_all_frames {
        source.push("[0]");
    }
    cmd.arg(source);

    // Phone photos are often stored sideways with an EXIF "rotate me" tag that
    // BMP, GIF, ICO and PDF can't keep. Rotate the pixels for real instead.
    cmd.arg("-auto-orient");

    match target {
        // Encoder speed 8 instead of the default 6: ~2.4x faster with the
        // same visual quality. AVIF encoding is slow on old CPUs.
        "avif" => {
            cmd.args(["-define", "heic:speed=8"]);
        }
        // No transparency in JPEG/BMP: put it on white, not black.
        "jpg" => {
            cmd.args(["-background", "white", "-alpha", "remove", "-alpha", "off"]);
            cmd.args(["-quality", "90"]);
        }
        // zlib level 3 instead of ImageMagick's default 7: 1.5-3x faster on
        // large photos for ~10% bigger files. Matters a lot on old CPUs.
        "png" => {
            cmd.args(["-define", "png:compression-level=3"]);
        }
        "bmp" => {
            cmd.args(["-background", "white", "-alpha", "remove", "-alpha", "off"]);
        }
        "ico" => {
            cmd.args(["-resize", "256x256>"]);
            cmd.args(["-define", "icon:auto-resize=256,128,64,48,32,16"]);
        }
        _ => {}
    }

    cmd.arg(output);
    run_tool(cmd, Some(Duration::from_secs(5 * 60)))
}
