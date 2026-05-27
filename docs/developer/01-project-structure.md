# Project Structure

## Overview

The Knowledge Base Search System is organized as a Cargo workspace with three main crates. This document explains how the code is organized, the purpose of each module, and how they work together.

## Directory Structure

```
kleiskb/
├── source/                          # Source code workspace
│   ├── kb-shared/                   # Shared library
│   │   ├── src/
│   │   │   ├── db/                  # Database layer
│   │   │   │   ├── entities/         # SeaORM entities
│   │   │   │   │   ├── document.rs
│   │   │   │   │   ├── document_stats.rs
│   │   │   │   │   ├── document_term.rs
│   │   │   │   │   └── term.rs
│   │   │   │   ├── migration.rs      # Database migrations
│   │   │   │   └── mod.rs            # DB utilities
│   │   │   ├── search/               # Search algorithms
│   │   │   │   ├── tfidf.rs          # TF-IDF implementation
│   │   │   │   ├── bm25.rs           # BM25 implementation
│   │   │   │   └── mod.rs            # Combined search, tokenization
│   │   │   ├── bundle.rs             # Bundle metadata
│   │   │   ├── cache.rs              # Temporary file management
│   │   │   ├── collection.rs         # Field constants
│   │   │   └── lib.rs                # Library exports
│   │   └── Cargo.toml                # Dependencies
│   │
│   ├── kbmng/                        # Bundle manager
│   │   ├── src/
│   │   │   ├── app/
│   │   │   │   ├── bundle/           # Bundle creation logic
│   │   │   │   │   └── mod.rs
│   │   │   │   └── import/            # Bundle import logic
│   │   │   ├── cli.rs                 # Command-line interface
│   │   │   └── main.rs
│   │   └── Cargo.toml
│   │
│   └── kb-search/                   # Search interface
│       ├── src/
│       │   ├── app/
│       │   │   ├── similar_grep/      # Semantic search (TF-IDF + BM25)
│       │   │   │   └── mod.rs
│       │   │   ├── grep/             # Exact pattern search
│       │   │   ├── glob/             # File pattern matching
│       │   │   ├── list/             # Bundle listing
│       │   │   └── read/             # File content viewing
│       │   ├── cli.rs                # Command-line interface
│       │   ├── constants.rs         # Default values
│       │   └── main.rs
│       └── Cargo.toml
│
├── target/                          # Build artifacts
│   ├── debug/                       # Debug builds
│   └── release/                     # Release builds
│
├── test/                            # Test files
│   └── test_kb_tools.py             # Python test suite
│
└── docs/                            # Documentation
    ├── user/                        # User guides
    ├── technical/                   # Technical docs
    ├── developer/                   # Developer guides
    └── reference/                   # Reference material
```

## Crate Dependencies

```
┌─────────────┐
│   kbmng     │
└──────┬──────┘
       │
       │ depends on
       ▼
┌─────────────┐         ┌─────────────┐
│  kb-shared  │◄────────│  kb-search  │
└─────────────┘         └─────────────┘
```

**Dependency Rules**:
- `kbmng` → `kb-shared` (read-only access)
- `kb-search` → `kb-shared` (read-only access)
- `kbmng` ⟷ `kb-search` (independent, no direct dependency)

## kb-shared: Core Library

**Purpose**: Provides shared functionality, data models, and search algorithms

### Key Modules

#### `db/` - Database Layer

**Purpose**: Database schema, entities, and connection management

**Files**:
- `entities/document.rs` - Document entity (represents a line)
- `entities/document_stats.rs` - Statistics for BM25 scoring
- `entities/document_term.rs` - Junction table (term frequencies)
- `entities/term.rs` - Unique terms across corpus
- `migration.rs` - Database schema migrations
- `mod.rs` - Database connection utilities

**Key Types**:
```rust
// Document: Each line becomes a document
pub struct Model {
    pub id: i64,                    // Auto-increment primary key
    pub filepath: String,            // Original file path
    pub line_number: i64,            // Line in source file
    pub line_content: String,        // Original text
}

// Term: Unique words across all documents
pub struct Model {
    pub id: i64,                    // Auto-increment primary key
    pub term_text: String,           // Normalized, unique term
}

// DocumentTerm: Term frequency per document
pub struct Model {
    pub id: i64,                    // Auto-increment primary key
    pub document_id: i64,            // FK → document.id
    pub term_id: i64,                // FK → term.id
    pub frequency: i64,              // Count of term in document
}
```

