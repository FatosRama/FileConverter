//! Runs when the user clicks a "Convert to" menu item:
//!     fileconverter.exe --to png "C:\path\photo.jpg"
//! Windows subsystem: no console window pops up. Feedback is via notifications.

#![windows_subsystem = "windows"]

use std::fs::{File, OpenOptions, TryLockError};
use std::path::PathBuf;

use file_converter::convert::Job;
use file_converter::{notify, paths};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let (to, file) = match (args.next(), args.next(), args.next()) {
        (Some(flag), Some(to), Some(file)) if flag == "--to" => {
            (to.to_string_lossy().to_ascii_lowercase(), PathBuf::from(file))
        }
        _ => {
            notify::show("File Converter", "Usage: fileconverter --to <format> <file>");
            std::process::exit(2);
        }
    };
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    // Selecting 20 files starts 20 copies of this program; they take turns.
    let _turn = wait_for_turn();

    let job = Job::new(&file, &to).unwrap_or_else(|e| fail(&name, &e));
    if job.target.engine.is_slow() {
        notify::show("Converting…", &format!("{name} → {}", job.target.ext.to_uppercase()));
    }
    notify::log(&format!("START {} -> {}", job.input.display(), job.output.display()));

    match job.run() {
        Ok(()) => {
            let out = job.output.file_name().unwrap_or_default().to_string_lossy();
            notify::log(&format!("DONE  {}", job.output.display()));
            notify::show("Conversion finished", &format!("Saved as {out}"));
        }
        Err(e) => fail(&name, &e),
    }
}

fn fail(name: &str, error: &anyhow::Error) -> ! {
    notify::log(&format!("FAIL  {name}: {error:#}"));
    notify::show(&format!("Couldn't convert {name}"), &format!("{error:#}"));
    std::process::exit(1);
}

/// One conversion at a time, so an old PC isn't overloaded. The lock is held
/// until the returned file is dropped (when the program exits). If locking
/// fails for any reason we just go ahead.
fn wait_for_turn() -> Option<File> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(paths::data_dir().join("queue.lock"))
        .ok()?;
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => file.lock().ok()?,
        Err(TryLockError::Error(_)) => return None,
    }
    Some(file)
}
