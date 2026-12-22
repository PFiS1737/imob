use std::path::PathBuf;

use clap::{
    Parser, ValueEnum,
    builder::{Styles, styling::AnsiColor},
};
use imob::types::TransformMode;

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

    /// Backend to use for the transformation
    #[arg(
        short,
        long,
        default_value = "gilbert",
        requires_if("shuffle", "password")
    )]
    pub backend: Backend,

    /// Output image path (respect the extension)
    #[arg(short, long, default_value = "output.png")]
    pub output: PathBuf,

    /// Specify the absolute pixel offset
    #[arg(long, conflicts_with = "ratio")]
    pub offset: Option<usize>,

    /// Specify the offset ratio of total pixels (0 to 1)
    #[arg(long, conflicts_with = "offset")]
    pub ratio: Option<f64>,

    /// Password used to generate the block permutation
    #[arg(long)]
    pub password: Option<String>,

    /// Size of each square block in pixels
    #[arg(long, default_value_t = 8)]
    pub block_size: u32,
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

#[derive(Clone, ValueEnum)]
pub enum Backend {
    /// Gilbert curve transformation
    Gilbert,
    /// Shuffle transformation
    Shuffle,
}

impl From<Mode> for TransformMode {
    fn from(value: Mode) -> Self {
        match value {
            Mode::Encrypt => TransformMode::Encrypt,
            Mode::Decrypt => TransformMode::Decrypt,
        }
    }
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
