use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("JSONL parse error: {0}")]
    JsonlParse(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Search index error: {0}")]
    SearchIndex(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("File watcher error: {0}")]
    Watcher(String),

    #[error("Path error: {0}")]
    Path(String),
}

impl From<tantivy::TantivyError> for AppError {
    fn from(e: tantivy::TantivyError) -> Self {
        AppError::SearchIndex(e.to_string())
    }
}

impl From<tantivy::query::QueryParserError> for AppError {
    fn from(e: tantivy::query::QueryParserError) -> Self {
        AppError::SearchIndex(e.to_string())
    }
}

impl From<AppError> for String {
    fn from(e: AppError) -> Self {
        e.to_string()
    }
}
