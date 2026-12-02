//! Engines do the actual conversion. Each one is an external program we start
//! and wait for: FFmpeg, ImageMagick, or Microsoft Office (driven through
//! PowerShell + COM).

mod ffmpeg;
mod imagemagick;
mod office;

use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};

use crate::formats::Engine;

pub use office::is_installed as office_installed;

pub fn run(engine: Engine, input: &Path, output: &Path, target_ext: &str) -> Result<()> {
    match engine {
        Engine::ImageMagick => imagemagick::convert(input, output, target_ext),
        Engine::Ffmpeg => ffmpeg::convert(input, output, target_ext),
        Engine::Office { app, format } => office::convert(app, format, input, output),
    }
}

/// Starts a console program with no window and at below-normal priority, so
/// an old PC stays usable while a conversion runs. Returns its error output
/// when it fails.
pub(crate) fn run_tool(mut cmd: Command, timeout: Option<Duration>) -> Result<()> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;

    cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let program = Path::new(cmd.get_program())
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut child = cmd
        .spawn()
        .with_context(|| format!("could not start {program} (is it installed?)"))?;

    // Read stderr on a thread so a chatty tool can't block on a full pipe.
    let mut stderr = child.stderr.take().expect("stderr is piped");
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if let Some(limit) = timeout {
            if started.elapsed() > limit {
                let _ = child.kill();
                let _ = child.wait();
                bail!("{program} took longer than {} minutes and was stopped", limit.as_secs() / 60);
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    };

    let errors = reader.join().unwrap_or_default();
    if status.success() {
        Ok(())
    } else {
        bail!("{program} failed ({status}): {}", errors.trim())
    }
}
