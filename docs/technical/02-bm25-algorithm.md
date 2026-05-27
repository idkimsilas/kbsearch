# BM25 Search Algorithm

## Overview

BM25 (Best Match 25) is a ranking function used by search engines to estimate the relevance of documents to a given search query. It's based on the probabilistic retrieval framework and improves upon TF-IDF by incorporating document length normalization and term frequency saturation.

BM25 is the second search algorithm used in the knowledge base system, working alongside TF-IDF to provide comprehensive semantic search capabilities.

## Mathematical Foundation

### The Formula

```
score(D, Q) = Σ IDF(qi) × (f(qi, D) × (k1 + 1)) / (f(qi, D) + k1 × (1 - b + b × |D| / avgdl))
```

Where:
- **D** = A specific document (line)
- **Q** = Query (set of terms q1, q2, ..., qn)
- **qi** = i-th query term
- **f(qi, D)** = Frequency of term qi in document D
- **|D|** = Length of document D (in terms)
- **avgdl** = Average document length across corpus
- **k1** = Term frequency saturation parameter (default: 1.2)
- **b** = Length normalization parameter (default: 0.75)

### IDF Component

BM25 uses a slightly different IDF formula:

```
IDF(qi) = log((N - df(qi) + 0.5) / (df(qi) + 0.5))
```

Where:
- **N** = Total number of documents
- **df(qi)** = Number of documents containing term qi

**Key Difference from TF-IDF**: Adds 0.5 smoothing to prevent division by zero and reduce the impact of very rare terms.

## Parameter Deep Dive

### k1: Term Frequency Saturation (1.2)

**Purpose**: Controls how quickly term frequency contributes diminish

**Effect**:
```
k1 = 0:   No saturation (pure TF)
k1 = ∞:   Binary (term present or not)
k1 = 1.2: Standard value (balanced)
```

**Examples**:
```
Document: "docker docker docker container"
f("docker", D) = 3

With k1 = 1.2:
numerator = 3 × (1.2 + 1) = 6.6
denominator = 3 + 1.2 = 4.2
TF component = 6.6 / 4.2 ≈ 1.57
```

**Why k1 > 1?** Allows term frequency to have continued (but diminishing) impact.

### b: Length Normalization (0.75)

**Purpose**: Penalizes long documents, promotes short documents with matching terms

**Effect**:
```
b = 0:   No length normalization (like TF-IDF)
b = 1:   Full normalization
b = 0.75: Standard value (partial normalization)
```

**Formula Impact**:
```
|D| / avgdl = document length relative to average

Short document (|D| < avgdl):
- (1 - b + b × |D|/avgdl) < 1
- Denominator smaller → score higher

Long document (|D| > avgdl):
- (1 - b + b × |D|/avgdl) > 1
- Denominator larger → score lower
```

**Why b = 0.75?** Balances normalization without over-penalizing long documents.

## Complete Calculation Example

### Scenario

**Documents (3 lines)**:
```
D1: "docker" (1 term, avgdl = 4)
D2: "docker container setup" (3 terms)
D3: "container orchestration platform" (3 terms)
```

**Query**: "docker container"

### Phase 1: Calculate Statistics

```
N = 3 (total documents)
avgdl = (1 + 3 + 3) / 3 = 2.33
df_docker = 1 (only in D1)
df_container = 2 (in D2, D3)
```

### Phase 2: Calculate IDF

```
IDF(docker) = log((3 - 1 + 0.5) / (1 + 0.5))
            = log(2.5 / 1.5)
            = log(1.667)
            ≈ 0.511

IDF(container) = log((3 - 2 + 0.5) / (2 + 0.5))
             = log(1.5 / 2.5)
             = log(0.6)
             ≈ -0.511
```

**Note**: Negative IDF means "container" is TOO common and reduces score!

### Phase 3: Calculate BM25 Scores

**Document D1: "docker"**
```
|D1| = 1, f(docker, D1) = 1

numerator = 1 × (1.2 + 1) = 2.2
denominator = 1 + 1.2 × (1 - 0.75 + 0.75 × 1/2.33)
           = 1 + 1.2 × (1 - 0.75 + 0.75 × 0.43)
           = 1 + 1.2 × (1 - 0.75 + 0.32)
           = 1 + 1.2 × 0.57
           = 1 + 0.68 = 1.68

BM25_docker = 0.511 × (2.2 / 1.68) ≈ 0.670
BM25_container = 0 (term not present)

Score_D1 = 0.670
```

