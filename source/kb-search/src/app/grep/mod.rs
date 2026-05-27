use std::collections::HashMap;

use fast_glob::glob_match;
use grep::{
    regex::RegexMatcher,
    searcher::{Searcher, SearcherBuilder, sinks::UTF8},
};
use markdown_builder::{Bold, Inline, List, ListItem, Markdown};

use crate::app::agentic;

fn walk_files(
    bundle_path: &str,
    root_path: &str,
    searcher: &mut Searcher,
    matcher: &RegexMatcher,
    glob_filter: Option<&str>,
    matches: &mut HashMap<String, Vec<(u64, String)>>,
) -> anyhow::Result<()> {
    for entry in std::fs::read_dir(bundle_path)? {
        let entry = entry?;
        let path = entry.path();

        if let Some(path_str) = path.to_str() {
            let relative_path = path_str.strip_prefix(root_path).unwrap_or(path_str);

            if let Some(glob_filter) = glob_filter
                && !glob_match(glob_filter, relative_path)
            {
                continue;
            }

            // no need to handle errors, as it will confuse teh model
            if let Ok(file) = std::fs::File::open(path_str) {
                let mut reader = std::io::BufReader::new(file);

                searcher
                    .search_reader(
                        matcher,
                        &mut reader,
                        UTF8(|line_number, line| {
                            matches
                                .entry(relative_path.to_string())
                                .or_default()
                                .push((line_number, line.to_string()));

                            Ok(true)
                        }),
                    )
                    .ok();
            }
        }

        if path.is_dir() {
            walk_files(
                path.to_str().unwrap(),
                root_path,
                searcher,
                matcher,
                glob_filter,
                matches,
            )?;
        }
    }

    Ok(())
}

pub fn grep(bundle_name: &str, pattern: &str, glob_filter: Option<String>) -> anyhow::Result<()> {
    let tool_header = format!(
        "Grep searching for pattern '{}' in bundle '{}'",
        pattern, bundle_name
    );

    let bundle_path = format!("{}/{}/data/", crate::app::get_kb_folder_path(), bundle_name);

    if !std::path::Path::new(&bundle_path).exists() {
        agentic::display_tool_error(&tool_header, agentic::BUNDLE_DOESNT_EXIST_ERROR);

        return Ok(());
    }

    let mut result = Markdown::new();
    result.header2(tool_header);

    let matcher = RegexMatcher::new(pattern)?;
    let mut searcher = SearcherBuilder::new().line_number(true).build();
    let mut matches = HashMap::new();

    walk_files(
        &bundle_path,
        &bundle_path,
        &mut searcher,
        &matcher,
        glob_filter.as_deref(),
        &mut matches,
    )?;

    result.header3("Exact matches");
    result.paragraph(
        format!(
            "Found {} matches",
            matches.values().map(|v| v.len()).sum::<usize>()
        )
        .to_bold(),
    );

    if matches.is_empty() {
        result.paragraph("No matches found".to_string());
    } else {
        for (file, matches) in &matches {
            if matches.is_empty() {
                continue;
            }

            result.header4(file);

            let items: Vec<ListItem> = matches
                .iter()
                .map(|(line_number, line)| {
                    ListItem::from(format!(
                        "{}: {}",
                        format!("Line {}", line_number).to_bold(),
                        line.trim_end_matches("\r")
                            .trim_end_matches("\n")
                            .to_inline()
                    ))
                })
                .collect();
            let mut list = List::new();
            list.items.extend(items);
            result.list(list);
        }
    }

    agentic::display_markdown(result)?;

    Ok(())
}
