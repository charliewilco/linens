use std::env;
use std::process::{Command, Stdio};

use crate::config::{Task, Workspace};
use crate::error::LinensError;

pub fn is_available() -> bool {
	Command::new("tmux")
		.arg("-V")
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status()
		.is_ok()
}

pub fn start(workspace: &Workspace, fresh: bool, detached: bool) -> Result<(), LinensError> {
	if fresh {
		let _ = Command::new("tmux")
			.args(["kill-session", "-t", &workspace.name])
			.stdout(Stdio::null())
			.stderr(Stdio::null())
			.status();
	}

	if has_session(&workspace.name)? {
		if detached {
			return Ok(());
		}
		return attach(&workspace.name);
	}

	if workspace.tasks.is_empty() {
		new_session(&workspace.name, &workspace.root, "shell")?;
	} else {
		let first = &workspace.tasks[0];
		new_session(&workspace.name, &first.dir, &first.name)?;
		send_commands(&workspace.name, first)?;
		for task in workspace.tasks.iter().skip(1) {
			new_window(&workspace.name, task)?;
		}
	}

	if !detached {
		attach(&workspace.name)?;
	}

	Ok(())
}

fn has_session(name: &str) -> Result<bool, LinensError> {
	let status = Command::new("tmux")
		.args(["has-session", "-t", name])
		.stdout(Stdio::null())
		.stderr(Stdio::null())
		.status()?;
	Ok(status.success())
}

fn new_session(name: &str, root: &std::path::Path, window_name: &str) -> Result<(), LinensError> {
	let status = Command::new("tmux")
		.args(["new-session", "-d", "-s", name, "-n", window_name, "-c"])
		.arg(root)
		.status()?;
	if status.success() {
		Ok(())
	} else {
		Err(LinensError::Command(format!(
			"unable to create tmux session '{name}'"
		)))
	}
}

fn new_window(session: &str, task: &Task) -> Result<(), LinensError> {
	let status = Command::new("tmux")
		.args(["new-window", "-t", session, "-n", &task.name, "-c"])
		.arg(&task.dir)
		.status()?;
	if !status.success() {
		return Err(LinensError::Command(format!(
			"unable to create tmux window '{}'",
			task.name
		)));
	}
	send_commands(session, task)
}

fn send_commands(session: &str, task: &Task) -> Result<(), LinensError> {
	if task.run.is_empty() {
		return Ok(());
	}

	let target = format!("{session}:{}", task.name);
	for command in &task.run {
		let status = Command::new("tmux")
			.args(["send-keys", "-t", &target, command, "C-m"])
			.status()?;
		if !status.success() {
			return Err(LinensError::Command(format!(
				"unable to run task command in '{}'",
				task.name
			)));
		}
	}
	Ok(())
}

fn attach(name: &str) -> Result<(), LinensError> {
	let in_tmux = env::var_os("TMUX").is_some();
	let status = if in_tmux {
		Command::new("tmux")
			.args(["switch-client", "-t", name])
			.status()?
	} else {
		Command::new("tmux")
			.args(["attach-session", "-t", name])
			.status()?
	};

	if status.success() {
		Ok(())
	} else {
		Err(LinensError::Command(format!(
			"unable to attach to tmux session '{name}'"
		)))
	}
}
