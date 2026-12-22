use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(windows)]
use std::os::windows::fs::symlink_file as symlink;

use anyhow::{anyhow, ensure};
use dirs;

const CREDENTIALS_SYMLINK_NAME: &str = "creds.json";

fn make_path_absolute(mut path: PathBuf) -> anyhow::Result<PathBuf> {
    if !path.is_absolute() {
        path = env::current_dir()?.join(path);
    }
    Ok(path)
}

fn config_dir() -> anyhow::Result<PathBuf> {
    let config_path = dirs::config_local_dir()
        .ok_or_else(|| anyhow!("Could not find local config folder!"))?
        .join("quicksend");

    // I'm conscious this is not idiomatic, the function is both handling the creation of the config dir and its return
    // but I'm not segregating a single line of code to a whole new function, OK?
    fs::create_dir_all(&config_path)?;

    Ok(config_path.join("creds.json"))
}

fn cred_file_path() -> anyhow::Result<PathBuf> {
    let config_path = config_dir()?.join(CREDENTIALS_SYMLINK_NAME);
    Ok(config_path)
}

fn check_current_config() -> anyhow::Result<()> {
    let config_path = cred_file_path()?;
    ensure!(
        config_path.exists(),
        anyhow!("Please set a json file with proper credentials with --load PATH or --use PATH")
    );
    Ok(())
}

fn del_current_config() -> anyhow::Result<()> {
    let config_path = cred_file_path()?;
    if config_path.exists() {
        fs::remove_file(config_path)?;
    }
    Ok(())
}

fn add_config_file(path: PathBuf) -> anyhow::Result<()> {
    let config_path = cred_file_path()?;

    let extension_error = || anyhow!("Invalid file extension, must be .json");
    let ext = path
        .extension()
        .ok_or_else(extension_error)?
        .to_str()
        .ok_or_else(extension_error)?;
    ensure!(ext == "json", extension_error());

    del_current_config()?;

    // Note: windows symlink_file is imported here as just symlink
    symlink(make_path_absolute(path)?, config_path)?;
    Ok(())
}
