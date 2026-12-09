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
    /// Compute the prefix of one indentation level.
    pub fn indent_prefix(&self) -> String {
        if self.hard_tabs {
            "\t".to_owned()
        } else {
            " ".repeat(self.tab_spaces)
        }
    }

    /// Measure leading spaces and tabs in columns, starting at column zero.
    /// Tabs advance to the next tab stop in either indentation mode.
    pub fn count_indent_width(&self, text: &str) -> usize {
        let mut columns = 0;
        for byte in text.bytes() {
            match byte {
                b' ' => columns += 1,
                b'\t' => {
                    if self.tab_spaces > 0 {
                        columns += self.tab_spaces - columns % self.tab_spaces;
                    }
                }
                _ => break,
            }
        }
        columns
    }

    /// Read the effective `rustfmt` settings for this source path.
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

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn count_indent_width_uses_the_configured_tab_stops() {
        for hard_tabs in [false, true] {
            let config = Config {
                tab_spaces: 8,
                hard_tabs,
                ..Config::default()
            };
            assert_eq!(config.count_indent_width(""), 0);
            assert_eq!(config.count_indent_width("   "), 3);
            assert_eq!(config.count_indent_width("  \t\t  #[spec(pure)]"), 18);
        }
        let config = Config {
            tab_spaces: 0,
            ..Config::default()
        };
        assert_eq!(config.count_indent_width(" \t "), 2);
    }
}
