use std::{fmt::Display, fs, path::PathBuf, str::FromStr};

use anyhow::{Context, Result, bail};
use url::Url;

#[derive(Debug, Clone)]
pub enum Input {
    File(PathBuf),
    Url(Url),
}

impl FromStr for Input {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        if raw.starts_with("http://") || raw.starts_with("https://") {
            let url = Url::parse(raw).with_context(|| format!("invalid URL: {raw}"))?;
            Ok(Input::Url(url))
        } else {
            Ok(Input::File(PathBuf::from(raw)))
        }
    }
}

impl Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Input::File(path) => write!(f, "{}", path.display()),
            Input::Url(url) => write!(f, "{}", url),
        }
    }
}

impl Input {
    pub fn read(&self) -> Result<Vec<u8>> {
        match self {
            Input::File(path) => {
                fs::read(path).with_context(|| format!("failed to read {}", path.display()))
            },
            Input::Url(url) => {
                let res = ureq::get(url.as_str())
                    .call()
                    .with_context(|| format!("failed to fetch {url}"))?;

                let status = res.status();
                if !status.is_success() {
                    bail!("unexpected HTTP status {status}");
                }

                Ok(res.into_body().read_to_vec()?)
            },
        }
    }
}
