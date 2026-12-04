use serde::Serialize;
use specta::Type;

#[derive(Serialize, Debug, Type)]
#[serde(tag = "code", content = "message")]
pub enum AppError {
    NotFound(String),
    Validation(String),
    CardinalityViolation(String),
    CategoryMismatch(String),
    SqlSyntax(String),
    FileSystem(String),
    Database(String),
}

pub type CmdResult<T> = Result<T, AppError>;

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        AppError::Database(err.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::Validation(format!("Error al procesar JSON: {}", err))
    }
}
