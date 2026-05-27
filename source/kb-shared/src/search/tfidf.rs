use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter};
use std::collections::HashMap;

use crate::db::entities::{document, document_term, term};

#[derive(Debug, Clone)]
pub struct TfidfResult {
    pub document_id: i64,
    pub filepath: String,
    pub line_number: i64,
    pub line_content: String,
    pub score: f32,
}

#[derive(Debug)]
struct DocScore {
    filepath: String,
    line_number: i64,
    line_content: String,
    score: f32,
}

/// Calculate TF-IDF score for a query
///
/// TF(t, d)   = frequency of term t in document d
/// IDF(t)     = log(N / df_t)   where N = total documents, df_t = number of docs containing t
/// TF-IDF(t, d) = TF(t, d) × IDF(t)
///
/// Scores are summed across all query terms for multi-term queries.
pub async fn tfidf_search(
    db: &DatabaseConnection,
    query: &str,
    limit: usize,
    min_score: f32,
) -> anyhow::Result<Vec<TfidfResult>> {
    let query_terms = super::tokenize_text(query);

    if query_terms.is_empty() {
        return Ok(Vec::new());
    }

    // Total number of documents (N)
    let total_docs = document::Entity::find().count(db).await? as f64;

    if total_docs == 0.0 {
        return Ok(Vec::new());
    }

    let mut doc_scores: HashMap<i64, DocScore> = HashMap::new();

    for term_text in &query_terms {
        // Find term
        let term_entity = match term::Entity::find()
            .filter(term::Column::TermText.eq(term_text))
            .one(db)
            .await?
        {
            Some(t) => t,
            None => continue, // Term not present in corpus
        };

        // Document frequency (df_t)
        let doc_freq = document_term::Entity::find()
            .filter(document_term::Column::TermId.eq(term_entity.id))
            .count(db)
            .await? as f64;

        if doc_freq == 0.0 {
            continue;
        }

        let idf = (total_docs / doc_freq).ln();

        // Join document_term -> document to get full doc info + frequency
        let docs_with_term: Vec<(document_term::Model, Option<document::Model>)> =
            document_term::Entity::find()
                .filter(document_term::Column::TermId.eq(term_entity.id))
                .find_also_related(document::Entity)
                .all(db)
                .await?;

        for (doc_term, doc_opt) in docs_with_term {
            let doc = match doc_opt {
                Some(d) => d,
                None => continue,
            };

            let tf = doc_term.frequency as f64;
            let tfidf = (tf * idf) as f32;

            // Accumulate score (sum across query terms)
            doc_scores
                .entry(doc.id)
                .or_insert_with(|| DocScore {
                    filepath: doc.filepath.clone(),
                    line_number: doc.line_number,
                    line_content: doc.line_content.clone(),
                    score: 0.0,
                })
                .score += tfidf;
        }
    }

    // Convert, filter, sort, and limit
    let mut results: Vec<TfidfResult> = doc_scores
        .into_iter()
        .filter(|(_, ds)| ds.score >= min_score)
        .map(|(document_id, ds)| TfidfResult {
            document_id,
            filepath: ds.filepath,
            line_number: ds.line_number,
            line_content: ds.line_content,
            score: ds.score,
        })
        .collect();

    // Sort descending by score
    results.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    results.truncate(limit);

    Ok(results)
}
