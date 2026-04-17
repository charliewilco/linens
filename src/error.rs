use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum LinensError {
	Io(std::io::Error),
	Toml(toml::de::Error),
	Config(String),
	Command(String),
}

impl Display for LinensError {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Io(err) => write!(f, "I/O error: {err}"),
			Self::Toml(err) => write!(f, "Invalid TOML configuration: {err}"),
			Self::Config(msg) => write!(f, "Configuration error: {msg}"),
			Self::Command(msg) => write!(f, "Command failed: {msg}"),
		}
	}
}

impl std::error::Error for LinensError {}

impl From<std::io::Error> for LinensError {
	fn from(value: std::io::Error) -> Self {
		Self::Io(value)
	}
}

impl From<toml::de::Error> for LinensError {
	fn from(value: toml::de::Error) -> Self {
		Self::Toml(value)
	}
}
