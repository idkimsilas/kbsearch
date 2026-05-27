# TF-IDF Search Algorithm

## Overview

TF-IDF (Term Frequency-Inverse Document Frequency) is a statistical measure that evaluates how relevant a word is to a document in a collection. It's one of the two search algorithms used in the knowledge base system, working alongside BM25 to provide comprehensive semantic search capabilities.

## Mathematical Foundation

### The Formula

```
TF-IDF(t, d) = TF(t, d) × IDF(t)
```

Where:
- **t** = A specific term (word)
- **d** = A specific document (line)
- **TF(t, d)** = Term Frequency - frequency of term t in document d
- **IDF(t)** = Inverse Document Frequency - importance of term t across all documents

### Term Frequency (TF)

```
TF(t, d) = frequency of term t in document d
```

**Simple count** of how many times the term appears in the document.

**Example**: 
- Document: "docker container docker"
- TF("docker", d) = 2
- TF("container", d) = 1

### Inverse Document Frequency (IDF)

```
IDF(t) = log(N / df_t)
```

Where:
- **N** = Total number of documents in the corpus
- **df_t** = Number of documents containing term t

**Purpose**: Downweight common terms that appear everywhere, upweight rare terms that are more discriminative.

**Example**:
- Total documents: N = 100
- "docker" appears in: 20 documents → df_docker = 20
- "containers" appears in: 5 documents → df_containers = 5

```
IDF("docker") = log(100/20) = log(5) ≈ 1.609
IDF("containers") = log(100/5) = log(20) ≈ 2.996
```

"containers" is rarer → higher IDF → more important for distinguishing documents.

## Complete Calculation Example

### Scenario

**Documents (3 lines)**:
```
D1: "docker container management"
D2: "docker setup"  
D3: "container orchestration"
```

**Query**: "docker container"

### Step 1: Calculate Term Frequencies

```
D1: TF(docker, D1) = 1, TF(container, D1) = 1
D2: TF(docker, D2) = 1, TF(container, D2) = 0
D3: TF(docker, D3) = 0, TF(container, D3) = 1
```

### Step 2: Calculate Document Frequencies

```
df_docker = 2 (appears in D1, D2)
df_container = 2 (appears in D1, D3)
```

### Step 3: Calculate IDF

```
N = 3 (total documents)
IDF(docker) = log(3/2) = 0.405
IDF(container) = log(3/2) = 0.405
```

### Step 4: Calculate TF-IDF Scores

```
D1: TF-IDF = TF(docker, D1) × IDF(docker) + TF(container, D1) × IDF(container)
           = 1 × 0.405 + 1 × 0.405
           = 0.810

D2: TF-IDF = 1 × 0.405 + 0 × 0.405
           = 0.405

D3: TF-IDF = 0 × 0.405 + 1 × 0.405
           = 0.405
```

### Step 5: Rank Documents

```
Rank 1: D1 (score: 0.810) - Contains BOTH terms
Rank 2: D2 (score: 0.405) - Contains only "docker"
Rank 3: D3 (score: 0.405) - Contains only "container"
```

**Result**: D1 ranks highest because it contains both query terms.

## Implementation Details

### Location
**File**: `source/kb-shared/src/search/tfidf.rs`

### Data Structures

```rust
#[derive(Debug, Clone)]
pub struct TfidfResult {
    pub document_id: i64,        // Database document ID
    pub filepath: String,         // Original file path
    pub line_number: i64,         // Line in source file
    pub line_content: String,     // Original text
    pub score: f32,               // TF-IDF score
}
```

### Algorithm Walkthrough

#### Phase 1: Query Processing

```rust
// 1. Tokenize query into terms
let query_terms = super::tokenize_text(query);
// Input: "docker networking"
// Output: ["docker", "networking"]
```

#### Phase 2: Document Frequency Calculation

