//! Universal File Converter: right-click a file in Explorer, pick "Convert to",
//! choose a format. Everything runs offline using bundled engines (FFmpeg,
//! ImageMagick) and the Microsoft Office already installed on the PC.

pub mod convert;
pub mod engines;
pub mod formats;
pub mod notify;
pub mod paths;
pub mod shell_menu;
