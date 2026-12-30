<p align="center">
  <img src="assets/icon.png" width="120" alt="ScaleToA4 icon">
</p>

<h1 align="center">ScaleToA4</h1>

<p align="center">
  Fit every page of a PDF, or any image, onto a clean A4 page. No cropping, no distortion, orientation kept.
</p>

<p align="center">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows-0078D4">
  <img alt="Python" src="https://img.shields.io/badge/python-3.12-3776AB">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-green">
  <a href="https://github.com/Star-Dust-0/ScaleToA4/releases"><img alt="Release" src="https://img.shields.io/github/v/release/Star-Dust-0/ScaleToA4?include_prereleases"></a>
</p>

---

## Screenshot

<p align="center">
  <img src="assets/screenshot.png" width="560" alt="ScaleToA4 running on Windows">
</p>

## Features

| Feature | Details |
| --- | --- |
| A4 output | Every page is placed on an A4 canvas of 595.28 x 841.89 pt |
| Real fit | Content is scaled to fit and centred, so nothing is ever cropped |
| Orientation kept | Portrait sources stay portrait, landscape sources get the landscape canvas |
| PDF input | Each page is redrawn as vectors, so text stays selectable and searchable |
| Image input | JPG, JPEG, PNG, BMP, TIF, TIFF and WEBP, including multi-page TIFF |
| Drag and drop | Drop files into the window, or straight onto the ScaleToA4 icon |
| Side by side output | The result is saved next to the original as `<name>_A4.pdf` |
| One file, no setup | A single portable `.exe`, no Python or runtime to install |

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
- Nothing else. The executable bundles Python and every library it needs.

## Project structure

```text
ScaleToA4/
├── .github/
│   └── workflows/
│       ├── release.yml        # builds the exe and publishes it on a v* tag
│       └── screenshot.yml     # runs the app on a Windows runner and captures it
├── assets/
│   ├── icon.png               # source icon
│   ├── icon.ico               # multi-size Windows icon
│   └── screenshot.png         # captured from the running app
├── tests/
│   └── test_fit.py            # checks the A4 fitting on portrait, landscape, rotated and image input
├── .gitignore
├── LICENSE
├── README.md
├── ScaleToA4.py               # the application
└── requirements.txt
```

## Build from source

```bash
python -m venv .venv
.venv\Scripts\activate
pip install -r requirements.txt
python ScaleToA4.py
```

To produce the executable locally:

```bash
pyinstaller --onefile --windowed --name ScaleToA4 ^
  --icon=assets/icon.ico ^
  --add-data "assets/icon.ico;assets" ^
  --collect-all tkinterdnd2 ^
  ScaleToA4.py
```

The build lands in `dist\ScaleToA4.exe`.

## How it works

Each page of the source file is measured, and the A4 canvas that matches its orientation is created. The page is drawn into that canvas with a proportional fit, then centred, so the whole page survives and only the page size changes. Images are placed the same way, and PDF pages stay vector.

## License

Released under the [MIT License](LICENSE).

<p align="center">
  <sub>Built by Mohamed Elnaggar</sub>
</p>
