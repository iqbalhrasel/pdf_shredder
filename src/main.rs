use std::fs;

use pdf_shredder::{optimize_pdf, pdf_processor::obj::OptimizerOptions};

fn main() {
    let input_buf = match fs::read("input.pdf") {
        Ok(buf) => buf,
        Err(_) => {
            eprintln!("Unable to read file");
            return;
        }
    };

    let optimizer = OptimizerOptions {
        file_stream: input_buf,
        remove_metadata: true,
        use_jpeg_for_png: true,
        image_compress: true,
        downsample: true,
        max_width: 1000,
        max_height: 1000,
        jpeg_quality: 75,
    };

    match optimize_pdf(optimizer) {
        Ok(output_buf) => match fs::write("output.pdf", output_buf) {
            Ok(_) => {
                println!("done!")
            }
            Err(_) => eprintln!("unable to write"),
        },
        Err(e) => println!("{}", e),
    }
}