```rust
// 2. Get total number of documents
let total_docs = document::Entity::find().count(db).await? as f64;

// 3. For each query term:
for term_text in &query_terms {
    // Find the term in database
    let term_entity = term::Entity::find()
        .filter(term::Column::TermText.eq(term_text))
        .one(db).await?;
    
    // Calculate document frequency (df_t)
    let doc_freq = document_term::Entity::find()
        .filter(document_term::Column::TermId.eq(term_entity.id))
        .count(db).await? as f64;
    
    // Calculate IDF
    let idf = (total_docs / doc_freq).ln();
}
```

**SQL Equivalent**:
```sql
-- Find term
SELECT id FROM term WHERE term_text = 'docker';

-- Count documents containing this term
SELECT COUNT(DISTINCT document_id) 
FROM document_term 
WHERE term_id = 1;
```

#### Phase 3: Score Calculation

```rust
// 4. Get all documents containing this term
let docs_with_term = document_term::Entity::find()
    .filter(document_term::Column::TermId.eq(term_entity.id))
    .find_also_related(document::Entity)
    .all(db).await?;

// 5. Calculate TF-IDF contribution for each document
for (doc_term, doc) in docs_with_term {
    let tf = doc_term.frequency as f64;  // Term frequency
    let tfidf = (tf * idf) as f32;       // TF × IDF
    
    // Accumulate scores (sum across query terms)
    doc_scores
        .entry(doc.id)
        .or_insert_with(|| DocScore {
            filepath: doc.filepath.clone(),
            line_number: doc.line_number,
            line_content: doc.line_content.clone(),
            score: 0.0,
        })
        .score += tfidf;  // Add to existing score
}
```

**SQL Equivalent**:
```sql
-- Get documents with term frequencies
SELECT 
    dt.document_id,
    dt.frequency,
    d.filepath,
    d.line_number,
    d.line_content
FROM document_term dt
JOIN document d ON dt.document_id = d.id
WHERE dt.term_id = 1;
```

#### Phase 4: Filtering and Ranking

```rust
// 6. Convert to results and filter by min_score
let mut results: Vec<TfidfResult> = doc_scores
    .into_iter()
    .filter(|(_, ds)| ds.score >= min_score)  // Apply threshold
    .map(|(document_id, ds)| TfidfResult {
        document_id,
        filepath: ds.filepath,
        line_number: ds.line_number,
        line_content: ds.line_content,
        score: ds.score,
    })
    .collect();

// 7. Sort descending by score
results.sort_by(|a, b| {
    b.score.partial_cmp(&a.score).unwrap()
});

// 8. Apply limit
results.truncate(limit);
```

## Performance Characteristics

### Time Complexity
- **Best Case**: O(1) - Query term not in database
- **Average Case**: O(T × D) where T = query terms, D = docs with terms
- **Worst Case**: O(T × N) where N = total documents

### Space Complexity
- **O(D)** for storing intermediate scores where D = documents with query terms
- **O(U)** for unique terms in corpus where U = vocabulary size

### Optimization Techniques

1. **Database Indexing**:
   - `term.term_text` indexed (unique constraint)
   - `document_term.term_id` indexed
   - `document_term.document_id` indexed

2. **Lazy Loading**:
   - Only loads documents that match at least one query term
   - Avoids loading entire document table

3. **Early Termination**:
   - Skips terms not in database
   - Filters by score threshold during accumulation

## When TF-IDF Works Best

### Strengths

1. **Rare Term Identification**
   - Excels at finding documents with rare, specific terminology
   - Example: "microservices architecture" in a general tech doc set

2. **Long Descriptive Queries**
   - Multiple terms improve precision
   - Example: "docker container networking configuration"

3. **Domain-Specific Vocabulary**
   - Technical jargon gets high scores
   - Example: "kubernetes deployment yaml" in dev docs

4. **Document Discrimination**
   - Good at distinguishing between similar documents
   - Example: Finding specific function implementation among similar files

### Weaknesses

1. **Term Frequency Saturation**
   - Doesn't penalize overly frequent terms enough
   - Example: "the" appears 100 times → TF=100 (too high)

2. **Document Length Bias**
   - Longer documents naturally have higher term frequencies
   - Example: 100-line file vs 5-line file with same content

3. **Common Terms**
   - Very common terms still get non-zero scores
   - Example: "config" appears everywhere → less discriminative

