//! The format table: which file types can be converted to which, and which
//! engine does the work. The right-click menu is generated from this table,
//! so adding a format here (plus engine support) is all it takes.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfficeApp {
    Word,
    Excel,
    PowerPoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    ImageMagick,
    Ffmpeg,
    /// `format` is the Office "SaveAs" file-format code
    /// (Excel PDF uses -1, which means "ExportAsFixedFormat").
    Office { app: OfficeApp, format: i32 },
}

impl Engine {
    /// Slow engines get a "Converting…" notification so the user knows
    /// something is happening.
    pub fn is_slow(self) -> bool {
        !matches!(self, Engine::ImageMagick)
    }
}

#[derive(Debug)]
pub struct Target {
    /// Output extension, lowercase, without the dot.
    pub ext: &'static str,
    /// Text shown in the right-click submenu.
    pub label: &'static str,
    pub engine: Engine,
}

pub struct Group {
    pub name: &'static str,
    /// Input extensions (lowercase, no dot). Each extension belongs to one group only.
    pub inputs: &'static [&'static str],
    pub targets: &'static [Target],
}

const fn t(ext: &'static str, label: &'static str, engine: Engine) -> Target {
    Target { ext, label, engine }
}
const fn word(format: i32) -> Engine {
    Engine::Office { app: OfficeApp::Word, format }
}
const fn excel(format: i32) -> Engine {
    Engine::Office { app: OfficeApp::Excel, format }
}
const fn powerpoint(format: i32) -> Engine {
    Engine::Office { app: OfficeApp::PowerPoint, format }
}

const IMG: Engine = Engine::ImageMagick;
const AV: Engine = Engine::Ffmpeg;

pub static GROUPS: &[Group] = &[
    Group {
        name: "Images",
        // HEIC/HEIF (iPhone photos) can be read but not written by ImageMagick,
        // so they are inputs only.
        inputs: &[
            "jpg", "jpeg", "png", "bmp", "gif", "tif", "tiff", "webp", "ico", "avif", "heic", "heif",
        ],
        targets: &[
            t("jpg", "JPEG image (.jpg)", IMG),
            t("png", "PNG image (.png)", IMG),
            t("webp", "WebP image (.webp)", IMG),
            t("avif", "AVIF image (.avif)", IMG),
            t("bmp", "Bitmap image (.bmp)", IMG),
            t("gif", "GIF image (.gif)", IMG),
            t("tiff", "TIFF image (.tiff)", IMG),
            t("ico", "Icon (.ico)", IMG),
            t("pdf", "PDF document (.pdf)", IMG),
        ],
    },
    Group {
        name: "Video",
        inputs: &["mp4", "mkv", "avi", "mov", "wmv", "webm", "flv", "m4v", "3gp"],
        targets: &[
            t("mp4", "MP4 video (.mp4)", AV),
            t("mkv", "MKV video (.mkv)", AV),
            t("avi", "AVI video (.avi)", AV),
            t("webm", "WebM video (.webm)", AV),
            t("gif", "Animated GIF (.gif)", AV),
            t("mp3", "MP3 audio - sound only (.mp3)", AV),
            t("wav", "WAV audio - sound only (.wav)", AV),
        ],
    },
    Group {
        name: "Audio",
        inputs: &["mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "opus"],
        targets: &[
            t("mp3", "MP3 audio (.mp3)", AV),
            t("wav", "WAV audio (.wav)", AV),
            t("flac", "FLAC audio (.flac)", AV),
            t("ogg", "OGG audio (.ogg)", AV),
            t("m4a", "M4A audio (.m4a)", AV),
        ],
    },
    Group {
        name: "PDF",
        inputs: &["pdf"],
        // Word opens the PDF ("PDF Reflow") and saves it in the chosen format.
        targets: &[
            t("docx", "Word document (.docx)", word(16)),
            t("rtf", "Rich Text (.rtf)", word(6)),
            t("txt", "Plain text (.txt)", word(2)),
        ],
    },
    Group {
        name: "Word documents",
        inputs: &["doc", "docx", "odt", "rtf"],
        targets: &[
            t("pdf", "PDF document (.pdf)", word(17)),
            t("docx", "Word document (.docx)", word(16)),
            t("doc", "Word 97-2003 (.doc)", word(0)),
            t("odt", "OpenDocument text (.odt)", word(23)),
            t("rtf", "Rich Text (.rtf)", word(6)),
            t("txt", "Plain text (.txt)", word(2)),
        ],
    },
    Group {
        name: "Spreadsheets",
        inputs: &["xls", "xlsx", "ods", "csv"],
        targets: &[
            t("pdf", "PDF document (.pdf)", excel(-1)),
            t("xlsx", "Excel workbook (.xlsx)", excel(51)),
            t("xls", "Excel 97-2003 (.xls)", excel(56)),
            t("ods", "OpenDocument sheet (.ods)", excel(60)),
            t("csv", "CSV - first sheet (.csv)", excel(6)),
        ],
    },
    Group {
        name: "Presentations",
        inputs: &["ppt", "pptx", "odp"],
        targets: &[
            t("pdf", "PDF document (.pdf)", powerpoint(32)),
            t("pptx", "PowerPoint (.pptx)", powerpoint(24)),
            t("ppt", "PowerPoint 97-2003 (.ppt)", powerpoint(1)),
            t("odp", "OpenDocument presentation (.odp)", powerpoint(35)),
        ],
    },
];

/// Treats spelling variants of the same format as equal (jpeg = jpg).
fn canonical(ext: &str) -> &str {
    match ext {
        "jpeg" | "jpe" => "jpg",
        "tif" => "tiff",
        other => other,
    }
}

pub fn group_for(ext: &str) -> Option<&'static Group> {
    let ext = ext.to_ascii_lowercase();
    GROUPS.iter().find(|g| g.inputs.contains(&ext.as_str()))
}

