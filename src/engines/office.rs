use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use winreg::enums::HKEY_CLASSES_ROOT;
use winreg::RegKey;

use super::run_tool;
use crate::formats::OfficeApp;
use crate::paths;

const SCRIPT: &str = include_str!("office.ps1");

fn prog_id(app: OfficeApp) -> &'static str {
    match app {
        OfficeApp::Word => "Word.Application",
        OfficeApp::Excel => "Excel.Application",
        OfficeApp::PowerPoint => "PowerPoint.Application",
    }
}

/// True if this Office app is installed and can be automated.
pub fn is_installed(app: OfficeApp) -> bool {
    RegKey::predef(HKEY_CLASSES_ROOT).open_subkey(prog_id(app)).is_ok()
}

pub fn convert(app: OfficeApp, format: i32, input: &Path, output: &Path) -> Result<()> {
    let app_name = match app {
        OfficeApp::Word => "word",
        OfficeApp::Excel => "excel",
        OfficeApp::PowerPoint => "powerpoint",
    };

    // -EncodedCommand takes base64 of UTF-16LE and avoids all quoting problems.
    let utf16: Vec<u8> = SCRIPT.encode_utf16().flat_map(u16::to_le_bytes).collect();

    // The script writes the id of the Office process it started here.
    let pid_file = paths::data_dir().join(format!("office-{}.pid", std::process::id()));
    let _ = fs::remove_file(&pid_file);

    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand"])
        .arg(STANDARD.encode(utf16))
        .env("FC_APP", app_name)
        .env("FC_IN", input)
        .env("FC_OUT", output)
        .env("FC_FORMAT", format.to_string())
        .env("FC_PIDFILE", &pid_file);

    // Big documents on an old PC can take a while, but a hidden Office dialog
    // would otherwise wait forever.
    let started = Instant::now();
    let result = run_tool(cmd, Some(TIMEOUT));
    if result.is_err() && started.elapsed() >= TIMEOUT {
        // PowerShell was stopped, but the hidden Office it started would keep
        // running and holding memory. Close it too. Only a process this script
        // started is ever recorded, never an Office the user already had open.
        close_office_we_started(&pid_file);
    }
    let _ = fs::remove_file(&pid_file);
    result
}

const TIMEOUT: Duration = Duration::from_secs(10 * 60);

fn close_office_we_started(pid_file: &Path) {
    let Some(pid) = fs::read_to_string(pid_file)
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
    else {
        return;
    };
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}
