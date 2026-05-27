pub mod bm25;
pub mod tfidf;

use sea_orm::DatabaseConnection;
use std::collections::HashMap;

pub use bm25::{Bm25Result, bm25_search};
pub use tfidf::{TfidfResult, tfidf_search};

// use std::path::PathBuf;

// use fastembed::{EmbeddingModel, InitOptions, TextEmbedding};

// use crate::cache;

fn normalize_line(line: &str) -> String {
    let mut result = String::new();
    let mut last_was_space = true;

    for c in line.chars() {
        if c.is_alphanumeric() || c.is_whitespace() {
            if c.is_whitespace() {
                if !last_was_space {
                    result.push(' ');
                    last_was_space = true;
                }
            } else {
                result.push(c);
                last_was_space = false;
            }
        } else {
            if !last_was_space {
                result.push(' ');
                last_was_space = true;
            }
        }
    }

    result.trim().to_lowercase()
}

/// Tokenize text into individual terms for BM25/TF-IDF indexing
pub fn tokenize_text(text: &str) -> Vec<String> {
    normalize_line(text)
        .split_whitespace()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect()
}

/// Combined search result with scores from both algorithms
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub filepath: String,
    pub line_number: i64,
    pub line_content: String,
    pub tfidf_score: f32,
    pub bm25_score: f32,
    pub combined_score: f32,
}

/// Run both TF-IDF and BM25 searches and combine results
/// Results from both algorithms are merged and deduplicated by (filepath, line_number)
/// Scores from both algorithms are preserved for transparency
pub async fn search(
    db: &DatabaseConnection,
    query: &str,
    limit: usize,
    min_tf_idf_score: f32,
    min_bm25_score: f32,
) -> anyhow::Result<Vec<SearchResult>> {
    // Run both searches in parallel
    let (tfidf_results, bm25_results) = tokio::try_join!(
        tfidf_search(db, query, limit * 2, min_tf_idf_score),
        bm25_search(db, query, limit * 2, min_bm25_score)
    )?;

    // Combine results into a HashMap keyed by (filepath, line_number)
    let mut combined_map: HashMap<(String, i64), SearchResult> = HashMap::new();

    // Add TF-IDF results
    for result in tfidf_results {
        let key = (result.filepath.clone(), result.line_number);
        combined_map
            .entry(key)
            .or_insert_with(|| SearchResult {
                filepath: result.filepath.clone(),
                line_number: result.line_number,
                line_content: result.line_content.clone(),
                tfidf_score: 0.0,
                bm25_score: 0.0,
                combined_score: 0.0,
            })
            .tfidf_score = result.score;
    }

    // Add BM25 results
    for result in bm25_results {
        let key = (result.filepath.clone(), result.line_number);
        combined_map
            .entry(key)
            .or_insert_with(|| SearchResult {
                filepath: result.filepath.clone(),
                line_number: result.line_number,
                line_content: result.line_content.clone(),
                tfidf_score: 0.0,
                bm25_score: 0.0,
                combined_score: 0.0,
            })
            .bm25_score = result.score;
    }

    // Calculate combined scores (use max of the two scores)
    for result in combined_map.values_mut() {
        result.combined_score = result.tfidf_score.max(result.bm25_score);
    }

    // Convert to vec and sort by combined score
    let mut results: Vec<SearchResult> = combined_map.into_values().collect();
    results.sort_by(|a, b| b.combined_score.partial_cmp(&a.combined_score).unwrap());

    // Apply limit
    results.truncate(limit);

    Ok(results)
}
