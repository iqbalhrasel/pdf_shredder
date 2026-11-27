use image::{ImageFormat, ImageReader, imageops::FilterType};
use std::io::Cursor;

use crate::pdf_processor::obj::OptimizerOptions;

#[derive(Debug)]
pub struct OptimizedImage {
    pub data: Vec<u8>,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub original_width: u32,
    pub original_height: u32,
    pub format: ImageFormat,
}

pub fn optimize_image(
    input: &[u8],
    optimizr: &OptimizerOptions,
) -> Result<OptimizedImage, Box<dyn std::error::Error>> {
    // Decode original image
    let img = ImageReader::new(Cursor::new(input))
        .with_guessed_format()?
        .decode()?;

    let original_width = img.width();
    let original_height = img.height();

    let mut processed = img;

    // Downsample while preserving aspect ratio
    if optimizr.downsample
        && optimizr.max_width > 0
        && optimizr.max_height > 0
        && (original_width > optimizr.max_width || original_height > optimizr.max_height)
    {
        processed = processed.resize(
            optimizr.max_width,
            optimizr.max_height,
            FilterType::Lanczos3,
        );
    }

    // Find out output format
    let original_format = ImageReader::new(Cursor::new(input))
        .with_guessed_format()?
        .format()
        .unwrap_or(ImageFormat::Png);

    let output_format = if original_format == ImageFormat::Png && optimizr.use_jpeg_for_png {
        ImageFormat::Jpeg
    } else {
        original_format
    };

    // Encode image
    let mut output = Vec::new();

    if optimizr.image_compress || output_format != original_format {
        match output_format {
            ImageFormat::Jpeg => {
                // Flatten transparent images into white background
                let rgb = processed.to_rgb8();

                let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
                    Cursor::new(&mut output),
                    optimizr.jpeg_quality.clamp(1, 100),
                );

                encoder.encode_image(&rgb)?;
            }

            ImageFormat::Png => {
                processed.write_to(&mut Cursor::new(&mut output), ImageFormat::Png)?;
            }

            _ => {
                processed.write_to(&mut Cursor::new(&mut output), output_format)?;
            }
        }
    } else {
        // No compression or format conversion requested
        output.extend_from_slice(input);
    }

    Ok(OptimizedImage {
        data: output,
        pixel_width: processed.width(),
        pixel_height: processed.height(),
        original_width,
        original_height,
        format: output_format,
    })
}
