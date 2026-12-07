use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use serde::{Deserialize, Serialize};

/// Configuration for formatting behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Maximum line width for spec attributes
    pub max_width: usize,

    /// Use a tab for each indentation level.
    #[serde(default)]
    pub hard_tabs: bool,

    /// Width of one indentation level in columns
    pub tab_spaces: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_width: 100,
            hard_tabs: false,
            tab_spaces: 4,
        }
    }
}

impl Config {
    pub(crate) fn nested_indent(&self, prefix: &str) -> String {
        let mut indent = prefix.to_owned();
        if self.hard_tabs {
            indent.push('\t');
        } else {
            indent.extend(std::iter::repeat_n(' ', self.tab_spaces));
        }
        indent
    }

    /// Read the effective rustfmt settings for this source path.
    pub fn for_file(path: &Path) -> Result<Self, ConfigError> {
        let output = Command::new("rustfmt")
            .args(["--print-config", "current", "--"])
            .arg(path)
            .output()
            .map_err(|source| ConfigError::Run {
                path: path.to_owned(),
                source,
            })?;
        if !output.status.success() {
            return Err(ConfigError::Status {
                path: path.to_owned(),
                status: output.status,
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        toml::from_slice(&output.stdout).map_err(|source| ConfigError::Parse {
            path: path.to_owned(),
            source,
        })
    }

    /// Generate a default configuration file content
    pub fn default_toml() -> String {
        toml::to_string_pretty(&Self::default()).unwrap_or_default()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("could not run rustfmt for {path}: {source}")]
    Run {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("rustfmt configuration lookup for {path} failed ({status}): {stderr}")]
    Status {
        path: PathBuf,
        status: ExitStatus,
        stderr: String,
    },

    #[error("invalid rustfmt configuration output for {path}: {source}")]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
}
