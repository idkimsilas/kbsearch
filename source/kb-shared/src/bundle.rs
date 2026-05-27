#[derive(serde::Serialize, serde::Deserialize)]
pub struct BundleMetadata {
    pub owner: String,
    pub desc: String,
}