**Note**: These weaknesses are why BM25 is also used - it addresses these issues.

## Comparison with Exact Match

### Exact Match (grep)
```bash
kb-search grep --bundle-name docs --pattern "docker container"
```
- **Finds**: Only lines with EXACT phrase "docker container"
- **Misses**: "container for docker", "docker and container management"

### TF-IDF Search
```bash
kb-search similar-grep --bundle-name docs --search-text "docker container"
```
- **Finds**: Lines containing both "docker" AND "container" (any order)
- **Finds**: Lines with high TF-IDF scores for either term
- **Ranks**: By relevance, not just occurrence

## Usage Examples

### Basic Search
```bash
kb-search similar-grep \
  --bundle-name docker-docs \
  --search-text "container networking" \
  --min-tf-idf-score 0.5 \
  --limit 10
```

### With File Filtering
```bash
kb-search similar-grep \
  --bundle-name code-base \
  --search-text "async function error handling" \
  --min-tf-idf-score 0.3 \
  --glob-filter "**/*.rs" \
  --limit 20
```

### High Precision Search
```bash
kb-search similar-grep \
  --bundle-name docs \
  --search-text "kubernetes helm chart values" \
  --min-tf-idf-score 0.8 \  # Higher threshold = more precise
  --limit 5
```

## Code Reference

### Main Function
```rust
pub async fn tfidf_search(
    db: &DatabaseConnection,
    query: &str,
    limit: usize,
    min_score: f32,
) -> anyhow::Result<Vec<TfidfResult>>
```

**Parameters**:
- `db`: SQLite database connection
- `query`: Search query text
- `limit`: Maximum results to return
- `min_score`: Minimum TF-IDF score threshold (0.0 - ∞)

**Returns**: Ranked list of documents with TF-IDF scores

### Dependencies
- `sea_orm::EntityTrait`: Database queries
- `sea_orm::QueryFilter`: WHERE clauses
- `sea_orm::PaginatorTrait`: Count operations
- `sea_orm::RelationTrait`: JOIN operations
- `std::collections::HashMap`: Score accumulation

## Mathematical Properties

### Properties

1. **Non-Negative**: TF-IDF ≥ 0 (all components are non-negative)
2. **Additive**: Scores sum across terms in multi-term queries
3. **Monotonic**: Higher term frequency → higher TF (linear)
4. **Logarithmic IDF**: Rare terms have much higher IDF than common terms

### Score Interpretation

- **Score = 0**: Document doesn't contain any query terms
- **Score < 1.0**: Document contains query terms but they're common
- **Score 1.0 - 3.0**: Document contains query terms, moderately relevant
- **Score > 3.0**: Document contains rare query terms, highly relevant

### Threshold Selection

**Default**: `min_tf_idf_score = 0.5`

**Guidelines**:
- **0.3-0.5**: Broad search, include marginally relevant
- **0.5-0.8**: Standard search, balance precision/recall
- **0.8-1.5**: Narrow search, only highly relevant
- **> 1.5**: Very specific, exact-like matches

## Integration with BM25

TF-IDF and BM25 run **in parallel**:

```rust
// Both run concurrently
let (tfidf_results, bm25_results) = tokio::try_join!(
    tfidf_search(db, query, limit, min_tf_idf_score, min_bm25_score),
    bm25_search(db, query, limit, min_tf_idf_score, min_bm25_score)
)?;
```

**Benefits**:
- **Complementary**: Each algorithm has different strengths
- **Robust**: Redundancy ensures no good match is missed
- **Transparent**: Users see both scores and can judge relevance
- **Fast**: Parallel execution adds minimal overhead

## Summary

TF-IDF provides:
- **Simplicity**: Easy to understand and implement
- **Effectiveness**: Works well for many search scenarios
- **Efficiency**: Fast queries with proper indexing
- **Transparency**: Clear scoring model

**Best used for**:
- Rare term identification
- Domain-specific searches
- Multi-term queries
- Document discrimination

**Works synergistically with**:
- BM25 (handles length normalization better)
- Combined search gives best of both algorithms
