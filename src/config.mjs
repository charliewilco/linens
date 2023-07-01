// @ts-check
import fs from "node:fs";
import os from "node:os";

/**
 * @param {string} customConfigPath 
 */
export function getTOMLData(customConfigPath) {
	let tomlData;
	if (customConfigPath) {
		tomlData = fs.readFileSync(customConfigPath, "utf8");
	} else {
		// Read the linens.toml file from the user's home directory
		const homeDir = os.homedir();
		const homeTomlPath = `${homeDir}/linens.toml`;
		try {
			tomlData = fs.readFileSync(homeTomlPath, "utf8");
		} catch (error) {
			console.error(`Failed to read ${homeTomlPath}: ${error.message}`);
			process.exit(1);
		}
	}


	return tomlData;
}
