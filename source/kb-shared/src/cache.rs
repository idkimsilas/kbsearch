use std::sync::OnceLock;

static CACHE_PATH: OnceLock<String> = OnceLock::new();

const CACHE_PREFIX: &str = "kbmng_cache_";

pub fn file() -> String {
    let cache_dir = CACHE_PATH.get().expect("Cache has not been initialized");

    format!("{}/{CACHE_PREFIX}{}", cache_dir, uuid::Uuid::new_v4())
}

pub fn embedder_cache() -> String {
    let cache_dir = CACHE_PATH.get().expect("Cache has not been initialized");

    format!("{}/{CACHE_PREFIX}embedder_model", cache_dir)
}

pub fn initialize() {
    let cache_dir = std::env::temp_dir();

    CACHE_PATH
        .set(cache_dir.to_string_lossy().to_string())
        .unwrap_or_else(|_| panic!("cache has already been initialized"));
}
