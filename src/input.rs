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

    pub fn stem(&self) -> String {
        match self {
            Input::File(p) => p
                .file_stem()
                .and_then(|v| v.to_str())
                .unwrap_or("output")
                .to_string(),
            Input::Url(u) => u
                .path_segments()
                .and_then(|mut s| s.next_back())
                .and_then(|seg| {
                    PathBuf::from(seg)
                        .file_stem()
                        .and_then(|v| v.to_str())
                        .map(str::to_string)
                })
                .unwrap_or_else(|| "output".to_string()),
        }
    }

    pub fn output_dir(&self) -> PathBuf {
        match self {
            Input::File(p) => p
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(".")),
            Input::Url(_) => PathBuf::from("."),
        }
    }
}
