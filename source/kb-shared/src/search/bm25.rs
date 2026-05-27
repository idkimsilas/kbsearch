use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter};
use std::collections::HashMap;

use crate::db::entities::{document, document_stats, document_term, term};

/// BM25 search algorithm
/// BM25 formula: score(D, Q) = Σ IDF(qi) × (f(qi, D) × (k1 + 1)) / (f(qi, D) + k1 × (1 - b + b × |D| / avgdl))
/// where:
/// - qi = query terms
/// - f(qi, D) = frequency of term qi in document D
/// - |D| = length of document D (in terms)
/// - avgdl = average document length
/// - k1 = 1.2 (term frequency saturation parameter)
/// - b = 0.75 (length normalization parameter)

#[derive(Debug, Clone)]
pub struct Bm25Result {
    pub document_id: i64,
    pub filepath: String,
    pub line_number: i64,
    pub line_content: String,
    pub score: f32,
}

pub async fn bm25_search(
    db: &DatabaseConnection,
    query: &str,
    limit: usize,
    min_score: f32,
) -> anyhow::Result<Vec<Bm25Result>> {
    // BM25 parameters
    let k1: f64 = 1.2;
    let b: f64 = 0.75;

    // Tokenize query
    let query_terms = super::tokenize_text(query);

    if query_terms.is_empty() {
        return Ok(Vec::new());
    }

    // Get total number of documents
    let total_docs = document::Entity::find().count(db).await? as f64;

    if total_docs == 0.0 {
        return Ok(Vec::new());
    }

    // Get all document stats for average document length calculation
    let all_stats = document_stats::Entity::find().all(db).await?;

    if all_stats.is_empty() {
        return Ok(Vec::new());
    }

    // Calculate average document length
    let avgdl: f64 =
        all_stats.iter().map(|s| s.total_terms as f64).sum::<f64>() / all_stats.len() as f64;

    // Build a map of document_id -> document stats for quick lookup
    let doc_stats_map: HashMap<i64, (i64, i64)> = all_stats
        .into_iter()
        .map(|s| (s.document_id, (s.total_terms, s.unique_terms)))
        .collect();

    // Calculate scores for each query term
    let mut doc_scores: HashMap<i64, (String, i64, i64, String, f32)> = HashMap::new();

    for term_text in &query_terms {
        // Find the term
        let term_entity = match term::Entity::find()
            .filter(term::Column::TermText.eq(term_text))
            .one(db)
            .await?
        {
            Some(t) => t,
            None => continue, // Term not in database
        };

        // Calculate IDF for this term
        // Get number of documents containing this term
        let doc_freq = document_term::Entity::find()
            .filter(document_term::Column::TermId.eq(term_entity.id))
            .count(db)
            .await? as f64;

        if doc_freq == 0.0 {
            continue;
        }

        let idf = ((total_docs - doc_freq + 0.5) / (doc_freq + 0.5) + 1.0).ln();

        // Get all documents containing this term with their frequencies
        let docs_with_term = document_term::Entity::find()
            .filter(document_term::Column::TermId.eq(term_entity.id))
            .find_also_related(document::Entity)
            .all(db)
            .await?;

        // Calculate BM25 score contribution for each document
        for (doc_term, doc_opt) in docs_with_term {
            let doc = match doc_opt {
                Some(d) => d,
                None => continue,
            };

            // Get document length
            let doc_length = match doc_stats_map.get(&doc.id) {
                Some((total_terms, _)) => *total_terms as f64,
                None => continue,
            };

            let term_freq = doc_term.frequency as f64;

            // BM25 formula
            let numerator = term_freq * (k1 + 1.0);
            let denominator = term_freq + k1 * (1.0 - b + b * (doc_length / avgdl));
            let bm25_contribution = idf * (numerator / denominator);

            // Accumulate scores for documents
            doc_scores
                .entry(doc.id)
                .or_insert_with(|| {
                    (
                        doc.filepath.clone(),
                        doc.line_number,
                        doc.id,
                        doc.line_content.clone(),
                        0.0,
                    )
                })
                .4 += bm25_contribution as f32;
        }
    }

    // Convert to results and filter by min_score
    let mut results: Vec<Bm25Result> = doc_scores
        .into_values()
        .filter(|(_, _, _, _, score)| *score >= min_score)
        .map(
            |(filepath, line_number, document_id, line_content, score)| Bm25Result {
                document_id,
                filepath,
                line_number,
                line_content,
                score,
            },
        )
        .collect();

    // Sort by score descending
    results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

    // Apply limit
    results.truncate(limit);

    Ok(results)
}
