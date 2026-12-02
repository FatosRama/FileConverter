//! fileconverter-setup install    add the right-click menu
//! fileconverter-setup uninstall  remove it
//! fileconverter-setup list       show supported conversions

use anyhow::{bail, Result};

use file_converter::engines::office_installed;
use file_converter::formats::{Engine, OfficeApp, GROUPS};
use file_converter::{paths, shell_menu};

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("install") => install(),
        Some("uninstall") => {
            let n = shell_menu::uninstall()?;
            println!("Removed the \"Convert to\" menu from {n} file types.");
            Ok(())
        }
        Some("list") => {
            list();
            Ok(())
        }
        _ => {
            println!("Usage: fileconverter-setup <install | uninstall | list>");
            Ok(())
        }
    }
}

fn install() -> Result<()> {
    let exe = paths::app_dir().join("fileconverter.exe");
    if !exe.is_file() {
        bail!("fileconverter.exe must be in the same folder as this program ({})", exe.display());
    }
    let n = shell_menu::install(&exe)?;
    println!("Added \"Convert to\" to the right-click menu for {n} file types.");
    println!("Note: the menu points to {}. Don't move this folder after installing.\n", exe.display());
    check_engines();
    Ok(())
}

fn check_engines() {
    println!("Engines:");
    for (name, folder, exe) in [
        ("FFmpeg (audio/video)", "ffmpeg", "ffmpeg.exe"),
        ("ImageMagick (images)", "imagemagick", "magick.exe"),
    ] {
        if paths::engine_exe(folder, exe).is_absolute() {
            println!("  [ok]      {name}");
        } else if on_path(exe) {
            println!("  [ok]      {name} (using the copy on PATH, not bundled)");
        } else {
            println!("  [missing] {name}: put {exe} in engines\\{folder}\\ (or on PATH)");
        }
    }
    for (name, app) in [
        ("Word (PDF/documents)", OfficeApp::Word),
        ("Excel (spreadsheets)", OfficeApp::Excel),
        ("PowerPoint (presentations)", OfficeApp::PowerPoint),
    ] {
        let state = if office_installed(app) { "[ok]     " } else { "[missing]" };
        println!("  {state} {name}");
    }
}

fn on_path(exe: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|dir| dir.join(exe).is_file()))
        .unwrap_or(false)
}

fn list() {
    for group in GROUPS {
        let engine = match group.targets[0].engine {
            Engine::ImageMagick => "ImageMagick",
            Engine::Ffmpeg => "FFmpeg",
            Engine::Office { .. } => "Microsoft Office",
        };
        println!("{} ({engine})", group.name);
        println!("  from: {}", group.inputs.join(", "));
        let targets: Vec<_> = group.targets.iter().map(|t| t.ext).collect();
        println!("  to:   {}\n", targets.join(", "));
    }
}