**Document D2: "docker container setup"**
```
|D2| = 3, f(docker, D2) = 1, f(container, D2) = 1

For "docker":
numerator = 1 × 2.2 = 2.2
denominator = 1 + 1.2 × (1 - 0.75 + 0.75 × 3/2.33)
           = 1 + 1.2 × (1 - 0.75 + 0.75 × 1.29)
           = 1 + 1.2 × (1 - 0.75 + 0.97)
           = 1 + 1.2 × 1.22
           = 1 + 1.46 = 2.46

BM25_docker = 0.511 × (2.2 / 2.46) ≈ 0.457

For "container":
numerator = 1 × 2.2 = 2.2
denominator = 1 + 1.2 × (1 - 0.75 + 0.75 × 3/2.33)
           = 2.46 (same as above)

BM25_container = -0.511 × (2.2 / 2.46) ≈ -0.457

Score_D2 = 0.457 + (-0.457) = 0.0
```

**Document D3: "container orchestration platform"**
```
|D3| = 3, f(container, D3) = 1

BM25_docker = 0 (term not present)
BM25_container = -0.511 × (2.2 / 2.46) ≈ -0.457

Score_D3 = -0.457
```

### Final Results

```
Rank 1: D1 (score: 0.670) - Short doc, contains "docker"
Rank 2: D2 (score: 0.0) - Long doc, but "container" is too common
Rank 3: D3 (score: -0.457) - Long doc, "container" is too common
```

**Note**: D2 and D3 got negative scores because "container" is TOO common and appears in long documents.

## Implementation Details

### Location
**File**: `source/kb-shared/src/search/bm25.rs`

### Algorithm Walkthrough

#### Phase 1: Initialization

```rust
// BM25 parameters
let k1: f64 = 1.2;
let b: f64 = 0.75;

// Tokenize query
let query_terms = super::tokenize_text(query);
```

#### Phase 2: Statistics Gathering

```rust
// Get total number of documents
let total_docs = document::Entity::find().count(db).await? as f64;

// Get all document statistics
let all_stats = document_stats::Entity::find().all(db).await?;

// Calculate average document length
let avgdl: f64 = all_stats.iter()
    .map(|s| s.total_terms as f64)
    .sum::<f64>() / all_stats.len() as f64;

// Build lookup map: document_id -> (total_terms, unique_terms)
let doc_stats_map: HashMap<i64, (i64, i64)> = all_stats
    .into_iter()
    .map(|s| (s.document_id, (s.total_terms, s.unique_terms)))
    .collect();
```

**SQL Equivalent**:
```sql
-- Get all document stats
SELECT document_id, total_terms, unique_terms
FROM document_stats;

-- Calculate average in application code
```

#### Phase 3: Query Processing

```rust
for term_text in &query_terms {
    // Find the term
    let term_entity = term::Entity::find()
        .filter(term::Column::TermText.eq(term_text))
        .one(db).await?;
    
    // Calculate document frequency
    let doc_freq = document_term::Entity::find()
        .filter(document_term::Column::TermId.eq(term_entity.id))
        .count(db).await? as f64;
    
    // Calculate IDF (with 0.5 smoothing)
    let idf = ((total_docs - doc_freq + 0.5) / (doc_freq + 0.5)).ln();
    
    // Get all documents containing this term
    let docs_with_term = document_term::Entity::find()
        .filter(document_term::Column::TermId.eq(term_entity.id))
        .find_also_related(document::Entity)
        .all(db).await?;
    
    // Calculate BM25 for each document
    for (doc_term, doc) in docs_with_term {
        let doc_length = match doc_stats_map.get(&doc.id) {
            Some((total_terms, _)) => *total_terms as f64,
            None => continue,
        };
        
        let term_freq = doc_term.frequency as f64;
        
        // BM25 formula
        let numerator = term_freq * (k1 + 1.0);
        let denominator = term_freq + k1 * (1.0 - b + b * (doc_length / avgdl));
        let bm25_contribution = idf * (numerator / denominator);
        
        // Accumulate scores
        doc_scores
            .entry(doc.id)
            .or_insert_with(|| /* ... */)
            .4 += bm25_contribution as f32;
    }
}
```

#### Phase 4: Filtering and Ranking

