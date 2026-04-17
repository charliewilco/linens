mod cli;
mod config;
mod error;
mod execution;

use std::process;

use clap::Parser;

use crate::cli::{Cli, Commands};
use crate::config::Workspace;
use crate::error::LinensError;

fn main() {
	if let Err(err) = run() {
		eprintln!("{err}");
		process::exit(1);
	}
}

fn run() -> Result<(), LinensError> {
	let cli = Cli::parse();

	match cli.command {
		Commands::Start(args) => {
			let workspace = Workspace::resolve(args.project.as_deref(), args.file.as_deref())?;

			if execution::tmux::is_available() {
				execution::tmux::start(&workspace, args.fresh, args.detached)?;
			} else {
				eprintln!("tmux not found, falling back to a simple shell workspace.");
				execution::shell::start(&workspace)?;
			}
		}
	}

	Ok(())
}
