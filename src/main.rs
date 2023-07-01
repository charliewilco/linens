use std::env;
use std::fs;
use toml;

fn main() {
	// Read the TOML file
	let toml_data = if let Some(custom_config_path) = env::args().nth(1) {
		fs::read_to_string(custom_config_path).expect("Failed to read custom TOML file")
	} else {
		let home_dir = env::var("HOME").expect("Failed to get home directory");
		let home_toml_path = format!("{}/linens.toml", home_dir);
		fs::read_to_string(home_toml_path).expect("Failed to read home TOML file")
	};

	// Parse the TOML data
	match toml::from_str::<toml::Value>(&toml_data) {
		Ok(config) => {
			// Iterate over the projects
			if let Some(projects) = config.as_table() {
				for (project_name, project) in projects {
					if let Some(project_table) = project.as_table() {
						let path = project_table
							.get("path")
							.and_then(|value| value.as_str())
							.expect("Invalid or missing 'path' value in TOML");

						let windows = project_table
                            .get("windows")
                            .and_then(|value| value.as_array())
                            .map(|values| {
                                values
                                    .iter()
                                    .map(|value| {
                                        value
                                            .as_array()
                                            .expect("Invalid value in 'windows' array in TOML")
                                            .iter()
                                            .map(|command| {
                                                command
                                                    .as_str()
                                                    .expect("Invalid command value in 'windows' array in TOML")
                                                    .to_string()
                                            })
                                            .collect::<Vec<String>>()
                                    })
                                    .collect::<Vec<Vec<String>>>()
                            })
                            .unwrap_or_default();

						// Construct the tmux command
						let mut tmux_command =
							format!("tmux new-session -d -s {} -c {}", project_name, path);

						// Add windows if provided
						for window in windows {
							for pane in window {
								tmux_command.push_str(&format!(
									"; split-window -h -c {} -t {} '{}'",
									path, project_name, pane
								));
							}
						}

						// Start tmux with the specified session and windows
						std::process::Command::new("sh")
							.arg("-c")
							.arg(&tmux_command)
							.output()
							.expect("Failed to start tmux");
					}
				}
			}
		}
		Err(err) => {
			println!("Failed to parse TOML data:\n{}", toml_data);
			println!("Error: {}", err);
		}
	}
}