#### `search/` - Search Algorithms

**Purpose**: Implements TF-IDF and BM25 search algorithms

**Files**:
- `tfidf.rs` - TF-IDF algorithm implementation
- `bm25.rs` - BM25 algorithm implementation
- `mod.rs` - Combined search, tokenization, normalization

**Key Functions**:
```rust
// Tokenize text into terms
pub fn tokenize_text(text: &str) -> Vec<String>

// Normalize text (lowercase, remove special chars)
pub fn normalize_line(line: &str) -> String

// Combined search (runs both algorithms)
pub async fn search(
    db: &DatabaseConnection,
    query: &str,
    limit: usize,
    min_tf_idf_score: f32,
    min_bm25_score: f32,
) -> anyhow::Result<Vec<SearchResult>>
```

**Key Types**:
```rust
pub struct SearchResult {
    pub filepath: String,
    pub line_number: i64,
    pub line_content: String,
    pub tfidf_score: f32,       // TF-IDF score
    pub bm25_score: f32,        // BM25 score
    pub combined_score: f32,    // Max of both
}
```

#### Supporting Modules

**`bundle.rs`**: Bundle metadata structure
```rust
pub struct BundleMetadata {
    pub owner: String,           // Bundle creator
    pub desc: String,            // Bundle description
}
```

**`cache.rs`**: Temporary file management
```rust
pub fn file() -> String          // Get temp file path
pub fn embedder_cache() -> String // Get embedder model cache path
pub fn initialize() -> anyhow::Result<()> // Setup cache directories
```

**`collection.rs`**: Field constants
```rust
pub const FIELD_FILEPATH: &str = "filepath";
pub const FIELD_INDEX: &str = "index";
pub const FIELD_LINE: &str = "line";
```

## kbmng: Bundle Manager

**Purpose**: Create and manage knowledge base bundles

### Key Modules

#### `app/bundle/` - Bundle Creation

**File**: `mod.rs`

**Purpose**: Converts directories into searchable bundles

**Workflow**:
```
Input directory
    ↓
[File Traversal]
    ↓
[PDF Conversion] (if needed)
    ↓
[Line Processing]
    - Read line-by-line
    - Tokenize into terms
    - Count frequencies
    ↓
[Database Insertion]
    - Insert document (line)
    - Insert/update terms
    - Insert document_term relationships
    - Insert document_stats
    ↓
[Bundle Creation]
    - Compress files (tar.gz)
    - Include SQLite database
    - Add metadata.yaml
    ↓
Output: bundle.tar.gz
```

**Key Functions**:
```rust
// Main bundling function
pub fn bundle(
    compression: u32,
    desc: Option<String>,
    input: String,
    output: String,
) -> anyhow::Result<()>

// File processing
async fn file_indexing(
    filename: &str,
    dest: &str,
    db: &DatabaseConnection,
) -> anyhow::Result<()>

// PDF conversion
fn prepare_pdf(pdf_filename: &str, markdown_filename: &str) 
    -> anyhow::Result<()>
```

**Data Flow**:
1. Create SQLite database in temp directory
2. Run migrations to create tables
3. For each file in input directory:
   - If PDF, convert to markdown
   - For each line:
     - Tokenize into terms
     - Insert document record
     - For each unique term:
       - Create term record (if not exists)
       - Create document_term record with frequency
     - Create document_stats record
4. Compress everything into tar.gz

#### `app/import/` - Bundle Import

**Purpose**: Extract and install bundles into knowledge base

**Key Functions**:
```rust
pub fn import(input: String, bundle_name: String) 
    -> anyhow::Result<()>
```

**Process**:
1. Extract tar.gz bundle
2. Move to `~/.local/share/kleiskb/kb/<bundle-name>/`
3. Verify bundle structure
4. Update bundle metadata

### CLI Commands

**`cli.rs`** defines these commands:
- `bundle` - Create new bundle
- `import` - Import bundle
- `list` - List all bundles
- `remove` - Remove bundle

## kb-search: Search Interface

**Purpose**: Search and explore knowledge base content

### Key Modules

#### `app/similar_grep/` - Semantic Search

**File**: `mod.rs`

**Purpose**: Execute TF-IDF + BM25 search and format results

