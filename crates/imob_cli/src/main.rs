mod cli;
mod input;

use std::fs;

use anyhow::Result;
use clap::Parser;
use image::ImageFormat;
use imob::{TransformOptions, transform};

use crate::cli::Cli;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let buffer = cli.input.read()?;

    let (buffer, offset) = transform(&buffer, TransformOptions {
        mode: cli.mode.into(),
        format: ImageFormat::from_path(&cli.output)?,
        ratio: cli.ratio,
        offset: cli.offset,
    })?;

    fs::write(&cli.output, buffer)?;

    println!(" Input : {}", cli.input);
    println!("Output : {}", cli.output.display());
    println!("Offset : {offset}");

    Ok(())
}
