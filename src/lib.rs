pub mod img_optmzr;
pub mod pdf_processor;

use pdf_processor::optimize_pdf_file;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::pdf_processor::obj::OptimizerOptions;

#[wasm_bindgen]
pub fn compress_pdf_wasm(
    file_stream: Vec<u8>,
    remove_metadata: bool,
    use_jpeg_for_png: bool,
    image_compress: bool,
    downsample: bool,
    max_width: u32,
    max_height: u32,
    jpeg_quality: u8,
) -> Result<Vec<u8>, JsValue> {
    let optimizer = OptimizerOptions {
        file_stream,
        remove_metadata,
        use_jpeg_for_png,
        image_compress,
        downsample,
        max_width,
        max_height,
        jpeg_quality,
    };

    optimize_pdf(optimizer).map_err(|e| JsValue::from_str(&e.to_string()))
}

pub fn optimize_pdf(optimizer: OptimizerOptions) -> Result<Vec<u8>, String> {
    let output_stream =
        optimize_pdf_file(&optimizer).map_err(|e| format!("PDF optimization failed: {e}"))?;

    Ok(output_stream)
}
