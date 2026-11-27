use crate::{img_optmzr::optimize_image, pdf_processor::obj::OptimizerOptions};
use lopdf::{Document, Object, ObjectId};
use std::error::Error;

pub mod obj;

pub type PdfResult<T> = Result<T, Box<dyn Error>>;

fn is_jpeg_image(stream: &lopdf::Stream) -> bool {
    let is_image = stream
        .dict
        .get(b"Subtype")
        .and_then(Object::as_name)
        .map(|name| name == b"Image")
        .unwrap_or(false);

    let is_jpeg = stream
        .dict
        .get(b"Filter")
        .and_then(Object::as_name)
        .map(|filter| filter == b"DCTDecode")
        .unwrap_or(false);

    is_image && is_jpeg
}

fn is_safe_jpeg_image(stream: &lopdf::Stream) -> bool {
    if !is_jpeg_image(stream) {
        return false;
    }

    let dict = &stream.dict;

    // Avoid image masks and transparency masks
    if dict.has(b"ImageMask") || dict.has(b"SMask") || dict.has(b"Mask") {
        return false;
    }

    // Avoid custom decode transformations
    if dict.has(b"Decode") || dict.has(b"DecodeParms") {
        return false;
    }

    // Support standard RGB and grayscale images
    let supported_color_space = dict
        .get(b"ColorSpace")
        .and_then(Object::as_name)
        .map(|name| name == b"DeviceRGB" || name == b"DeviceGray")
        .unwrap_or(false);

    if !supported_color_space {
        return false;
    }

    let bits = dict
        .get(b"BitsPerComponent")
        .and_then(Object::as_i64)
        .unwrap_or(0);

    bits == 8
}

fn remove_pdf_metadata(doc: &mut Document) {
    doc.trailer.remove(b"Info");

    if let Ok(catalog) = doc.catalog_mut() {
        catalog.remove(b"Metadata");
    }

    for object in doc.objects.values_mut() {
        match object {
            Object::Dictionary(dict) => {
                dict.remove(b"Metadata");
            }
            Object::Stream(stream) => {
                stream.dict.remove(b"Metadata");
            }

            _ => {}
        }
    }
}

fn extract_jpeg_images(doc: &Document) -> Vec<(ObjectId, Vec<u8>)> {
    let mut images = Vec::new();

    for (id, object) in &doc.objects {
        let Ok(stream) = object.as_stream() else {
            continue;
        };

        if is_safe_jpeg_image(stream) {
            images.push((*id, stream.content.clone()));
        }
    }

    images
}

// Replace jpeg while updating pixel dimensions.
fn replace_jpeg(
    doc: &mut Document,
    object_id: ObjectId,
    compressed: Vec<u8>,
    width: u32,
    height: u32,
) {
    let Some(Object::Stream(stream)) = doc.objects.get_mut(&object_id) else {
        return;
    };

    if !is_safe_jpeg_image(stream) {
        return;
    }

    stream.set_content(compressed);
    stream
        .dict
        .set("Filter", Object::Name(b"DCTDecode".to_vec()));
    stream.dict.set("Width", Object::Integer(width as i64));
    stream.dict.set("Height", Object::Integer(height as i64));
    stream
        .dict
        .set("ColorSpace", Object::Name(b"DeviceRGB".to_vec()));
    stream.dict.set("BitsPerComponent", Object::Integer(8));
}

// Our main PDF optimization function
pub fn optimize_pdf_file(optimizer: &OptimizerOptions) -> PdfResult<Vec<u8>> {
    let mut doc = Document::load_mem(&optimizer.file_stream)?;

    // Extract supported JPEG images
    let images = extract_jpeg_images(&doc);

    // Optimize each image
    for (object_id, original_data) in images {
        let optimized = match optimize_image(&original_data, &optimizer) {
            Ok(image) => image,

            Err(_) => {
                continue;
            }
        };

        // Only accept jpeg output
        if optimized.format != image::ImageFormat::Jpeg {
            continue;
        }

        // Doesn't replace an image with a larger image
        if optimized.data.len() >= original_data.len() {
            continue;
        }

        replace_jpeg(
            &mut doc,
            object_id,
            optimized.data,
            optimized.pixel_width,
            optimized.pixel_height,
        );
    }

    if optimizer.remove_metadata {
        remove_pdf_metadata(&mut doc);
    }

    let mut output_buf = Vec::new();
    doc.save_to(&mut output_buf)?;

    Ok(output_buf)
}
