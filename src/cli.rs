use std::path::PathBuf;

use clap::{
    Parser, ValueEnum,
    builder::{Styles, styling::AnsiColor},
};
use imob::TransformMode;

use crate::input::Input;

#[derive(Parser)]
#[command(name = env!("CARGO_BIN_NAME"), version, about, long_about = None)]
#[command(arg_required_else_help = true)]
#[command(styles = get_styles())]
pub struct Cli {
    /// Transform mode
    pub mode: Mode,

    /// Input image path or URL
    pub input: Input,

    /// Output image path (respect the extension)
    #[arg(short, long, default_value = "output.png")]
    pub output: PathBuf,

    /// Specify the absolute pixel offset
    #[arg(long, conflicts_with = "ratio")]
    pub offset: Option<u32>,

    /// Specify the offset ratio of total pixels (0 to 1)
    #[arg(long, conflicts_with = "offset", value_parser = parse_ratio)]
    pub ratio: Option<f64>,
}

#[derive(Clone, ValueEnum)]
pub enum Mode {
    /// Encrypt the image
    #[value(aliases = ["enc", "e"])]
    Encrypt,

    /// Decrypt the image
    #[value(aliases = ["dec", "d"])]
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

fn parse_ratio(value: &str) -> Result<f64, String> {
    let ratio = value
        .parse::<f64>()
        .map_err(|_| "not a valid number".to_owned())?;

    if !ratio.is_finite() || !(0.0..1.0).contains(&ratio) {
        return Err("must be between 0 (inclusive) and 1 (exclusive)".to_owned());
    }

    Ok(ratio)
}

fn get_styles() -> Styles {
    Styles::styled()
        .header(AnsiColor::Yellow.on_default().bold().underline())
        .usage(AnsiColor::Yellow.on_default().bold().underline())
        .valid(AnsiColor::Green.on_default().bold().underline())
        .invalid(AnsiColor::Red.on_default().bold())
        .placeholder(AnsiColor::White.on_default())
        .error(AnsiColor::Red.on_default().bold())
        .literal(AnsiColor::Green.on_default())
        .context(AnsiColor::Cyan.on_default())
        .context_value(AnsiColor::Magenta.on_default())
}
