#![feature(more_float_constants)]

mod cli;
mod gilbert;
mod image;
mod input;
mod transform;
mod vec2;

use std::fs;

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

    let buffer = cli.input.read()?;

    let rgba = decode_image(&buffer)?;
    let (width, height) = rgba.dimensions();

    let offset = get_offset(width, height, cli.offset, cli.ratio)?;
    let curve = gilbert_curve(width, height)?;
    let rgba = transform_rgba(rgba.as_raw(), &curve, offset, cli.mode)?;

    let buffer = encode_png(rgba, width, height)?;
    let output = cli.output.unwrap_or_else(|| {
        cli.input.output_dir().join(format!(
            "{}{}.png",
            cli.input.stem(),
            if cli.mode == TransformMode::Encrypt {
                "_encrypted"
            } else {
                "_decrypted"
            }
        ))
    });

    fs::write(&output, buffer)?;

    println!(" Input : {}", cli.input);
    println!("Output : {}", output.display());
    println!("  Size : {width}x{height}");
    println!("Offset : {offset}");

    Ok(())
}
