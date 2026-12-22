mod cli;
mod input;

use std::fs;

use anyhow::Result;
use clap::Parser;
use image::ImageFormat;
use imob::{
    backends::{Gilbert, TransformBackend},
    transform,
};

use crate::cli::{Backend, Cli};

fn main() -> Result<()> {
    let cli = Cli::parse();

    let buffer = cli.input.read()?;

    let mut backend: Box<dyn TransformBackend> = match cli.backend {
        Backend::Gilbert => Box::new(Gilbert::new((&cli).into())),
    };

    let buffer = transform(
        &buffer,
        cli.mode.into(),
        ImageFormat::from_path(&cli.output)?,
        backend.as_mut(),
    )?;

    fs::write(&cli.output, buffer)?;

    println!("{}", cli.output.display());

    Ok(())
}
