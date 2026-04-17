use std::env;
use std::process::{Command, Stdio};

use crate::config::Workspace;
use crate::error::LinensError;

pub fn start(workspace: &Workspace) -> Result<(), LinensError> {
	if !workspace.tasks.is_empty() {
		eprintln!(
			"simple shell mode does not run configured tasks yet; starting an interactive shell in {}",
			workspace.root.display()
		);
	}

	let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
	let status = Command::new(shell)
		.current_dir(&workspace.root)
		.stdin(Stdio::inherit())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.status()?;

	if status.success() {
		Ok(())
	} else {
		Err(LinensError::Command(
			"interactive shell exited with a non-zero status".to_string(),
		))
	}
}
