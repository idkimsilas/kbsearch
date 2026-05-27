use fast_glob::glob_match;
use markdown_builder::{List, ListItem, Markdown};

use crate::app::agentic;

fn walk_files(
    bundle_path: &str,
    root_path: &str,
    pattern: &str,
    matches: &mut Vec<String>,
) -> anyhow::Result<()> {
    for entry in std::fs::read_dir(bundle_path)? {
        let entry = entry?;
        let path = entry.path();

        if let Some(path_str) = path.to_str() {
            let relative_path = path_str.strip_prefix(root_path).unwrap_or(path_str);

            if glob_match(pattern, relative_path) {
                matches.push(relative_path.to_string());
            }
        }

        if path.is_dir() {
            walk_files(path.to_str().unwrap(), root_path, pattern, matches)?;
        }
    }

    Ok(())
}

pub fn glob(bundle_name: &str, pattern: &str) -> anyhow::Result<()> {
    let tool_header = format!(
        "Glob searching for pattern '{}' in bundle '{}'",
        pattern, bundle_name
    );

    let mut matches = Vec::new();
    let bundle_path = format!("{}/{}/data/", crate::app::get_kb_folder_path(), bundle_name);

    if !std::path::Path::new(&bundle_path).exists() {
        agentic::display_tool_error(&tool_header, agentic::BUNDLE_DOESNT_EXIST_ERROR);

        return Ok(());
    }

    walk_files(&bundle_path, &bundle_path, pattern, &mut matches)?;

    let mut result = Markdown::new();
    result.header2(tool_header);

    if matches.is_empty() {
        result.paragraph("No matches found".to_string());
    } else {
        let items: Vec<ListItem> = matches.into_iter().map(ListItem::from).collect();
        let mut list = List::new();
        list.items.extend(items);
        result.list(list);
    }

    agentic::display_markdown(result)?;

    Ok(())
}
