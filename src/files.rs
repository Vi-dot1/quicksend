use std::{env, fs, os::unix::fs::symlink, path::Path};

use anyhow::{Ok, anyhow, bail, ensure};
use dirs;

fn check_current_config() -> anyhow::Result<()> {
    let config_path = dirs::config_local_dir()
        .ok_or_else(|| anyhow!("Could not find local config folder!"))?
        .join("quicksend/credLink.json");

    ensure!(
        config_path.exists(),
        anyhow!("Please load a json file with proper credentials with --load PATH")
    );

    Ok(())
}

fn add_config_file(path: &Path) -> anyhow::Result<()> {
    let config_path = dirs::config_local_dir()
        .ok_or_else(|| anyhow!("Could not find local config folder!"))?
        .join("quicksend/credLink.json");

    let extension_error = || anyhow!("Invalid file extension, must be .json");
    let ext = path
        .extension()
        .ok_or_else(extension_error)?
        .to_str()
        .ok_or_else(extension_error)?;
    ensure!(ext == "json", extension_error());

    // 99% sure everything this could run on will be unix based
    if env::consts::OS == "windows" {
        // Flojera
        bail!("Switch to linux, at least until I check how to manage symlinks with some care");
    }
    symlink(path, config_path)?;
    Ok(())
}
