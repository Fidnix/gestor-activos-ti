use rusqlite::{ErrorCode, types::Type};
use serde::de::DeserializeOwned;

pub fn es_violacion_fk(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(ffi_err, _)
            if ffi_err.code == ErrorCode::ConstraintViolation
    )
}

pub fn parse_json_opt<T: DeserializeOwned>(
    raw: Option<String>,
    col_idx: usize,
) -> rusqlite::Result<Option<T>> {
    match raw {
        Some(s) => serde_json::from_str(&s).map(Some).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(col_idx, Type::Text, Box::new(e))
        }),
        None => Ok(None),
    }
}
