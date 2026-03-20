use thiserror::Error;

#[derive(Debug, Error)]
pub enum LadybugError {
    #[error("Database error: {0}")]
    Database(String),

    #[error("Query execution error: {0}")]
    QueryExecution(String),

    #[error("Unknown resource: {0}")]
    UnknownResource(String),

    #[error("Unknown prompt: {0}")]
    UnknownPrompt(String),

    #[error("Unknown tool: {0}")]
    UnknownTool(String),

    #[error("Missing arguments: {0}")]
    MissingArguments(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<LadybugError> for rmcp::ErrorData {
    fn from(err: LadybugError) -> Self {
        Self::internal_error(err.to_string(), None)
    }
}
