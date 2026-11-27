# PDF Shredder

A lightweight PDF compression library written entirely in **Rust**, with WebAssembly support for browser-based PDF processing.

PDF Shredder reduces PDF file sizes by optimizing embedded images and cleaning unnecessary metadata without relying on external PDF processing tools or paid APIs.

## Features

- **Pure Rust:** Built entirely with Rust.
- **WebAssembly Support:** Compile to WebAssembly and run directly in the browser.
- **Image Compression:** Compress embedded images to reduce PDF file size.
- **Image Downsampling:** Resize oversized images while preserving reasonable visual quality.
- **PNG to JPEG Conversion:** Optionally convert embedded PNG images to JPEG.
- **Metadata Removal:** Remove unnecessary PDF metadata.
- **Configurable Compression:** Control image dimensions and JPEG quality.
- **Memory-Based Processing:** Accept PDF bytes as input and return compressed PDF bytes as output.
- **No Disk I/O:** No temporary file handling required by the compression API.

## How It Works

PDF Shredder uses two primary Rust libraries:

| Library | Purpose |
|---|---|
| `lopdf` | PDF document manipulation, metadata cleaning, and image replacement |
| `image` | Image processing, resizing, and JPEG encoding |

The compression process works by:

1. Loading the PDF from an in-memory byte buffer.
2. Extracting and identifying embedded images.
3. Optionally resizing oversized images.
4. Compressing images and optionally converting PNG images to JPEG.
5. Replacing the original images inside the PDF.
6. Optionally removing PDF metadata.
7. Returning the processed PDF as bytes.

## Technology Stack

- Rust
- `lopdf`
- `image`
- WebAssembly
- `wasm-pack`

## Compression Options

PDF Shredder provides configurable compression options:

| Parameter | Description |
|---|---|
| `remove_metadata` | Remove PDF metadata |
| `use_jpeg_for_png` | Convert PNG images to JPEG |
| `image_compress` | Enable embedded image compression |
| `downsample` | Enable image downsampling |
| `max_width` | Maximum image width |
| `max_height` | Maximum image height |
| `jpeg_quality` | JPEG compression quality |

These options allow consumers to balance PDF file size and image quality according to their requirements.

## API

PDF Shredder exposes a core optimization function and a WebAssembly-compatible interface.

### Core Rust API

```rust
pub fn optimize_pdf(
    optimizer: OptimizerOptions
) -> Result<Vec<u8>, String>
```

The core function accepts an `OptimizerOptions` configuration and returns the optimized PDF as a byte vector.

### WebAssembly API

```rust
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
) -> Result<Vec<u8>, JsValue>
```

The WebAssembly function acts as an adapter between JavaScript and the core Rust optimization engine. It constructs the `OptimizerOptions` configuration, invokes `optimize_pdf()`, and converts any optimization error into a JavaScript-compatible error value.

### Parameters

| Parameter | Type | Description |
|---|---|---|
| `file_stream` | `Vec<u8>` | Input PDF data |
| `remove_metadata` | `bool` | Remove PDF metadata |
| `use_jpeg_for_png` | `bool` | Convert embedded PNG images to JPEG |
| `image_compress` | `bool` | Enable image compression |
| `downsample` | `bool` | Enable image downsampling |
| `max_width` | `u32` | Maximum image width |
| `max_height` | `u32` | Maximum image height |
| `jpeg_quality` | `u8` | JPEG compression quality |

### Return Values

**Core Rust API:**

- `Ok(Vec<u8>)` — Optimized PDF bytes.
- `Err(String)` — Optimization error message.

**WebAssembly API:**

- `Ok(Vec<u8>)` — Optimized PDF bytes, exposed to JavaScript as a `Uint8Array`.
- `Err(JsValue)` — JavaScript-compatible error.

## Architecture

The project separates the PDF optimization engine from its WebAssembly interface.

```text
        JavaScript Application
                 |
                 v
          WebAssembly API
        compress_pdf_wasm()
                 |
                 v
          OptimizerOptions
                 |
                 v
           optimize_pdf()
                 |
                 v
         PDF Optimization
                 |
                 v
          Optimized PDF
             Bytes
```

This separation allows the core optimization logic to be reused independently of the WebAssembly interface.

## Building WebAssembly

Install the required tools:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

Build the WebAssembly package:

```bash
wasm-pack build --target bundler
```

The generated package can then be integrated into a JavaScript or frontend application.

## Example Results

Compression results depend on the PDF's content, embedded images, and selected compression settings.

An example from testing:

| Configuration | Original Size | Compressed Size |
|---|---:|---:|
| Image compression and downsampling | 3 MB | ~900 KB |

The result represents approximately **70% file size reduction**.

Note: Higher compression may introduce some image quality loss. Choose image dimensions and JPEG quality according to your requirements.

## Design Goals

PDF Shredder was built with a few core principles:

- Keep PDF processing independent of external executables.
- Avoid unnecessary disk operations.
- Make the compression engine reusable as a Rust library.
- Support browser integration through WebAssembly.
- Provide configurable compression rather than enforcing a single compression profile.

## License

PDF Shredder is licensed under the [MIT License](LICENSE).

Copyright (c) 2026 Iqbal Hossain

See the [LICENSE](LICENSE) file for details.
