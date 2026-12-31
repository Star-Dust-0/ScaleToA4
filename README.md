<p align="center">
  <img src="assets/icon.png" width="120" alt="ScaleToA4 icon">
</p>

<h1 align="center">ScaleToA4</h1>

<p align="center">
  Fit every page of a PDF, or any image, onto a clean A4 page. No cropping, no distortion, orientation kept.
</p>

<p align="center">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows-0078D4">
  <img alt="Rust" src="https://img.shields.io/badge/rust-2021-DEA584">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/Star-Dust-0/ScaleToA4/releases"><img alt="Release" src="https://img.shields.io/github/v/release/Star-Dust-0/ScaleToA4?include_prereleases"></a>
</p>

---

## Features

| Feature | Details |
| --- | --- |
| A4 output | Every page is placed on an A4 canvas of 595.28 x 841.89 pt |
| Real fit | Content is scaled to fit and centred, so nothing is ever cropped |
| Orientation kept | Portrait sources stay portrait, landscape sources get the landscape canvas |
| PDF input | Pages are rewritten as vectors, so text stays selectable and searchable |
| Image input | JPG, JPEG, PNG, BMP, TIF, TIFF and WEBP, including multi-page TIFF |
| Drag and drop | Drop files into the window, or straight onto the ScaleToA4 icon |
| Side by side output | The result is saved next to the original as `<name>_A4.pdf` |
| Small and portable | One executable of about 6.5 MB, no runtime, no installer |

## Screenshot

<p align="center">
  <img src="assets/screenshot-main.png" width="430" alt="ScaleToA4 main window on Windows 11">
  <img src="assets/screenshot-success.png" width="430" alt="ScaleToA4 success screen">
</p>

## Download

1. Open the [latest release](https://github.com/Star-Dust-0/ScaleToA4/releases/latest).
2. Download `ScaleToA4.exe`.
3. Run it. Windows may ask for confirmation the first time because the file is unsigned.

## How to use

1. Drop one or more PDF or image files into the window, or onto the ScaleToA4 icon.
2. Wait for the conversion to finish.
3. Press **Open PDF** in the confirmation window, or find the result next to your original file with the `_A4` suffix.

## Requirements

- Windows 10 or Windows 11, 64-bit.
- Nothing else. The executable is self-contained.

## Project structure

```text
ScaleToA4/
├── .github/
│   └── workflows/
│       ├── build.yml          # builds the exe on Windows and smoke tests it
│       └── release.yml        # builds and publishes the exe on a v* tag
├── assets/
│   ├── icon.png               # source icon
│   └── icon.ico               # multi-size Windows icon
├── crates/
│   ├── app/                   # the window: egui/eframe, drag and drop, Mica backdrop
│   │   ├── build.rs           # embeds the icon into the exe on Windows
│   │   └── src/main.rs
│   └── core/                  # the engine: lopdf for PDFs, image for pictures
│       ├── src/lib.rs
│       ├── src/pdf.rs
│       ├── src/images.rs
│       └── src/bin/scaletoa4-cli.rs
├── tests/
│   └── test_fit.py            # 12-page check of the engine, measured with PyMuPDF
├── Cargo.toml                 # workspace and release profile
└── README.md
```

## Build from source

```bash
cargo build --release -p scaletoa4
```

The executable lands in `target\release\ScaleToA4.exe`. The release profile uses `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"` and stripped symbols to keep the file small.

## How it works

Every page is measured first, including the page tree attributes and `/Rotate`. The A4 canvas that matches the page orientation is chosen, a single transformation matrix is prepended to the page content, and the page box is set to A4. Because the content stream is only transformed and never rasterised, text stays text.

Images are decoded, centred on an A4 canvas at their own resolution and embedded as JPEG image objects, one page per frame.

## Tests

`tests/test_fit.py` converts a generated set of documents with the Rust engine and measures the result with PyMuPDF: page size, rendered content bounds (no cropping), page count, output naming and text extraction.

```bash
cargo build --release -p scaletoa4-core
python tests/test_fit.py
```

## License

Released under the [MIT License](LICENSE).

<p align="center">
  <sub>Built by Mohamed Elnaggar</sub>
</p>
