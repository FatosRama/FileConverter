use std::fs::OpenOptions;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri_winrt_notification::{Duration, Toast};

use crate::paths;

/// Shows a Windows notification. Failures are ignored: a missing toast
/// must never break a conversion.
///
/// TODO: register our own AppUserModelID in the installer so toasts say
/// "File Converter" instead of "Windows PowerShell".
pub fn show(title: &str, body: &str) {
    let _ = Toast::new(Toast::POWERSHELL_APP_ID)
        .title(title)
        .text1(body)
        .duration(Duration::Short)
        .show();
}

/// Appends a line to `%LOCALAPPDATA%\FileConverter\log.txt`.
pub fn log(line: &str) {
    let path = paths::data_dir().join("log.txt");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(file, "[{secs}] {line}");
    }
}