```rust
// Filter by min_score, sort, truncate
let mut results: Vec<Bm25Result> = doc_scores
    .into_iter()
    .filter(|(_, _, _, _, score)| *score >= min_score)
    .map(|(filepath, line_number, document_id, line_content, score)| Bm25Result {
        document_id, filepath, line_number, line_content, score,
    })
    .collect();

results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
results.truncate(limit);
```

## Performance Characteristics

### Time Complexity
- **Best Case**: O(1) - Query term not in database
- **Average Case**: O(T × D × L) where T = terms, D = docs with terms, L = avg doc length
- **Worst Case**: O(T × N) where N = total documents

### Space Complexity
- **O(N)** for storing document statistics (one-time cost)
- **O(D)** for query execution where D = matching documents
- **O(V)** for vocabulary where V = unique terms

### Optimization Techniques

1. **Precomputed Statistics**: `document_stats` table stores total_terms and unique_terms
2. **HashMap Lookups**: O(1) document stats retrieval
3. **Database Indexes**: Fast term and document lookups
4. **Early Filtering**: Skip documents below score threshold

## BM25 vs TF-IDF Comparison

### Key Differences

| Aspect | TF-IDF | BM25 |
|--------|--------|------|
| **Term Frequency** | Linear: f | Saturated: f×(k1+1)/(f+k1×...) |
| **Length Normalization** | None | Yes (via parameter b) |
| **IDF Formula** | log(N/df) | log((N-df+0.5)/(df+0.5) |
| **Long Documents** | Favored (more terms) | Penalized |
| **Short Documents** | Penalized (fewer terms) | Favored (if matches) |
| **Common Terms** | Downweighted | Downweighted more aggressively |

### When BM25 Excels

1. **Variable Length Documents**
   - Example: Searching across one-line config files and multi-page docs
   - BM25 prevents long docs from dominating results

2. **Term Frequency Saturation**
   - Example: "config" appears 50 times in one doc, 2 times in another
   - TF-IDF: 50× vs 2× (25× difference)
   - BM25: ~2.0 vs ~1.8 (minimal difference)

3. **Precise Queries**
   - Example: "function signature parameter"
   - Better at matching exact phrases in short docs

### Example: Length Normalization Impact

**Documents**:
```
D1: "docker" (1 term, short)
D2: "docker is a container platform that runs applications..." (15 terms, long)
```

**Query**: "docker"

**TF-IDF** (no length normalization):
```
D1: TF-IDF = 1 × IDF(docker)
D2: TF-IDF = 1 × IDF(docker)
→ Equal scores (doesn't account for length)
```

**BM25** (with length normalization):
```
D1: Short → boosted
D2: Long  → penalized
→ D1 ranks higher (more precise match)
```

## Parameter Tuning

### Default Values (Recommended)

```rust
k1 = 1.2  // Term frequency saturation
b  = 0.75  // Length normalization
```

### Tuning Guidelines

#### k1 (Term Frequency Saturation)

**Lower (0.5 - 1.0)**:
- More term frequency impact
- Good for: Short queries, exact phrase matching
- Bad for: Long documents with repeated terms

**Higher (1.5 - 2.0)**:
- Less term frequency impact
- Good for: Penalizing spam, diverse vocabulary
- Bad for: Queries where frequency matters

**Example**: Finding "error error error" in logs
```bash
k1 = 0.8: High TF impact → ranks repeated "error" high
k1 = 2.0: Low TF impact → treats "error error" same as "error"
```

#### b (Length Normalization)

**Lower (0.5 - 0.7)**:
- Less length normalization
- Good for: Searching books, long articles
- Bad for: Mixed short/long content (code + docs)

**Higher (0.8 - 1.0)**:
- More length normalization
- Good for: Code, config files, short docs
- Bad for: Long form content where length shouldn't matter

**Example**: Searching code repository
```bash
b = 0.5: Long functions not penalized much
b = 1.0: Short functions (precise matches) prioritized
```

## When BM25 Works Best

### Strengths

1. **Mixed-Length Documents**
   - Handles one-line configs and multi-page docs equally
   - Example: Code repository with comments + code

2. **Term Frequency Saturation**
   - Prevents term spamming from dominating
   - Example: "error error error error" ≈ "error" (diminishing returns)

3. **Precise Phrase Matching**
   - Rewards short docs with exact matches
   - Example: Finding function definitions vs explanations

4. **Common Query Terms**
   - Aggressively downweights ubiquitous terms
   - Example: "config" in every document → strong penalty

### Weaknesses

1. **Parameter Sensitivity**
   - Results vary significantly with k1 and b
   - Requires tuning for different corpora

2. **Long Query Penalty**
   - Multi-term queries can dilute score
   - Example: "a b c d e f g" each adds small contribution

3. **Rare Terms in Long Docs**
   - Can still be over-penalized
   - Example: Rare term in 1000-line doc gets lower score

## Usage Examples

### Default Search
```bash
kb-search similar-grep \
  --bundle-name docs \
  --search-text "function signature" \
  --min-bm25-score 0.5 \
  --limit 10
```

### High Precision (Short Documents)
```bash
kb-search similar-grep \
  --bundle-name code \
  --search-text "docker container run" \
  --min-bm25-score 0.8 \
  --limit 5
```

### Broad Search (Include Longer Documents)
```bash
kb-search similar-grep \
  --bundle-name docs \
  --search-text "introduction overview" \
  --min-bm25-score 0.3 \
  --limit 20
```

## Integration with TF-IDF

BM25 and TF-IDF run **in parallel**:

```rust
let (tfidf_results, bm25_results) = tokio::try_join!(
    tfidf_search(db, query, limit, min_tf_idf_score, min_bm25_score),
    bm25_search(db, query, limit, min_tf_idf_score, min_bm25_score)
)?;
```

**Combined Score**:
```rust
combined_score = tfidf_score.max(bm25_score)
```

**Benefits**:
- **TF-IDF**: Identifies rare terms, good for domain-specific searches
- **BM25**: Handles length variation, good for mixed-length corpora
- **Combined**: Best of both, maximum coverage

## Code Reference

### Main Function
```rust
pub async fn bm25_search(
    db: &DatabaseConnection,
    query: &str,
    limit: usize,
    min_score: f32,
) -> anyhow::Result<Vec<Bm25Result>>
```

### Data Structures
```rust
#[derive(Debug, Clone)]
pub struct Bm25Result {
    pub document_id: i64,
    pub filepath: String,
    pub line_number: i64,
    pub line_content: String,
    pub score: f32,
}
```

### Dependencies
- `sea_orm::EntityTrait`: Database queries
- `sea_orm::QueryFilter`: WHERE clauses
- `sea_orm::PaginatorTrait`: Count operations
- `std::collections::HashMap`: Stats lookup

## Score Interpretation

### Score Ranges

**Positive Scores** (> 0):
- Document contains relevant query terms
- Higher score = more relevant

**Zero Score** (= 0):
- Document contains query terms but:
  - Terms are very common, OR
  - Document is very long with few matches

**Negative Scores** (< 0):
- Document contains query terms that are:
  - Extremely common across corpus
  - In long documents (length penalty)
- Negative scores are filtered by `min_bm25_score` threshold

### Threshold Guidelines

**Default**: `min_bm25_score = 0.5`

**Recommendations**:
- **0.3 - 0.5**: Inclusive search, include borderline matches
- **0.5 - 0.8**: Standard search, good balance
- **0.8 - 1.5**: Exclusive search, only high-confidence matches
- **> 1.5**: Very specific, exact-like matches

## Mathematical Properties

### Properties

1. **Bounded**: Unlike TF-IDF, BM25 can produce negative scores
2. **Parameterized**: Results depend on k1 and b choices
3. **Length-Sensitive**: Explicitly accounts for document length
4. **Saturating**: Term frequency has diminishing returns

### IDF Properties

**Smoothing**: The +0.5 terms prevent division by zero:
```
df(qi) = N: IDF = log((N - N + 0.5) / (N + 0.5)) = log(0.5) < 0
```

**Negative IDF**: Terms appearing in >50% of documents have negative IDF
- Prevents spammy terms from contributing positively
- Strong penalty for very common terms

## Summary

BM25 provides:
- **Length Normalization**: Handles variable-length documents
- **Term Saturation**: Prevents term spamming
- **Proven Effectiveness**: Standard in information retrieval
- **Tunable**: Parameters can be optimized for specific corpora

**Best used for**:
- Mixed-length document collections
- Code repositories with varying file sizes
- Precise phrase matching in short documents
- Collections with common stop words

**Works synergistically with**:
- TF-IDF (complementary strengths)
- Combined search gives comprehensive results
