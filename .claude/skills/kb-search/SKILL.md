---
name: kb-search
description: Knowledge Base Search Tool for searching and reading indexed knowledge bundles. Supports pattern matching, regex, and semantic similarity search.
---

# kb-search: Knowledge Base Search Tool

kb-search is a command-line tool for searching and reading indexed knowledge bundles. It provides powerful search capabilities including pattern matching, regex search, and semantic similarity search.

## Prerequisites

Before using kb-search, ensure you have knowledge bundles installed. Use the `list` command to see available bundles.

## Commands

### List Bundles

Get all available knowledge bundles.

```bash
kb-search list
```

**Output**: Markdown-formatted list of bundles with descriptions

**Example**:
```bash
$ kb-search list
# docker-docs
Docker documentation and reference

# rust-std
Rust standard library documentation
```

---

### Glob: Pattern Matching

Find files matching a glob pattern within a bundle.

```bash
kb-search glob --bundle-name <name> --pattern <pattern>
```

**Parameters**:
- `bundle-name` (required): Name of the bundle to search
- `pattern` (required): Glob pattern (e.g., `*.rs`, `src/**/*.md`, `**/*.toml`)

**Output**: Markdown list of matching file paths

**Examples**:
```bash
# Find all Rust files
kb-search glob --bundle-name rust-std --pattern "*.rs"

# Find all markdown files in src directory
kb-search glob --bundle-name docker-docs --pattern "src/**/*.md"

# Find all TOML configuration files
kb-search glob --bundle-name my-project --pattern "**/*.toml"
```

---

### Grep: Regex Search

Search for text patterns using regular expressions across all files in a bundle.

```bash
kb-search grep --bundle-name <name> --pattern <regex> [--glob-filter <pattern>]
```

**Parameters**:
- `bundle-name` (required): Name of the bundle to search
- `pattern` (required): Regular expression pattern
- `glob-filter` (optional): Glob pattern to filter files before searching (e.g., `src/**/*.md`, `*.rs`)

**Output**: Matches with line numbers, grouped by file (Markdown format)

**Examples**:
```bash
# Search for exact text
kb-search grep --bundle-name rust-std --pattern "Vec::new"

# Search for function definitions
kb-search grep --bundle-name rust-std --pattern "fn \w+"

# Search for TODO comments
kb-search grep --bundle-name my-project --pattern "TODO|FIXME"

# Search only in markdown files (all directories)
kb-search grep --bundle-name docker-docs --pattern "image" --glob-filter "**/*.md"

# Search only in specific file type at root level
kb-search grep --bundle-name my-project --pattern "TODO" --glob-filter "*.md"
```

---

### Similar Grep: Semantic Search (TF-IDF + BM25)

Find semantically similar content using TF-IDF and BM25 algorithms. Best for finding related concepts without exact matches. Runs both algorithms and combines results for comprehensive scoring.

```bash
kb-search similar-grep --bundle-name <name> --search-text <text> [--min-tf-idf-score <0.5>] [--min-bm25-score <0.5>] [--limit <10>] [--glob-filter <pattern>]
```

**Parameters**:
- `bundle-name` (required): Name of the bundle to search
- `search-text` (required): Text to find similar content for
- `min-tf-idf-score` (optional): Minimum TF-IDF score threshold (default: 0.5)
- `min-bm25-score` (optional): Minimum BM25 score threshold (default: 0.5)
- `limit` (optional): Maximum number of results (default: 10)
- `glob-filter` (optional): Glob pattern to filter results by file path (e.g., `src/**/*.md`, `docs/*.txt`)

**Output**: Ranked results with both TF-IDF and BM25 scores displayed, plus combined score (Markdown format)

**Examples**:
```bash
# Find content about memory management (semantic search)
kb-search similar-grep --bundle-name rust-std --search-text "how to manage memory"

# Find similar concepts with higher threshold
kb-search similar-grep --bundle-name docker-docs --search-text "container networking" --min-tf-idf-score 0.7 --min-bm25-score 0.7

# Get more results
kb-search similar-grep --bundle-name my-project --search-text "error handling" --limit 20

# Semantic search only in markdown files (all directories)
kb-search similar-grep --bundle-name docker-docs --search-text "container networking" --glob-filter "**/*.md"

# Search with higher threshold in specific file pattern
kb-search similar-grep --bundle-name my-project --search-text "error handling" --glob-filter "src/**/*.rs" --min-tf-idf-score 0.8
```

**Note**: Requires a pre-built index for the bundle. Results show both TF-IDF and BM25 scores for transparency.

---

### Read: File Contents

Read file contents with optional pagination.

```bash
kb-search read --bundle-name <name> --filename <file> [--offset <num>] [--limit <num>]
```

**Parameters**:
- `bundle-name` (required): Name of the bundle containing the file
- `filename` (required): Name of the file to read
- `offset` (optional): Line number to start reading from (default: 0)
- `limit` (optional): Number of lines to read (default: all lines)

**Output**: File contents with line numbers in format `{line_number}→{content}`

**Examples**:
```bash
# Read entire file
kb-search read --bundle-name rust-std --filename "src/collections/mod.rs"

# Read first 50 lines
kb-search read --bundle-name rust-std --filename "src/collections/mod.rs" --limit 50

# Read lines 100-150
kb-search read --bundle-name rust-std --filename "src/collections/mod.rs" --offset 100 --limit 50
```

---

## Usage Patterns

### Workflow 1: Discover and Explore

1. List available bundles: `kb-search list`
2. Find files of interest: `kb-search glob --bundle-name <name> --pattern "*.md"`
3. Read specific files: `kb-search read --bundle-name <name> --filename <file>`

### Workflow 2: Exact Text Search

1. Search for exact pattern: `kb-search grep --bundle-name <name> --pattern "<text>"`
2. Read matching files for context: `kb-search read --bundle-name <name> --filename <file>`

### Workflow 3: Semantic Exploration

1. Semantic search for concept: `kb-search similar-grep --bundle-name <name> --search-text "<concept>"`
2. Explore top matches: `kb-search read --bundle-name <name> --filename <file>`

## Command Comparison

| Command | Best For | Search Type | Speed |
|---------|----------|-------------|-------|
| **Glob** | Finding files by pattern | File path matching | Fast |
| **Grep** | Exact text search | Regular expressions | Fast |
| **SimilarGrep** | Finding related concepts | TF-IDF + BM25 | Fast |
| **Read** | Viewing file contents | N/A | Fast |

## When to Use Each Command

- **Use Glob** when you know the file type or location but not the specific file
- **Use Grep** when you know the exact text or pattern you're looking for
- **Use SimilarGrep** when you want to find related concepts but don't know exact terms
- **Use Read** when you need to view the full content of a specific file

## Output Handling

- Most commands return Markdown-formatted results
- Results larger than 50,000 characters are saved to session files
- Read command uses line number format: `{line_number}→{content}`
