use std::collections::HashMap;

use comfy_table::{Table, presets::UTF8_FULL};

use crate::{app, warnln};

pub fn list_bundles() -> anyhow::Result<()> {
    let kb_folder_path = app::get_kb_folder_path();
    let mut bundles_table = HashMap::new();

    for kb in std::fs::read_dir(kb_folder_path)? {
        let kb = kb?;

        if !kb.file_type()?.is_dir() {
            warnln!(
                "skipping non-directory entry in KB folder: '{}'",
                kb.path().display()
            );

            continue;
        }

        let bundle_name = kb.file_name().into_string().unwrap_or_default();

        if bundle_name == "." || bundle_name == ".." {
            continue;
        }

        let Ok(matadata_content) =
            std::fs::read_to_string(format!("{}/{}/metadata.yaml", kb_folder_path, bundle_name))
        else {
            warnln!(
                "skipping bundle '{}' due to missing or unreadable metadata",
                bundle_name
            );

            continue;
        };

        let Ok(metadata) =
            serde_yaml::from_str::<kb_shared::bundle::BundleMetadata>(&matadata_content)
        else {
            warnln!(
                "skipping bundle '{}' due to invalid metadata format",
                bundle_name
            );

            continue;
        };

        bundles_table.insert(bundle_name, metadata);
    }

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec!["Name", "Owner", "Description"]);

    for (bundle_name, metadata) in bundles_table {
        table.add_row(vec![bundle_name, metadata.owner, metadata.desc]);
    }

    println!("\n{}", table);

    Ok(())
}
