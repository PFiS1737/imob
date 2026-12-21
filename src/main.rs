#![feature(more_float_constants)]

mod cli;
mod gilbert;
mod image;
mod transform;
mod vec2;

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::Result;
use clap::Parser;

use crate::{
    cli::Cli,
    gilbert::gilbert_curve,
    image::{decode_image, encode_png},
    transform::{TransformMode, get_offset, transform_rgba},
};

fn main() -> Result<()> {
    let cli = Cli::parse();

    let buffer = fs::read(&cli.input)?;

    let rgba = decode_image(&buffer)?;
    let (width, height) = rgba.dimensions();

    let offset = get_offset(width, height, cli.offset, cli.ratio)?;
    let curve = gilbert_curve(width, height)?;
    let rgba = transform_rgba(rgba.as_raw(), &curve, offset, cli.mode)?;

    let buffer = encode_png(rgba, width, height)?;
    let output = cli
        .output
        .unwrap_or_else(|| default_output_path(&cli.input, cli.mode));

    fs::write(&output, buffer)?;

    println!(" Input : {}", cli.input.display());
    println!("Output : {}", output.display());
    println!("  Size : {width}x{height}");
    println!("Offset : {offset}");

    Ok(())
}

fn default_output_path(input: &Path, mode: TransformMode) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new(""));

    let stem = input
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("output");

    parent.join(format!(
        "{stem}{}.png",
        if mode == TransformMode::Encrypt {
            "_encrypted"
        } else {
            "_decrypted"
        }
    ))
}
