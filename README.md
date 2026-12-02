# FileConverter

Right-click a file in Windows Explorer → **Convert to** → pick a format. Works fully offline.

| Files | Can become | Engine |
|---|---|---|
| jpg, png, bmp, gif, tiff, webp, ico, avif, heic/heif (iPhone) | jpg, png, webp, avif, bmp, gif, tiff, ico, pdf | ImageMagick (bundled) |
| mp4, mkv, avi, mov, wmv, webm, flv, m4v, 3gp | mp4, mkv, avi, webm, gif, mp3, wav | FFmpeg (bundled) |
| mp3, wav, flac, ogg, m4a, aac, wma, opus | mp3, wav, flac, ogg, m4a | FFmpeg (bundled) |
| pdf | docx, rtf, txt | Microsoft Word |
| doc, docx, odt, rtf | pdf, docx, doc, odt, rtf, txt | Microsoft Word |
| xls, xlsx, ods, csv | pdf, xlsx, xls, ods, csv | Microsoft Excel |
| ppt, pptx, odp | pdf, pptx, ppt, odp | Microsoft PowerPoint |

Run `fileconverter-setup list` for the current list. The table in [src/formats.rs](src/formats.rs) is the single source of truth: the right-click menu is generated from it.

## How it works

```
Right-click menu (registry, current user)
   └─ fileconverter.exe --to png "C:\photos\cat.jpg"
        ├─ waits its turn (one conversion at a time)
        ├─ looks up .jpg → .png in the format table
        ├─ runs the engine at below-normal priority → cat.converting.png
        ├─ renames to cat.png (or "cat (1).png" if that name is taken)
        └─ shows a Windows notification
```

- `fileconverter.exe` runs when a menu item is clicked. It has no console window.
- `fileconverter-setup.exe` adds or removes the menu and checks which engines are available.
- Log file: `%LOCALAPPDATA%\FileConverter\log.txt`

### Built for old PCs (e.g. 2nd-gen Core i5, Intel HD 3000)

- Small native exe, starts instantly, uses a few MB of RAM, no runtime to install.
- Only one conversion runs at a time, even when many files are selected.
- Engines run at below-normal priority, so the PC stays usable.
- Fast encoder presets, because there's no GPU video encoding on this hardware.
- MKV conversion first tries copying the streams without re-encoding (seconds instead of minutes).
- ImageMagick memory use is capped at 256 MB, and it uses the Q8 build (half the RAM of Q16).
  Converting a 24-megapixel photo peaked at ~150 MB.
- PNG output uses faster compression (1.5–3× faster on big photos, ~10% larger files).
- AVIF output uses encoder speed 8 (~2.4× faster than the default, same visual quality).
  Creating AVIF is still the slowest image conversion: 0.8 s for a 12 MP photo on a modern PC,
  so an estimated 3–4 s on an old one.
- Phone photos stored sideways (EXIF orientation) are rotated upright when converted.
- No GUI framework, so there are no DirectX 12 / Vulkan requirements.

## Development setup

1. Install Rust: `winget install Rustlang.Rustup`. When rustup asks, also install the
   **Visual Studio Build Tools** with the "Desktop development with C++" workload.
2. Open a new terminal, then build and test:
   ```powershell
   cargo test
   cargo build --release
   ```

## Engines

The engines live in an `engines` folder, which is not committed to git:

```
engines\
  ffmpeg\ffmpeg.exe          ← from https://www.gyan.dev/ffmpeg/builds/ ("release essentials", bin\ffmpeg.exe)
  imagemagick\magick.exe     ← run .\scripts\fetch-imagemagick.ps1
```

`fetch-imagemagick.ps1` downloads the portable build from ImageMagick's official GitHub
releases and checks its SHA-256 checksum before extracting. It uses the **Q8** build (half
the memory of the default Q16) and keeps only `magick.exe` plus its config and license files,
about 32 MB instead of 250 MB. Use `-Arch x86` for 32-bit Windows, or `-Version 7.1.2-36` to
pin a release.

A development build in `target\release\` also finds the project's `engines\` folder.

If an engine isn't bundled, the program falls back to one on `PATH`.
Office conversions use the Word, Excel and PowerPoint already installed on the PC.

> **32-bit Windows?** Build with `rustup target add i686-pc-windows-msvc` and
> `cargo build --release --target i686-pc-windows-msvc`, and download the 32-bit engines.

## Packaging and installing on another PC

```powershell
.\scripts\package.ps1          # → dist\FileConverter.zip
```

On the target PC:

1. Unzip to a permanent folder, e.g. `%LOCALAPPDATA%\Programs\FileConverter`.
   The menu points to this location, so don't move the folder afterwards.
2. Run `fileconverter-setup.exe install` (no admin rights needed; it installs per user).
3. Right-click a file. On Windows 10 **Convert to** is in the menu directly.
   On Windows 11 it's under **Show more options**.

To remove the menu, run `fileconverter-setup.exe uninstall`.

## Adding a format

1. Add the extension to a group's `inputs`, or add a `Target`, in [src/formats.rs](src/formats.rs).
2. For an FFmpeg target, add its encoder settings in [src/engines/ffmpeg.rs](src/engines/ffmpeg.rs)
   (a test checks you didn't forget).
3. Run `fileconverter-setup install` again to refresh the menu.

## Licensing notes

- The FFmpeg "essentials" build is **GPL**. ImageMagick uses an Apache-2.0-style license.
- Both run as separate programs (not linked into ours), but include their license files when you distribute them.

## Roadmap

- [ ] Own notification identity (toasts currently show "Windows PowerShell" as the sender)
- [ ] OCR for scanned PDFs (Tesseract) before converting them to Word
- [ ] Kill a hung Office process when its conversion times out
- [ ] Optional online fallback (e.g. CloudConvert or Adobe PDF Services), opt-in
- [ ] Simple installer (Inno Setup) with Start-menu uninstall
- [ ] Windows 11 top-level menu (`IExplorerCommand` + sparse package)
