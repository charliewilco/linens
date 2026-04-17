use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "linens")]
#[command(about = "Reset and start project workspaces")]
pub struct Cli {
	#[command(subcommand)]
	pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
	/// Start a workspace
	Start(StartArgs),
}

#[derive(Debug, Args)]
pub struct StartArgs {
	/// Optional project name override
	pub project: Option<String>,

	/// Kill and recreate the workspace session first
	#[arg(long)]
	pub fresh: bool,

	/// Leave the workspace detached (tmux only)
	#[arg(long)]
	pub detached: bool,

	/// Explicit config file path
	#[arg(long)]
	pub file: Option<PathBuf>,
}
