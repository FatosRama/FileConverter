use std::fs;
use std::path::{Path, PathBuf};

/// Folder containing the running program.
pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Bundled engine at `<app>\engines\<folder>\<exe>`; falls back to the bare
/// name so a copy installed on PATH is used instead.
pub fn engine_exe(folder: &str, exe: &str) -> PathBuf {
    let bundled = app_dir().join("engines").join(folder).join(exe);
    if bundled.is_file() {
        bundled
    } else {
        PathBuf::from(exe)
    }
}

/// `%LOCALAPPDATA%\FileConverter` for the log and the queue lock.
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("FileConverter");
    let _ = fs::create_dir_all(&dir);
    dir
}
