pub const STORAGE_DIR_NAME: &str = "kleiskb";

// when this limit is reached, output is saved and claude's told to read it
pub const MAXIMUM_OUTPUT_SIZE: usize = 20_000;

pub const TFIDF_MIN_SCORE: f32 = 0.5; // Default minimum TF-IDF score
pub const BM25_MIN_SCORE: f32 = 0.5; // Default minimum BM25 score
pub const SEARCH_LIMIT: usize = 10; // Default number of results to return
