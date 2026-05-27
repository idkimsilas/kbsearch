# Getting Started Guide

## Welcome to the Knowledge Base Search System!

This guide will help you quickly get started with bundling and searching your knowledge bases. Whether you have documentation, code repositories, or research papers, this system will help you find information fast.

## Table of Contents

1. [Installation](#installation)
2. [Your First Bundle](#your-first-bundle)
3. [Basic Search](#basic-search)
4. [Common Workflows](#common-workflows)
5. [Troubleshooting](#troubleshooting)

---

## Installation

### Prerequisites

The system is built with Rust and requires Rust toolchain to be installed.

**Check if Rust is installed:**
```bash
rustc --version
# Should show: rustc 1.X.X or higher
```

**If not installed:**
```bash
# Install Rust using rustup
curl --proto '=https' --tlsv1.2 -xSf https://sh.rustup.rs | sh
```

### Build the Tools

```bash
# Clone the repository
cd /path/to/kleiskb

# Build all tools in release mode
cargo build --release

# Verify binaries are created
ls target/release/kbmng target/release/kb-search
```

**Optional**: Add to your PATH for easier access:
```bash
export PATH="$PATH:/path/to/kleiskb/target/release"
```

---

## Your First Bundle

### What is a Bundle?

A **bundle** is a compressed archive containing:
- Your source files (documentation, code, etc.)
- A search index (SQLite database)
- Metadata (description, creator)

### Step 1: Prepare Your Content

Organize your files in a directory:
```
my-knowledge/
├── README.md
├── docs/
│   ├── guide.md
│   └── api.md
└── src/
    ├── main.rs
    └── utils.rs
```

### Step 2: Create a Bundle

```bash
kbmng bundle \
  --input my-knowledge \
  --output my-knowledge.tar.gz \
  --desc "My project documentation and code"
```

**Parameters:**
- `--input`: Source directory
- `--output`: Bundle filename (.tar.gz extension recommended)
- `--desc`: Description of your bundle (optional)
- `--compression`: Compression level 0-9, default 6 (optional)

**What happens:**
- ✅ Scans all supported file types (99+ formats)
- ✅ Converts PDF files to markdown
- ✅ Indexes each line into the database
- ✅ Compresses everything into a bundle

**Output:**
```
MSG :: Bundling folder 'my-knowledge' into 'my-knowledge.tar.gz' with compression level 6
MSG :: preparing the database...
MSG :: preparing the bundle file...
MSG :: starting to bundle
MSG :: bundling file 'my-knowledge/README.md'
MSG :: bundling file 'my-knowledge/docs/guide.md'
MSG :: bundling file 'my-knowledge/src/main.rs'
MSG :: finished bundling
```

### Step 3: Import Your Bundle

```bash
kbmng import \
  --input my-knowledge.tar.gz \
  --bundle-name my-knowledge
```

**Your bundle is now ready to search!**

---

## Basic Search

### List Available Bundles

```bash
kb-search list
```

**Output:**
```
## List of bundles available

- **my-knowledge**
```

### Exact Match Search (like grep)

```bash
kb-search grep \
  --bundle-name my-knowledge \
  --pattern "function"
```

**Output:**
```
## Grep searching for pattern 'function' in bundle 'my-knowledge'

### Exact matches
**Found 5 matches**

#### src/main.rs
- **Line 10**: `fn main() {`
- **Line 25**: `fn helper_function() {`
```

### Semantic Search (TF-IDF + BM25)

**Find related concepts without exact matches:**

```bash
kb-search similar-grep \
  --bundle-name my-knowledge \
  --search-text "error handling"
```

**Output:**
```
## Similar grep searching for text 'error handling' in bundle 'my-knowledge'

### Similarity matches (TF-IDF + BM25)

**Found 3 matches**

#### src/utils.rs
- **Line 42**: `fn handle_error(err: Error) {` [TF-IDF: 2.45, BM25: 1.89, Combined: 2.45]
- **Line 67**: `pub fn error_to_string(e: Error) -> String {` [TF-IDF: 1.23, BM25: 0.98, Combined: 1.23]

#### docs/api.md
- **Line 15**: `# Error Handling` [TF-IDF: 1.56, BM25: 1.34, Combined: 1.56]
```

### Read File Contents

```bash
kb-search read \
  --bundle-name my-knowledge \
  --filename src/main.rs \
  --limit 20
```

**Output:**
```
1→fn main() {
2→    println!("Hello, world!");
3→    ...
```

---

## Common Workflows

### Workflow 1: Code Repository Search

**Goal**: Search through your codebase efficiently

```bash
# 1. Create bundle from code directory
kbmng bundle \
  --input ~/projects/my-app \
  --output my-app.tar.gz \
  --desc "My application codebase"

# 2. Import
kbmng import \
  --input my-app.tar.gz \
  --bundle-name my-app

# 3. Search for function definitions
kb-search similar-grep \
  --bundle-name my-app \
  --search-text "database connection setup" \
  --limit 10

# 4. Search in specific file types only
kb-search similar-grep \
  --bundle-name my-app \
  --search-text "authentication" \
  --glob-filter "**/*.rs" \
  --limit 5
```

### Workflow 2: Documentation Search

**Goal**: Find relevant documentation across multiple docs

```bash
# 1. Bundle documentation directory
kbmng bundle \
  --input ~/docs/kubernetes \
  --output k8s-docs.tar.gz \
  --desc "Kubernetes documentation"

# 2. Search for pod configuration
kb-search similar-grep \
  --bundle-name k8s-docs \
  --search-text "pod resource limits" \
  --limit 15

# 3. Find files related to networking
kb-search glob \
  --bundle-name k8s-docs \
  --pattern "**/*network*"
```

### Workflow 3: Research Paper Analysis

**Goal**: Search across PDF research papers

```bash
# 1. Bundle papers (PDFs are auto-converted to markdown)
kbmng bundle \
  --input ~/papers/ml-research \
  --output ml-papers.tar.gz \
  --desc "Machine learning research papers"

# 2. Search for specific techniques
kb-search similar-grep \
  --bundle-name ml-papers \
  --search-text "neural network optimization" \
  --min-tf-idf-score 0.6 \
  --limit 20
```

### Workflow 4: Mixed Content Search

**Goal**: Search across code, docs, and config files

```bash
# 1. Bundle everything
kbmng bundle \
  --input ~/project-root \
  --output project.tar.gz \
  --desc "Complete project"

# 2. Semantic search across everything
kb-search similar-grep \
  --bundle-name project \
  --search-text "configuration settings" \
  --limit 10

# 3. Filter to only config files
kb-search similar-grep \
  --bundle-name project \
  --search-text "database" \
  --glob-filter "**/*.{json,yaml,toml}" \
  --limit 5
```

---

## Command Reference

### kbmng Commands

#### bundle
Create a compressed knowledge bundle.

```bash
kbmng bundle --input <dir> --output <file> [OPTIONS]
```

**Options:**
- `--compression <level>`: Compression (0-9, default 6)
- `--desc <text>`: Bundle description

**Example:**
```bash
kbmng bundle \
  --input ./docs \
  --output docs.tar.gz \
  --compression 9 \
  --desc "Technical documentation"
```

#### import
Import a bundle into the knowledge base.

```bash
kbmng import --input <file> --bundle-name <name>
```

**Example:**
```bash
kbmng import \
  --input docs.tar.gz \
  --bundle-name my-docs
```

#### list
List all bundles in the knowledge base.

```bash
kbmng list
```

**Output:** Table showing bundle names, owners, and descriptions.

#### remove
Remove a bundle from the knowledge base.

```bash
kbmng remove --bundle-name <name>
```

**Example:**
```bash
kbmng remove --bundle-name old-docs
```

### kb-search Commands

#### list
List all available bundles.

```bash
kb-search list
```

#### glob
Find files matching glob patterns.

```bash
kb-search glob --bundle-name <name> --pattern <pattern>
```

**Patterns:**
- `*.md` - All markdown files at root
- `**/*.rs` - All Rust files recursively
- `docs/**/*.md` - All markdown files in docs/

**Example:**
```bash
kb-search glob \
  --bundle-name my-app \
  --pattern "src/**/*.rs"
```

#### grep
Search for exact text patterns.

```bash
kb-search grep --bundle-name <name> --pattern <regex> [OPTIONS]
```

**Options:**
- `--glob-filter <pattern>`: Filter files before searching

**Example:**
```bash
kb-search grep \
  --bundle-name docs \
  --pattern "TODO|FIXME" \
  --glob-filter "**/*.rs"
```

#### similar-grep
Find semantically similar content using TF-IDF + BM25.

```bash
kb-search similar-grep \
  --bundle-name <name> \
  --search-text <query> \
  [OPTIONS]
```

**Options:**
- `--min-tf-idf-score <score>`: Minimum TF-IDF score (default: 0.5)
- `--min-bm25-score <score>`: Minimum BM25 score (default: 0.5)
- `--limit <n>`: Maximum results (default: 10)
- `--glob-filter <pattern>`: Filter files

**Examples:**

High precision search:
```bash
kb-search similar-grep \
  --bundle-name docs \
  --search-text "kubernetes deployment" \
  --min-tf-idf-score 0.8 \
  --min-bm25-score 0.8 \
  --limit 5
```

Broad search:
```bash
kb-search similar-grep \
  --bundle-name docs \
  --search-text "api configuration" \
  --min-tf-idf-score 0.3 \
  --min-bm25-score 0.3 \
  --limit 20
```

With file filtering:
```bash
kb-search similar-grep \
  --bundle-name code \
  --search-text "async function" \
  --glob-filter "**/*.ts" \
  --limit 10
```

#### read
Read file contents with line numbers.

```bash
kb-search read \
  --bundle-name <name> \
  --filename <file> \
  [OPTIONS]
```

**Options:**
- `--offset <n>`: Start reading from line n
- `--limit <n>`: Number of lines to read

**Example:**
```bash
# Read first 50 lines
kb-search read \
  --bundle-name docs \
  --filename api.md \
  --limit 50

# Read lines 100-150
kb-search read \
  --bundle-name docs \
  --filename api.md \
  --offset 100 \
  --limit 50
```

---

## Understanding Search Results

### TF-IDF + BM25 Scores

Each result shows three scores:

```
[TF-IDF: 2.45, BM25: 1.89, Combined: 2.45]
```

- **TF-IDF Score**: Term frequency × inverse document frequency
  - High when: Rare terms appear in document
  - Low when: Common terms or few matches
  
- **BM25 Score**: Term frequency with length normalization
  - High when: Document is short and matches are precise
  - Low when: Document is long or terms are very common
  
- **Combined Score**: Maximum of both scores
  - Used for ranking
  - Gives the best score from either algorithm

### Score Interpretation

**Score Ranges:**
- **0.0 - 0.5**: Weak match, might be relevant
- **0.5 - 1.5**: Good match, likely relevant
- **1.5 - 3.0**: Strong match, very relevant
- **> 3.0**: Excellent match, highly relevant

**Examples:**

```
[TF-IDF: 0.00, BM25: 0.00, Combined: 0.00]
→ Not found (below threshold)

[TF-IDF: 0.45, BM25: 0.38, Combined: 0.45]
→ Weak match, maybe relevant

[TF-IDF: 2.12, BM25: 1.87, Combined: 2.12]
→ Good match, relevant content

[TF-IDF: 3.45, BM25: 2.89, Combined: 3.45]
→ Excellent match, highly relevant
```

---

## Tips and Tricks

### Better Search Results

1. **Use specific, descriptive queries**
   - ✅ "docker container networking configuration"
   - ❌ "docker stuff"

2. **Adjust score thresholds**
   - Increase for precision: `--min-tf-idf-score 0.8`
   - Decrease for recall: `--min-tf-idf-score 0.3`

3. **Use glob filters to narrow scope**
   - `--glob-filter "**/*.md"` for documentation only
   - `--glob-filter "src/**/*.rs"` for Rust source only

4. **Chain commands with pipes** (bash/zsh)
   ```bash
   kb-search list | grep "docs" | awk '{print $2}' | xargs -I {} kb-search similar-grep --bundle-name {} --search-text "api"
   ```

### Performance Tips

1. **Bundle size**: Larger bundles still search fast (~20ms)
2. **Limit results**: Use `--limit` for faster display
3. **Filter early**: Use `--glob-filter` to reduce search space

### File Organization

**Recommended bundle structures:**
```
project-bundle/
├── docs/           # Documentation
├── src/            # Source code
├── examples/       # Examples
└── README.md       # Overview
```

**One bundle per project** is usually best.

---

## Troubleshooting

### "Bundle doesn't exist"

**Problem:** `kb-search similar-grep` says bundle doesn't exist

**Solution:**
```bash
# Check what bundles are imported
kb-search list

# If not listed, import it
kbmng import --input <file.tar.gz> --bundle-name <name>
```

### "No index found for this bundle"

**Problem:** Old bundle format (PolarisDB) or corrupted bundle

**Solution:**
```bash
# Re-bundle with new format
kbmng bundle --input <directory> --output <new-bundle.tar.gz

# Import with new name
kbmng import --input <new-bundle.tar.gz> --bundle-name <name>
```

### "No matches found"

**Problem:** Search query doesn't match anything or threshold too high

**Solution:**
```bash
# Lower the score threshold
kb-search similar-grep \
  --bundle-name <name> \
  --search-text "<query>" \
  --min-tf-idf-score 0.3 \
  --min-bm25-score 0.3

# Try different search terms
kb-search similar-grep \
  --bundle-name <name> \
  --search-text "<alternative-query>"
```

### Build Errors

**Problem:** Compilation fails

**Solution:**
```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

### Performance Issues

**Problem:** Search is slow

**Solution:**
```bash
# Use glob-filter to reduce search space
kb-search similar-grep \
  --bundle-name <name> \
  --search-text "<query>" \
  --glob-filter "**/*.md"

# Reduce result limit
kb-search similar-grep \
  --bundle-name <name> \
  --search-text "<query>" \
  --limit 5
```

---

## Next Steps

Now that you're up and running:

1. **Explore your content**: Use `kb-search glob` to discover files
2. **Try different searches**: Exact match with `grep`, semantic with `similar-grep`
3. **Read the context**: Use `kb-search read` to view matched lines in detail
4. **Organize knowledge**: Create multiple bundles for different topics

For advanced usage and technical details, see:
- [Technical Documentation](../technical/00-system-overview.md)
- [Developer Guide](../developer/01-project-structure.md)
- [Algorithm Details](../technical/01-tfidf-algorithm.md)