/// Everything a file with this extension can be converted to (never to itself).
pub fn targets_for(ext: &str) -> Vec<&'static Target> {
    let ext = ext.to_ascii_lowercase();
    let Some(group) = group_for(&ext) else {
        return Vec::new();
    };
    group
        .targets
        .iter()
        .filter(|t| canonical(t.ext) != canonical(&ext))
        .collect()
}

pub fn find_target(input_ext: &str, to: &str) -> Option<&'static Target> {
    targets_for(input_ext)
        .into_iter()
        .find(|t| t.ext.eq_ignore_ascii_case(to))
}

pub fn all_inputs() -> impl Iterator<Item = &'static str> {
    GROUPS.iter().flat_map(|g| g.inputs.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn each_input_belongs_to_one_group() {
        let mut seen = HashSet::new();
        for ext in all_inputs() {
            assert!(seen.insert(ext), ".{ext} is listed in two groups");
        }
    }

    #[test]
    fn extensions_are_lowercase_without_dots() {
        for g in GROUPS {
            for ext in g.inputs.iter().copied().chain(g.targets.iter().map(|t| t.ext)) {
                assert_eq!(ext, ext.to_ascii_lowercase());
                assert!(!ext.starts_with('.'));
            }
        }
    }

    #[test]
    fn never_offers_converting_to_the_same_format() {
        let jpeg: Vec<_> = targets_for("JPEG").iter().map(|t| t.ext).collect();
        assert!(!jpeg.contains(&"jpg"));
        assert!(jpeg.contains(&"png"));
        assert!(jpeg.contains(&"pdf"));
    }

    #[test]
    fn avif_converts_both_ways_and_heic_is_input_only() {
        let avif: Vec<_> = targets_for("avif").iter().map(|t| t.ext).collect();
        assert!(avif.contains(&"jpg") && !avif.contains(&"avif"));
        assert!(find_target("png", "avif").is_some());

        for ext in ["heic", "HEIF"] {
            assert!(find_target(ext, "jpg").is_some(), "{ext} -> jpg");
        }
        assert!(find_target("jpg", "heic").is_none());
    }

    #[test]
    fn pdf_converts_to_word() {
        let target = find_target("pdf", "docx").expect("pdf -> docx");
        assert_eq!(
            target.engine,
            Engine::Office { app: OfficeApp::Word, format: 16 }
        );
    }

    #[test]
    fn unknown_extension_has_no_targets() {
        assert!(targets_for("xyz").is_empty());
        assert!(find_target("xyz", "png").is_none());
    }
}
