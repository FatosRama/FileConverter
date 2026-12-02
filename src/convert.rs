use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};

use crate::engines;
use crate::formats::{self, Target};

/// One file to convert to one format.
pub struct Job {
    pub input: PathBuf,
    pub output: PathBuf,
    pub target: &'static Target,
}

impl Job {
    pub fn new(input: &Path, to: &str) -> Result<Job> {
        // Office needs absolute paths.
        let input = std::path::absolute(input)
            .with_context(|| format!("invalid path: {}", input.display()))?;
        if !input.is_file() {
            bail!("file not found: {}", input.display());
        }
        let ext = input
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .ok_or_else(|| anyhow!("{} has no file extension", input.display()))?;
        let target = formats::find_target(&ext, to)
            .ok_or_else(|| anyhow!(".{ext} files can't be converted to .{to}"))?;
        let output = free_output_path(&input, target.ext);
        Ok(Job { input, output, target })
    }

    /// Converts into a temporary "<name>.converting.<ext>" file and renames it
    /// when finished, so a failed or cancelled conversion never leaves a
    /// half-written file that looks finished.
    pub fn run(&self) -> Result<()> {
        let partial = partial_path(&self.output);
        let _ = fs::remove_file(&partial);

        let result = engines::run(self.target.engine, &self.input, &partial, self.target.ext)
            .and_then(|()| {
                if !partial.is_file() {
                    bail!("the converter finished but produced no file");
                }
                Ok(())
            })
            .and_then(|()| {
                fs::rename(&partial, &self.output).context("could not rename the finished file")
            });

        if result.is_err() {
            let _ = fs::remove_file(&partial);
        }
        result
    }
}

/// `photo.png`, or `photo (1).png`, `photo (2).png`… if that name is taken.
fn free_output_path(input: &Path, ext: &str) -> PathBuf {
    let dir = input.parent().unwrap_or(Path::new("."));
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "converted".into());

    let mut candidate = dir.join(format!("{stem}.{ext}"));
    let mut n = 1;
    while candidate.exists() {
        candidate = dir.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    candidate
}

/// Keeps the real extension last, because FFmpeg and ImageMagick choose the
/// output format from it.
fn partial_path(output: &Path) -> PathBuf {
    let stem = output.file_stem().unwrap_or_default().to_string_lossy();
    let ext = output.extension().unwrap_or_default().to_string_lossy();
    output.with_file_name(format!("{stem}.converting.{ext}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_keeps_extension_last() {
        let p = partial_path(Path::new(r"C:\x\photo.png"));
        assert_eq!(p, Path::new(r"C:\x\photo.converting.png"));
    }

    #[test]
    fn output_name_avoids_existing_files() {
        let dir = std::env::temp_dir().join(format!("fc-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let input = dir.join("photo.jpg");
        assert_eq!(free_output_path(&input, "png"), dir.join("photo.png"));

        fs::write(dir.join("photo.png"), b"").unwrap();
        assert_eq!(free_output_path(&input, "png"), dir.join("photo (1).png"));

        fs::remove_dir_all(&dir).unwrap();
    }
}
