use std::collections::HashMap;

use fast_glob::glob_match;
use markdown_builder::{Bold, Inline, List, ListItem, Markdown};

use crate::app::agentic;
use kb_shared::db::connect_database;
use kb_shared::search::SearchResult;

pub fn grep(
    bundle_name: &str,
    search_text: &str,
    min_tf_idf_score: f32,
    min_bm25_score: f32,
    limit: usize,
    glob_filter: Option<String>,
) -> anyhow::Result<()> {
    let tool_header = format!(
        "Similar grep searching for text '{}' in bundle '{}'",
        search_text, bundle_name
    );

    let bundle_path = format!("{}/{}", crate::app::get_kb_folder_path(), bundle_name);

    if !std::path::Path::new(&bundle_path).exists() {
        agentic::display_tool_error(&tool_header, agentic::BUNDLE_DOESNT_EXIST_ERROR);

        return Ok(());
    }

    let mut result = Markdown::new();
    result.header2(tool_header);
    result.header3("Similarity matches (TF-IDF + BM25)");

    let db_path = format!("{}/index.db", bundle_path);

    if !std::path::Path::new(&db_path).exists() {
        result.paragraph(
            "No index found for this bundle. Please re-bundle with the new format.".to_string(),
        );
    } else {
        let rt = tokio::runtime::Runtime::new()?;
        let search_results = rt.block_on(async {
            let db = connect_database(&db_path).await?;

            let results = kb_shared::search::search(
                &db,
                search_text,
                limit,
                min_tf_idf_score,
                min_bm25_score,
            )
            .await?;

            Ok::<Vec<SearchResult>, anyhow::Error>(results)
        })?;

        if search_results.is_empty() {
            result.paragraph("No matches found".to_string());
        } else {
            struct MatchesEntry {
                line_number: i64,
                line_content: String,
            }

            // Group results by filepath
            let mut matches: HashMap<String, Vec<MatchesEntry>> = HashMap::new();

            for search_result in search_results {
                matches
                    .entry(search_result.filepath.clone())
                    .or_default()
                    .push(MatchesEntry {
                        line_number: search_result.line_number,
                        line_content: search_result.line_content,
                    });
            }

            // Apply glob filter if provided
            if let Some(glob_pattern) = glob_filter {
                matches.retain(|file, _| glob_match(&glob_pattern, file));
            }

            if matches.is_empty() {
                result.paragraph("No matches found after filtering".to_string());
            } else {
                result.paragraph(
                    format!(
                        "Found {} matches",
                        matches.values().map(|v| v.len()).sum::<usize>()
                    )
                    .to_bold(),
                );

                for (file, matches) in &matches {
                    if matches.is_empty() {
                        continue;
                    }

                    result.header4(file);

                    let items: Vec<ListItem> = matches
                        .iter()
                        .map(|entry| {
                            ListItem::from(format!(
                                "{}: {}",
                                format!("Line {}", entry.line_number).to_bold(),
                                entry
                                    .line_content
                                    .trim_end_matches("\r")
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
        }
    }

    agentic::display_markdown(result)?;

    Ok(())
}
