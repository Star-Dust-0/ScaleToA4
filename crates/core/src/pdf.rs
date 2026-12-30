//! Rewrite every page of an existing PDF onto an A4 canvas.

use std::error::Error;
use std::path::Path;

use lopdf::{Dictionary, Document, Object, ObjectId, Stream};

use crate::{canvas_size, compose};

fn number(object: &Object) -> Option<f64> {
    match object {
        Object::Integer(value) => Some(*value as f64),
        Object::Real(value) => Some(*value as f64),
        _ => None,
    }
}

fn rect_from(object: &Object) -> Option<(f64, f64, f64, f64)> {
    let array = object.as_array().ok()?;
    if array.len() != 4 {
        return None;
    }
    let values: Vec<f64> = array.iter().filter_map(number).collect();
    if values.len() != 4 {
        return None;
    }
    let left = values[0].min(values[2]);
    let bottom = values[1].min(values[3]);
    let right = values[0].max(values[2]);
    let top = values[1].max(values[3]);
    Some((left, bottom, right, top))
}

/// Page attributes may be inherited from the page tree.
fn inherited(doc: &Document, page: &Dictionary, key: &[u8]) -> Option<Object> {
    if let Ok(value) = page.get(key) {
        return Some(value.clone());
    }
    let mut parent = page.get(b"Parent").ok().and_then(|id| id.as_reference().ok());
    while let Some(id) = parent {
        let dict = match doc.get_object(id).ok().and_then(|object| object.as_dict().ok()) {
            Some(dict) => dict,
            None => return None,
        };
        if let Ok(value) = dict.get(key) {
            return Some(value.clone());
        }
        parent = dict.get(b"Parent").ok().and_then(|id| id.as_reference().ok());
    }
    None
}

fn rotation(doc: &Document, page: &Dictionary) -> i64 {
    inherited(doc, page, b"Rotate")
        .and_then(|object| match object {
            Object::Integer(value) => Some(value),
            Object::Real(value) => Some(value as i64),
            _ => None,
        })
        .map(|value| ((value % 360) + 360) % 360)
        .unwrap_or(0)
}

/// The visible rectangle of the page, in points.
fn visible_rect(doc: &Document, page: &Dictionary) -> Result<(f64, f64, f64, f64), Box<dyn Error>> {
    for key in [b"CropBox".as_slice(), b"MediaBox".as_slice()] {
        if let Some(object) = inherited(doc, page, key) {
            if let Some(rect) = rect_from(&object) {
                if rect.2 - rect.0 > 0.0 && rect.3 - rect.1 > 0.0 {
                    return Ok(rect);
                }
            }
        }
    }
    Err("page has no usable MediaBox".into())
}

fn matrix_for(rotation: i64, width: f64, height: f64) -> [f64; 6] {
    match rotation {
        90 => [0.0, -1.0, 1.0, 0.0, 0.0, width],
        180 => [-1.0, 0.0, 0.0, -1.0, width, height],
        270 => [0.0, 1.0, -1.0, 0.0, height, 0.0],
        _ => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    }
}

fn fit_page(doc: &mut Document, page_id: ObjectId) -> Result<(), Box<dyn Error>> {
    let page = doc
        .get_object(page_id)?
        .as_dict()
        .map_err(|_| "page is not a dictionary")?
        .clone();

    let (left, bottom, right, top) = visible_rect(doc, &page)?;
    let width = right - left;
    let height = top - bottom;
    let rotation = rotation(doc, &page);
    let quarter_turned = rotation == 90 || rotation == 270;

    let visible_width = if quarter_turned { height } else { width };
    let visible_height = if quarter_turned { width } else { height };
    let (canvas_width, canvas_height) = canvas_size(visible_width, visible_height);

    let scale = (canvas_width / visible_width).min(canvas_height / visible_height);
    let offset_x = (canvas_width - visible_width * scale) / 2.0;
    let offset_y = (canvas_height - visible_height * scale) / 2.0;

    let to_origin = [1.0, 0.0, 0.0, 1.0, -left, -bottom];
    let rotate = matrix_for(rotation, width, height);
    let fit = [scale, 0.0, 0.0, scale, offset_x, offset_y];
    let matrix = compose(fit, compose(rotate, to_origin));

    let existing = doc.get_page_content(page_id)?;
    let mut content = Vec::with_capacity(existing.len() + 128);
    content.extend_from_slice(
        format!(
            "q\n{} {} {} {} {} {} cm\n",
            matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5]
        )
        .as_bytes(),
    );
    content.extend_from_slice(&existing);
    content.extend_from_slice(b"\nQ\n");

    let mut stream = Stream::new(Dictionary::new(), content);
    let _ = stream.compress();
    let content_id = doc.add_object(stream);

    let dictionary = doc
        .get_object_mut(page_id)?
        .as_dict_mut()
        .map_err(|_| "page is not a dictionary")?;
    dictionary.set("Contents", content_id);
    let media_box = vec![
        Object::Real(0.0),
        Object::Real(0.0),
        Object::Real(canvas_width as f32),
        Object::Real(canvas_height as f32),
    ];
    dictionary.set("MediaBox", Object::Array(media_box.clone()));
    dictionary.set("CropBox", Object::Array(media_box));
    dictionary.set("Rotate", Object::Integer(0));

    Ok(())
}

/// Fit every page of `input` onto A4 and write `output`.
pub fn convert(input: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let mut doc = Document::load(input)?;
    let pages: Vec<ObjectId> = doc.get_pages().values().copied().collect();
    if pages.is_empty() {
        return Err("the file has no pages".into());
    }
    for page_id in pages {
        fit_page(&mut doc, page_id)?;
    }
    doc.save(output)?;
    Ok(())
}
