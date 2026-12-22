use image::ImageFormat;
use js_sys::Uint8Array;
use serde::{Deserialize, Serialize};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

#[derive(Tsify, Deserialize)]
#[serde(rename_all = "lowercase")]
enum OutputFormat {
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
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct TransformOptions {
    format: OutputFormat,
    #[serde(default)]
    ratio: Option<f64>,
    #[serde(default)]
    offset: Option<u32>,
}

#[derive(Tsify, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformResult {
    #[serde(with = "serde_bytes")]
    #[tsify(type = "Uint8Array")]
    data: Vec<u8>,
    offset: u32,
}

pub fn transform(
    input: Uint8Array,
    mode: imob::TransformMode,
    options: Ts<TransformOptions>,
) -> Result<Ts<TransformResult>, JsError> {
    let options = options.to_rust()?;

    if options.ratio.is_some() && options.offset.is_some() {
        return Err(JsError::new("`ratio` and `offset` cannot be used together"));
    }
    if let Some(ratio) = options.ratio
        && (!ratio.is_finite() || !(0.0..1.0).contains(&ratio))
    {
        return Err(JsError::new("ratio must be finite and in the range [0, 1)"));
    }

    let mut input_bytes = vec![0; input.length() as usize];
    input.copy_to(&mut input_bytes);

    let (output, offset) = imob::transform(&input_bytes, imob::TransformOptions {
        mode,
        format: options.format.into(),
        ratio: options.ratio,
        offset: options.offset,
    })
    .map_err(|err| JsError::new(&err.to_string()))?;

    let result = TransformResult {
        data: output,
        offset,
    };

    // NOTE: Don't use 'result.into_ts()', it use a JSON compatible serializer,
    //       which serialize 'with = serde_bytes' into Array instead of Uint8Array.
    Ok(Ts::new_unchecked(serde_wasm_bindgen::to_value(&result)?))
}

#[wasm_bindgen]
pub fn encrypt(
    input: Uint8Array,
    options: Ts<TransformOptions>,
) -> Result<Ts<TransformResult>, JsError> {
    transform(input, imob::TransformMode::Encrypt, options)
}

#[wasm_bindgen]
pub fn decrypt(
    input: Uint8Array,
    options: Ts<TransformOptions>,
) -> Result<Ts<TransformResult>, JsError> {
    transform(input, imob::TransformMode::Decrypt, options)
}
