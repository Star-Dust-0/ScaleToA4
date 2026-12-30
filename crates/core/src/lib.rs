//! Fit PDF pages and images onto A4 without cropping.

pub mod images;
pub mod pdf;

use std::error::Error;
use std::path::{Path, PathBuf};

/// A4 in PostScript points.
pub const A4_WIDTH: f64 = 595.28;
pub const A4_HEIGHT: f64 = 841.89;

pub const PDF_EXTENSIONS: [&str; 1] = ["pdf"];
pub const IMAGE_EXTENSIONS: [&str; 7] = ["jpg", "jpeg", "png", "bmp", "tif", "tiff", "webp"];

/// A4 size matching the orientation of the source.
pub fn canvas_size(width: f64, height: f64) -> (f64, f64) {
    if width > height {
        (A4_HEIGHT, A4_WIDTH)
    } else {
        (A4_WIDTH, A4_HEIGHT)
    }
}

pub fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

pub fn is_supported(path: &Path) -> bool {
    let ext = extension(path);
    PDF_EXTENSIONS.contains(&ext.as_str()) || IMAGE_EXTENSIONS.contains(&ext.as_str())
}

/// The result always sits next to the original as `<name>_A4.pdf`.
pub fn output_path(input: &Path) -> PathBuf {
    let mut name = input
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("output")
        .to_string();
    name.push_str("_A4.pdf");
    input.with_file_name(name)
}

/// Fit one file and return the written path.
pub fn fit_file(input: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let output = output_path(input);
    let ext = extension(input);
    if PDF_EXTENSIONS.contains(&ext.as_str()) {
        pdf::convert(input, &output)?;
    } else if IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        images::convert(input, &output)?;
    } else {
        return Err(format!("unsupported file type: .{ext}").into());
    }
    Ok(output)
}

/// Compose two PDF matrices: the result applies `inner` first, then `outer`.
pub(crate) fn compose(outer: [f64; 6], inner: [f64; 6]) -> [f64; 6] {
    let [a1, b1, c1, d1, e1, f1] = outer;
    let [a2, b2, c2, d2, e2, f2] = inner;
    [
        a1 * a2 + c1 * b2,
        b1 * a2 + d1 * b2,
        a1 * c2 + c1 * d2,
        b1 * c2 + d1 * d2,
        a1 * e2 + c1 * f2 + e1,
        b1 * e2 + d1 * f2 + f1,
    ]
}
