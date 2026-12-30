//! Turn images into A4 PDF pages.

use std::error::Error;
use std::fs::File;
use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, RgbImage};
use lopdf::{Dictionary, Document, Object, Stream};

use crate::{canvas_size, extension};

/// Decode every frame of an image file as RGB.
pub fn decode_frames(path: &Path) -> Result<Vec<RgbImage>, Box<dyn Error>> {
    let ext = extension(path);
    if ext == "tif" || ext == "tiff" {
        return decode_tiff(path);
    }
    let image = image::open(path)?;
    Ok(vec![to_rgb(image)])
}

fn to_rgb(image: DynamicImage) -> RgbImage {
    match image {
        DynamicImage::ImageRgb8(buffer) => buffer,
        other => other.to_rgb8(),
    }
}

fn decode_tiff(path: &Path) -> Result<Vec<RgbImage>, Box<dyn Error>> {
    use tiff::decoder::{Decoder, DecodingResult};
    use tiff::ColorType;

    let file = File::open(path)?;
    let mut decoder = Decoder::new(file)?;
    let mut frames = Vec::new();

    loop {
        let (width, height) = decoder.dimensions()?;
        let color = decoder.colortype()?;
        let data = decoder.read_image()?;
        let pixels: Vec<u8> = match data {
            DecodingResult::U8(values) => values,
            DecodingResult::U16(values) => values.iter().map(|v| (v >> 8) as u8).collect(),
            other => return Err(format!("unsupported TIFF sample type: {other:?}").into()),
        };

        let rgb: Vec<u8> = match color {
            ColorType::RGB(8) => pixels,
            ColorType::RGBA(8) => pixels
                .chunks_exact(4)
                .flat_map(|p| [p[0], p[1], p[2]])
                .collect(),
            ColorType::Gray(8) => pixels.iter().flat_map(|v| [*v, *v, *v]).collect(),
            ColorType::GrayA(8) => pixels
                .chunks_exact(2)
                .flat_map(|p| [p[0], p[0], p[0]])
                .collect(),
            other => return Err(format!("unsupported TIFF colour type: {other:?}").into()),
        };

        let buffer = RgbImage::from_raw(width, height, rgb)
            .ok_or("TIFF frame has an unexpected pixel count")?;
        frames.push(buffer);

        if !decoder.more_images() {
            break;
        }
        decoder.next_image()?;
    }

    if frames.is_empty() {
        return Err("the image has no frames".into());
    }
    Ok(frames)
}

fn image_page(doc: &mut Document, frame: &RgbImage) -> Result<lopdf::ObjectId, Box<dyn Error>> {
    let pixel_width = frame.width() as f64;
    let pixel_height = frame.height() as f64;
    let (canvas_width, canvas_height) = canvas_size(pixel_width, pixel_height);

    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 92).encode_image(frame)?;

    let mut image_dict = Dictionary::new();
    image_dict.set("Type", Object::Name(b"XObject".to_vec()));
    image_dict.set("Subtype", Object::Name(b"Image".to_vec()));
    image_dict.set("Width", Object::Integer(frame.width() as i64));
    image_dict.set("Height", Object::Integer(frame.height() as i64));
    image_dict.set("ColorSpace", Object::Name(b"DeviceRGB".to_vec()));
    image_dict.set("BitsPerComponent", Object::Integer(8));
    image_dict.set("Filter", Object::Name(b"DCTDecode".to_vec()));
    let image_id = doc.add_object(Stream::new(image_dict, jpeg));

    let scale = (canvas_width / pixel_width).min(canvas_height / pixel_height);
    let drawn_width = pixel_width * scale;
    let drawn_height = pixel_height * scale;
    let offset_x = (canvas_width - drawn_width) / 2.0;
    let offset_y = (canvas_height - drawn_height) / 2.0;

    let content = format!(
        "q\n{drawn_width} 0 0 {drawn_height} {offset_x} {offset_y} cm\n/Im0 Do\nQ\n"
    );
    let content_id = doc.add_object(Stream::new(Dictionary::new(), content.into_bytes()));

    let mut xobjects = Dictionary::new();
    xobjects.set("Im0", image_id);
    let mut resources = Dictionary::new();
    resources.set("XObject", xobjects);

    let mut page = Dictionary::new();
    page.set("Type", Object::Name(b"Page".to_vec()));
    page.set("MediaBox", Object::Array(vec![
        Object::Real(0.0),
        Object::Real(0.0),
        Object::Real(canvas_width as f32),
        Object::Real(canvas_height as f32),
    ]));
    page.set("Resources", resources);
    page.set("Contents", content_id);

    Ok(doc.add_object(page))
}

/// Build a new PDF from an image file, one page per frame.
pub fn convert(input: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let mut frames = decode_frames(input)?;
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let mut kids = Vec::new();
    for frame in frames.drain(..) {
        let page_id = image_page(&mut doc, &frame)?;
        if let Ok(dict) = doc.get_object_mut(page_id)?.as_dict_mut() {
            dict.set("Parent", pages_id);
        }
        kids.push(Object::Reference(page_id));
    }

    let mut pages = Dictionary::new();
    pages.set("Type", Object::Name(b"Pages".to_vec()));
    pages.set("Kids", Object::Array(kids.clone()));
    pages.set("Count", Object::Integer(kids.len() as i64));
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let mut catalog = Dictionary::new();
    catalog.set("Type", Object::Name(b"Catalog".to_vec()));
    catalog.set("Pages", pages_id);
    let catalog_id = doc.add_object(catalog);
    doc.trailer.set("Root", catalog_id);

    doc.save(output)?;
    Ok(())
}

/// Unused helper kept for symmetry with the PDF path.
pub fn resize_placeholder(frame: &RgbImage) -> RgbImage {
    let (width, height) = (frame.width() / 2, frame.height() / 2);
    image::imageops::resize(frame, width.max(1), height.max(1), FilterType::Lanczos3)
}
