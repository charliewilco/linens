use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::LinensError;

#[derive(Debug, Clone)]
pub struct Workspace {
	pub name: String,
	pub root: PathBuf,
	pub tasks: Vec<Task>,
}

#[derive(Debug, Clone)]
pub struct Task {
	pub name: String,
	pub dir: PathBuf,
	pub run: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct FileConfig {
	workspace: Option<WorkspaceConfig>,
	#[serde(default)]
	task: Vec<TaskConfig>,
}

#[derive(Debug, Deserialize)]
struct WorkspaceConfig {
	name: Option<String>,
	root: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TaskConfig {
	name: Option<String>,
	dir: Option<String>,
	#[serde(default)]
	run: Vec<String>,
}

impl Workspace {
	pub fn resolve(
		project: Option<&str>,
		explicit_file: Option<&Path>,
	) -> Result<Self, LinensError> {
		let cwd = env::current_dir()?;
		let config_path = match explicit_file {
			Some(path) => Some(path.to_path_buf()),
			None => ["linens.toml", ".linens.toml"]
				.into_iter()
				.map(|entry| cwd.join(entry))
				.find(|path| path.is_file()),
		};

		if let Some(path) = config_path {
			let content = fs::read_to_string(&path)?;
			let parsed: FileConfig = toml::from_str(&content)?;
			Self::from_config(parsed, project, &cwd)
		} else {
			Ok(Self::inferred(project, &cwd))
		}
	}

	fn from_config(
		parsed: FileConfig,
		project: Option<&str>,
		cwd: &Path,
	) -> Result<Self, LinensError> {
		let default_name = cwd
			.file_name()
			.and_then(|s| s.to_str())
			.unwrap_or("workspace")
			.to_owned();

		let name = project
			.map(ToOwned::to_owned)
			.or_else(|| parsed.workspace.as_ref().and_then(|w| w.name.clone()))
			.unwrap_or(default_name);

		let root_raw = parsed
			.workspace
			.as_ref()
			.and_then(|w| w.root.clone())
			.unwrap_or_else(|| cwd.to_string_lossy().to_string());

		let root = normalize_path(cwd, &root_raw)?;

		let tasks = parsed
			.task
			.into_iter()
			.enumerate()
			.map(|(idx, task)| {
				let task_name = task.name.unwrap_or_else(|| format!("task-{}", idx + 1));
				let dir_raw = task.dir.unwrap_or_else(|| ".".to_string());
				let dir = normalize_path(&root, &dir_raw)?;
				Ok(Task {
					name: task_name,
					dir,
					run: task.run,
				})
			})
			.collect::<Result<Vec<_>, LinensError>>()?;

		Ok(Self { name, root, tasks })
	}

	fn inferred(project: Option<&str>, cwd: &Path) -> Self {
		let name = project
			.map(ToOwned::to_owned)
			.or_else(|| {
				cwd.file_name()
					.and_then(|s| s.to_str())
					.map(ToOwned::to_owned)
			})
			.unwrap_or_else(|| "workspace".to_string());

		Self {
			name,
			root: cwd.to_path_buf(),
			tasks: Vec::new(),
		}
	}
}

fn normalize_path(base: &Path, value: &str) -> Result<PathBuf, LinensError> {
	let expanded = expand_home(value)?;
	let path = PathBuf::from(expanded);
	if path.is_absolute() {
		Ok(path)
	} else {
		Ok(base.join(path))
	}
}

fn expand_home(value: &str) -> Result<String, LinensError> {
	if value == "~" {
		let home = env::var("HOME")
			.map_err(|_| LinensError::Config("HOME is not set while expanding '~'".to_string()))?;
		return Ok(home);
	}

	if let Some(rest) = value.strip_prefix("~/") {
		let home = env::var("HOME")
			.map_err(|_| LinensError::Config("HOME is not set while expanding '~/'".to_string()))?;
		return Ok(format!("{home}/{rest}"));
	}

	Ok(value.to_string())
}
