// @ts-check
//

import fs from "node:fs";
import { execSync } from 'node:child_process';
import arg from "arg"
import toml from "toml"

const args = arg({
  '--kill': Boolean,
  '--config': String,
});

// Kill existing tmux sessions (if requested)
if (args['--kill']) {
  execSync('tmux kill-server');
}


// Read the TOML file
const tomlData = fs.readFileSync('config.toml', 'utf8');

// Parse the TOML data
const config = toml.parse(tomlData);


// Iterate over the projects
for (const projectName in config) {
  if (Object.prototype.hasOwnProperty.call(config, projectName)) {
    const project = config[projectName];
    const { path, panes } = project;

    // Construct the tmux command
    let tmuxCommand = `tmux new-session -d -s "${projectName}" -c "${path}"`;

    // Add panes if provided
    if (panes && Array.isArray(panes) && panes.length > 0) {
      panes.forEach((pane) => {
        tmuxCommand += `; split-window -h -c "${path}" -t "${projectName}" ${pane}`;
      });
    }

    // Start tmux with the specified session and panes
    execSync(tmuxCommand);
  }
}