**Workflow**:
```
User query
    ↓
[Open SQLite database]
    ↓
[Run Combined Search]
    - tokio::try_join both algorithms
    - Merge results by (filepath, line_number)
    - Calculate combined_score = max(tfidf, bm25)
    ↓
[Filter & Group]
    - Filter by min_tf_idf_score
    - Filter by min_bm25_score
    - Apply glob filter if provided
    ↓
[Format Output]
    - Group by filepath
    - Format as Markdown
    - Show all three scores
    ↓
Display results
```

**Key Functions**:
```rust
pub fn grep(
    bundle_name: &str,
    search_text: &str,
    min_tf_idf_score: f32,
    min_bm25_score: f32,
    limit: usize,
    glob_filter: Option<String>,
) -> anyhow::Result<()>
```

#### `app/grep/` - Exact Pattern Search

**Purpose**: Search using regular expressions (via `grep` crate)

**Use Case**: Finding exact text patterns, function names, etc.

#### `app/glob/` - File Pattern Matching

**Purpose**: Find files by glob pattern

**Use Case**: Discovering files by type or location

#### `app/read/` - File Viewing

**Purpose**: Display file contents with line numbers

**Use Case**: Reading search results in context

### CLI Commands

**`cli.rs`** defines these commands:
- `list` - List bundles
- `glob` - Find files by pattern
- `grep` - Exact pattern search
- `similar-grep` - Semantic search (TF-IDF + BM25)
- `read` - View file contents

### Configuration

**`constants.rs`** defines default values:
```rust
pub const TFIDF_MIN_SCORE: f32 = 0.5;
pub const BM25_MIN_SCORE: f32 = 0.5;
pub const SEARCH_LIMIT: usize = 10;
```

## Build System

### Workspace Configuration

**File**: `Cargo.toml` (workspace root)

```toml
[workspace]
members = ["source/*"]
resolver = "2"
```

### Build Commands

```bash
# Build all projects (debug)
cargo build

# Build all projects (release)
cargo build --release

# Build specific project
cargo build -p kbmng
cargo build -p kb-search
cargo build -p kb-shared

# Run tests
cargo test

# Run specific binary
cargo run -p kbmng -- bundle --help
cargo run -p kb-search -- list
```

## Module Dependencies

### Internal Dependencies

**kbmng** → kb-shared:
```rust
use kb_shared::db::entities::{document, document_term, term};
use kb_shared::db::{connect_database, Migrator};
use kb_shared::search::tokenize_text;
use kb_shared::bundle::BundleMetadata;
```

**kb-search** → kb-shared:
```rust
use kb_shared::search::{search, SearchResult};
use kb_shared::db::connect_database;
use kb_shared::bundle::BundleMetadata;
use kb_shared::cache;
```

### External Dependencies

**kb-shared**:
- `sea-orm`: Database ORM
- `sea-orm-migration`: Schema management
- `sea-query`: Query builder
- `tokio`: Async runtime
- `anyhow`: Error handling
- `serde`: Serialization
- `bm25_turbo`: BM25 library (not yet used, custom implementation instead)

**kbmng**:
- `pdf_oxide`: PDF to markdown conversion
- `flate2`: gzip compression
- `tar`: tar archive creation
- `clap`: CLI parsing
- `tokio`: Async runtime

**kb-search**:
- `grep`: Regular expression search
- `markdown-builder`: Output formatting
- `fast-glob`: File pattern matching

## Data Flow Diagrams

### Bundling Flow

```
┌────────────┐
│ Input Dir  │
└─────┬──────┘
      │
      ▼
┌─────────────────────┐
│  kbmng::bundle       │
│                      │
│  ┌────────────────┐  │
│  │ File Traversal │  │
│  └───────┬────────┘  │
│         │            │
│         ▼            │
│  ┌────────────────┐  │
│  │ PDF Conversion │  │
│  └───────┬────────┘  │
│         │            │
│         ▼            │
│  ┌────────────────┐  │
│  │ Tokenization   │  │
│  └───────┬────────┘  │
│         │            │
│         ▼            │
│  ┌────────────────┐  │
│  │ Database Write │  │
│  │ (kb-shared)    │  │
│  └───────┬────────┘  │
│         │            │
│         ▼            │
│  ┌────────────────┐  │
│  │ Compression    │  │
│  └───────┬────────┘  │
│         │            │
│         ▼            │
└─────────┴────────────┘
           │
           ▼
    ┌──────────┐
    │ Bundle   │
    │ .tar.gz  │
    └──────────┘
```

### Search Flow

