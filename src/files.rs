use std::{
    env,
    fs::{self, canonicalize},
    path::{Path, PathBuf},
};

#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(windows)]
use std::os::windows::fs::symlink_file as symlink;

use anyhow::{anyhow, ensure};
use dirs;

const CREDENTIALS_SYMLINK_NAME: &str = "creds.json";
const CONFIG_FOLDER_NAME: &str = "quicksend";

fn config_dir() -> anyhow::Result<PathBuf> {
    let config_path = dirs::config_local_dir()
        .ok_or_else(|| anyhow!("Could not find local config folder!"))?
        .join(CONFIG_FOLDER_NAME);

    // I'm conscious this is not idiomatic, the function is both handling the creation of the config dir and its return
    // but I'm not segregating a single line of code to a whole new function, OK?
    fs::create_dir_all(&config_path)?;

    Ok(config_path)
}

fn create_cred_file() -> anyhow::Result<()> {
    Ok(())
}

pub fn cred_file_path() -> anyhow::Result<PathBuf> {
    let path = config_dir()?.join(CREDENTIALS_SYMLINK_NAME);
    ensure!(
        path.exists(),
        "Please set a json file with proper credentials with --load PATH or --use PATH"
    );
    Ok(path)
}

fn check_current_config() -> anyhow::Result<()> {
    let cred_path = cred_file_path()?;
    ensure!(
        cred_path.exists(),
        "Please set a json file with proper credentials with --load PATH or --use PATH"
    );
    Ok(())
}

pub fn del_current_config() -> anyhow::Result<()> {
    let cred_path = cred_file_path()?;
    if cred_path.exists() {
        fs::remove_file(cred_path)?;
    }
    Ok(())
}

pub fn add_config_file(path: PathBuf) -> anyhow::Result<()> {
    let cred_path = cred_file_path()?;

    let extension_error = || anyhow!("Invalid file extension, must be .json");

    // Just to get the extension...
    let ext = path
        .extension()
        .ok_or_else(extension_error)?
        .to_str()
        .ok_or_else(extension_error)?;
    ensure!(ext == "json", extension_error());

    del_current_config()?;

    // Note: windows symlink_file is imported here as just symlink
    symlink(canonicalize(path)?, cred_path)?;
    Ok(())
}
