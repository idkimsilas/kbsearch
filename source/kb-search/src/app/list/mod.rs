use markdown_builder::{Bold, List, ListItem, Markdown};
use std::collections::HashMap;

use crate::app::{self, agentic};

pub fn list_bundles() -> anyhow::Result<()> {
    let kb_folder_path = app::get_kb_folder_path();
    let mut bundles_table = HashMap::new();

    for kb in std::fs::read_dir(kb_folder_path)? {
        let kb = kb?;

        if !kb.file_type()?.is_dir() {
            continue;
        }

        let bundle_name = kb.file_name().into_string().unwrap_or_default();

        if bundle_name == "." || bundle_name == ".." {
            continue;
        }

        let Ok(matadata_content) =
            std::fs::read_to_string(format!("{}/{}/metadata.yaml", kb_folder_path, bundle_name))
        else {
            continue;
        };

        let Ok(metadata) =
            serde_yaml::from_str::<kb_shared::bundle::BundleMetadata>(&matadata_content)
        else {
            continue;
        };

        bundles_table.insert(bundle_name, metadata);
    }

    let items: Vec<ListItem> = bundles_table
        .into_iter()
        .map(|(bundle_name, metadata)| {
            let text = if metadata.desc.trim().is_empty() {
                bundle_name.to_bold()
            } else {
                format!("{}: {}", bundle_name.to_bold(), metadata.desc)
            };

            ListItem::from(text)
        })
        .collect();

    let mut list = List::new();
    list.items.extend(items);

    agentic::display_markdown(
        Markdown::new()
            .header2("List of bundles available")
            .list(list),
    )?;

    Ok(())
}