```
┌──────────┐
│  Query   │
└─────┬────┘
      │
      ▼
┌─────────────────────┐
│ kb-search::similar_grep│
│                       │
│  ┌────────────────┐  │
│  │ Load Database  │  │
│  └───────┬────────┘  │
│         │            │
│         ▼            │
│  ┌────────────────┐  │
│  │ Tokenize Query │  │
│  │ (kb-shared)    │  │
│  └───────┬────────┘  │
│         │            │
│         ▼            │
│  ┌─────────────────────────┐│
│  │ Run TF-IDF (kb-shared)   ││
│  │ Run BM25 (kb-shared)      ││
│  └───────┬─────────────────┘│
│          │                  │
│          ▼                  │
│  ┌─────────────────────────┐│
│  │ Merge Results           ││
│  │ - Deduplicate          ││
│  │ - Combined score       ││
│  └───────┬─────────────────┘│
│          │                  │
│          ▼                  │
│  ┌─────────────────────────┐│
│  │ Filter & Sort           ││
│  └───────┬─────────────────┘│
│          │                  │
│          ▼                  │
│  ┌─────────────────────────┐│
│  │ Format as Markdown      ││
│  └─────────────────────────┘│
│          │                  │
└──────────┴──────────────────┘
           │
           ▼
    ┌──────────┐
    │ Results  │
    └──────────┘
```

## File Naming Conventions

### Source Files
- `mod.rs` - Module declarations
- `lib.rs` - Library exports (for crates)
- `main.rs` - Binary entry point
- `cli.rs` - Command-line interface

### Database Files
- `migration.rs` - Schema migrations
- `entities/*.rs` - SeaORM entities

### Test Files
- `test_kb_tools.py` - Integration tests
- `*.md` files in `test/input/` - Test data

## Conventions

### Error Handling
- Use `anyhow::Result<T>` for fallible functions
- Return descriptive error messages
- Use context: `.context("failed to open file")?`

### Async/Await
- Database operations are async
- Use `tokio::runtime::Runtime::new()?` for blocking-to-async conversion
- Use `tokio::try_join!` for parallel async operations

### Database IDs
- Always use `NotSet` for auto-increment fields
- Never hardcode IDs
- Let database generate primary keys

### Logging
- Use `msgln!()` for informational messages
- Use `warnln!()` for warnings
- Use `error!()` macro (not shown) for errors

## Import Patterns

### Standard Imports
```rust
// Database entities
use crate::db::entities::{document, document_stats, document_term, term};

// Search functions
use crate::search::{search, tokenize_text};

// Database utilities
use crate::db::{connect_database, Migrator};
```

### External Crates
```rust
// SeaORM
use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter, Set};

// Error handling
use anyhow::anyhow;

// Async runtime
use tokio::runtime::Runtime;
```

## Adding New Features

### Adding a New Search Algorithm

1. Create `kb-shared/src/search/new_algorithm.rs`
2. Implement public search function
3. Add to `kb-shared/src/search/mod.rs`:
   ```rust
   pub mod new_algorithm;
   pub use new_algorithm::{new_algorithm_search, NewAlgorithmResult};
   ```
4. Update `search()` function to run new algorithm
5. Add result to `SearchResult` struct
6. Update `similar_grep` to display new score

### Adding a New CLI Command

1. Add to enum in `cli.rs`:
   ```rust
   NewCommand {
       arg1: String,
       arg2: Option<String>,
   }
   ```
2. Add routing in `parse()`:
   ```rust
   Commands::NewCommand { arg1, arg2 } => {
       app::new_module::new_function(arg1, arg2)?;
   }
   ```
3. Implement function in `app/new_module/mod.rs`

## Testing Strategy

### Unit Tests
- Currently handled by `test/test_kb_tools.py`
- Uses subprocess to run CLI commands
- Tests real workflows from bundle creation to search

### Manual Testing
```bash
# Create test bundle
./target/release/kbmng bundle \
  --input test/input \
  --output test/test.tar.gz \
  --desc "Test bundle"

# Import bundle
./target/release/kbmng import \
  --input test/test.tar.gz \
  --bundle-name test

# Test search
./target/release/kb-search similar-grep \
  --bundle-name test \
  --search-text "docker container"

# Verify
./target/release/kb-search list
```

## Summary

The project structure provides:
- **Clear separation**: Each crate has a distinct purpose
- **Shared functionality**: kb-shared prevents code duplication
- **Type safety**: Rust + SeaORM prevent entire classes of bugs
- **Maintainability**: Clear module boundaries and responsibilities
- **Extensibility**: Easy to add new algorithms or commands
