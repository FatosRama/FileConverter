use std::path::Path;
use std::process::Command;

use anyhow::Result;

use super::run_tool;
use crate::paths;

pub fn convert(input: &Path, output: &Path, target: &str) -> Result<()> {
    if target == "mkv" {
        // MKV accepts almost any codec, so first try copying the streams
        // without re-encoding: seconds instead of minutes on an old CPU.
        if run_ffmpeg(input, output, &["-map", "0", "-c", "copy"]).is_ok() {
            return Ok(());
        }
    }
    run_ffmpeg(input, output, encode_args(target))
}

/// Settings tuned for speed on old CPUs (no GPU encoding on Intel HD 3000).
fn encode_args(target: &str) -> &'static [&'static str] {
    match target {
        "mp4" => &[
            "-c:v", "libx264", "-preset", "veryfast", "-crf", "23", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "160k", "-movflags", "+faststart",
        ],
        "mkv" => &[
            "-c:v", "libx264", "-preset", "veryfast", "-crf", "23",
            "-c:a", "aac", "-b:a", "160k",
        ],
        "avi" => &["-c:v", "mpeg4", "-q:v", "5", "-c:a", "libmp3lame", "-q:a", "4"],
        "webm" => &[
            "-c:v", "libvpx-vp9", "-deadline", "realtime", "-cpu-used", "8", "-row-mt", "1",
            "-crf", "35", "-b:v", "0", "-c:a", "libopus", "-b:a", "128k",
        ],
        "gif" => &[
            "-vf", "fps=10,scale=480:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse",
            "-loop", "0",
        ],
        "mp3" => &["-vn", "-c:a", "libmp3lame", "-q:a", "2"],
        "wav" => &["-vn", "-c:a", "pcm_s16le"],
        "flac" => &["-vn", "-c:a", "flac"],
        "ogg" => &["-vn", "-c:a", "libvorbis", "-q:a", "5"],
        "m4a" => &["-vn", "-c:a", "aac", "-b:a", "192k"],
        _ => &[],
    }
}

fn run_ffmpeg(input: &Path, output: &Path, args: &[&str]) -> Result<()> {
    let mut cmd = Command::new(paths::engine_exe("ffmpeg", "ffmpeg.exe"));
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin", "-y", "-i"])
        .arg(input)
        .args(args)
        .arg(output);
    // No timeout: long videos legitimately take a long time on old PCs.
    run_tool(cmd, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::{Engine, GROUPS};

    #[test]
    fn every_ffmpeg_target_has_settings() {
        for group in GROUPS {
            for t in group.targets.iter().filter(|t| t.engine == Engine::Ffmpeg) {
                assert!(!encode_args(t.ext).is_empty(), "no FFmpeg settings for .{}", t.ext);
            }
        }
    }
}
