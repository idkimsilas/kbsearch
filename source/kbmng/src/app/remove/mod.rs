use anyhow::Context;

use crate::{app, msgln};

pub fn remove_bundle(bundle_name: String) -> anyhow::Result<()> {
    let bundle_path = format!("{}/{}", app::get_kb_folder_path(), bundle_name);

    if !std::path::Path::new(&bundle_path).exists() {
        anyhow::bail!("bundle '{}' does not exist in the KB", bundle_name);
    }

    std::fs::remove_dir_all(&bundle_path).context("failed to remove bundle")?;

    msgln!("bundle '{}' has been removed from the KB", bundle_name);

    Ok(())
}
