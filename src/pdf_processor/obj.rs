#[derive(Debug)]
pub struct OptimizerOptions {
    pub file_stream: Vec<u8>,
    pub remove_metadata: bool,
    pub use_jpeg_for_png: bool,
    pub image_compress: bool,
    pub downsample: bool,
    pub max_width: u32,
    pub max_height: u32,
    pub jpeg_quality: u8,
}
