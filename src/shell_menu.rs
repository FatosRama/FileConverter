//! Adds the "Convert to ▸" submenu to Explorer's right-click menu through the
//! registry (current user only, so no admin rights are needed).
//!
//! For each input extension we write:
//!   HKCU\Software\Classes\SystemFileAssociations\.jpg\shell\FileConverter
//!       MUIVerb     = "Convert to"
//!       SubCommands = ""                       (makes it a submenu)
//!       shell\00_png        MUIVerb = "PNG image (.png)"
//!       shell\00_png\command (default) = "C:\...\fileconverter.exe" --to png "%1"
//!
//! Windows 10: appears directly in the right-click menu.
//! Windows 11: appears under "Show more options".

use std::path::Path;

use anyhow::{Context, Result};
use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

use crate::formats;

const ROOT: &str = r"Software\Classes\SystemFileAssociations";
const VERB: &str = "FileConverter";

fn menu_key(ext: &str) -> String {
    format!(r"{ROOT}\.{ext}\shell\{VERB}")
}

/// Writes the menu for every supported extension. Returns how many file types got it.
pub fn install(converter_exe: &Path) -> Result<usize> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let exe = converter_exe.display();
    let mut count = 0;

    for ext in formats::all_inputs() {
        let targets = formats::targets_for(ext);
        if targets.is_empty() {
            continue;
        }
        let path = menu_key(ext);
        let _ = hkcu.delete_subkey_all(&path); // start clean on reinstall

        let (menu, _) = hkcu
            .create_subkey(&path)
            .with_context(|| format!("could not write registry key {path}"))?;
        menu.set_value("MUIVerb", &"Convert to")?;
        menu.set_value("SubCommands", &"")?;

        for (i, target) in targets.iter().enumerate() {
            // Explorer sorts submenu items by key name, so number them.
            let (item, _) = menu.create_subkey(format!(r"shell\{i:02}_{}", target.ext))?;
            item.set_value("MUIVerb", &target.label)?;
            let (command, _) = item.create_subkey("command")?;
            command.set_value("", &format!("\"{exe}\" --to {} \"%1\"", target.ext))?;
        }
        count += 1;
    }
    Ok(count)
}

/// Removes the menu again. Returns how many file types had it.
pub fn uninstall() -> Result<usize> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let removed = formats::all_inputs()
        .filter(|ext| hkcu.delete_subkey_all(menu_key(ext)).is_ok())
        .count();
    Ok(removed)
}
