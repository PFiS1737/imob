use image::ImageFormat;
use imob::{
    backends::{Gilbert, GilbertOffset, Shuffle, TransformBackend},
    types::TransformMode,
};
use js_sys::Uint8Array;
use serde::Deserialize;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

#[derive(Tsify, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
enum OutputFormat {
    #[default]
    Png,
    Jpeg,
    WebP,
    Bmp,
    Gif,
}

impl From<OutputFormat> for ImageFormat {
    fn from(value: OutputFormat) -> Self {
        match value {
            OutputFormat::Png => Self::Png,
            OutputFormat::Jpeg => Self::Jpeg,
            OutputFormat::WebP => Self::WebP,
            OutputFormat::Bmp => Self::Bmp,
            OutputFormat::Gif => Self::Gif,
        }
    }
}

#[derive(Tsify, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Encrypt,
    Decrypt,
}

impl From<Mode> for TransformMode {
    fn from(value: Mode) -> Self {
        match value {
            Mode::Encrypt => TransformMode::Encrypt,
            Mode::Decrypt => TransformMode::Decrypt,
        }
    }
}

#[derive(Tsify, Deserialize, Default)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "snake_case")]
pub struct Options {
    format: OutputFormat,
    #[serde(flatten)]
    backend: Backend,
}

#[derive(Tsify, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(tag = "backend", content = "options")]
#[serde(rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum Backend {
    Gilbert {
        #[serde(default)]
        offset: Option<usize>,
        #[serde(default)]
        ratio: Option<f64>,
    },
    Shuffle {
        password: String,
        #[serde(default)]
        block_size: Option<u32>,
    },
}

impl Default for Backend {
    fn default() -> Self {
        Self::Gilbert {
            offset: None,
            ratio: None,
        }
    }
}

#[wasm_bindgen]
pub fn transform(
    mode: Ts<Mode>,
    input: Uint8Array,
    options: Option<Ts<Options>>,
) -> Result<Uint8Array, JsError> {
    let mode = mode.to_rust()?;

    let options = options
        .map(|e| e.to_rust())
        .transpose()?
        .unwrap_or_default();

    let mut input_bytes = vec![0; input.length() as usize];
    input.copy_to(&mut input_bytes);

    let mut backend: Box<dyn TransformBackend> = match options.backend {
        Backend::Gilbert { offset, ratio } => Box::new(Gilbert::new(
            offset
                .map(GilbertOffset::Pixels)
                .or_else(|| ratio.map(GilbertOffset::Ratio)),
        )),
        Backend::Shuffle {
            password,
            block_size,
        } => Box::new(Shuffle::new(password, block_size)),
    };

    let output = imob::transform(
        &input_bytes,
        mode.into(),
        options.format.into(),
        backend.as_mut(),
    )
    .map_err(|err| JsError::new(&err.to_string()))?;

    Ok(Uint8Array::new_from_slice(&output))
}
