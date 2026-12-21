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
    transform::{check_size, get_offset, transform_rgba},
};

fn main() -> Result<()> {
    let cli = Cli::parse();

    let buffer = cli.input.read()?;

    let image = decode_image(&buffer)?;

    let (width, height) = image.dimensions();
    let size = check_size(width, height)?;
    let offset = get_offset(size, cli.offset, cli.ratio)?;
    let curve = gilbert_curve(width, height)?;

    let image = transform_rgba(&curve, image, offset, cli.mode)?;

    let buffer = encode_png(image, &cli.output)?;

    fs::write(&cli.output, buffer)?;

    println!(" Input : {}", cli.input);
    println!("Output : {}", cli.output.display());
    println!("  Size : {width}x{height}");
    println!("Offset : {offset}");

    Ok(())
}
