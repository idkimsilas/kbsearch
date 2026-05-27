use std::sync::OnceLock;

use anyhow::{Context, anyhow};

use crate::constants;

pub mod agentic;
pub mod glob;
pub mod grep;
pub mod list;
pub mod read;
pub mod similar_grep;

static KB_FOLDER_PATH: OnceLock<String> = OnceLock::new();
static SESSION_FOLDER_PATH: OnceLock<String> = OnceLock::new();

pub fn get_kb_folder_path() -> &'static str {
    KB_FOLDER_PATH
        .get()
        .expect("KB's folder path hasn't been initialized")
}

pub fn get_session_folder_path() -> &'static str {
    SESSION_FOLDER_PATH
        .get()
        .expect("session folder path hasn't been initialized")
}

/*
    linux: /home/username/.local/share
    windows: C:\Users\Username\AppData\Roaming
*/
fn get_storage_dir() -> anyhow::Result<String> {
    let path = dirs::data_dir().context("storage path is not currently available")?;

    Ok(format!(
        "{}/{}",
        path.display(),
        constants::STORAGE_DIR_NAME
    ))
}

pub fn initialize() -> anyhow::Result<()> {
    let storage_dir = get_storage_dir()?;

    if std::path::Path::new(&storage_dir).exists() {
        if !std::fs::metadata(&storage_dir)?.is_dir() {
            anyhow::bail!(
                "storage path '{}' exists but is not a directory",
                storage_dir
            );
        }
    } else {
        std::fs::create_dir_all(&storage_dir).context("failed to create storage directory")?;
    }

    let kb_storage_path = format!("{}/kb", storage_dir);
    let session_storage_path = format!("{}/sessions", storage_dir);

    std::fs::create_dir_all(&kb_storage_path).context("failed to create kb storage directory")?;
    std::fs::create_dir_all(&session_storage_path)
        .context("failed to create session storage directory")?;

    KB_FOLDER_PATH
        .set(kb_storage_path)
        .map_err(|_| anyhow!("storage path was already initialized"))?;

    SESSION_FOLDER_PATH
        .set(session_storage_path)
        .map_err(|_| anyhow!("session storage path was already initialized"))?;

    Ok(())
}
