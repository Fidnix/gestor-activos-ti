use core::fmt;
use rusqlite::{
    ToSql,
    types::{ToSqlOutput, Value as SqlValue, ValueRef},
};

use serde::{Deserialize, Serialize};
use specta;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, specta::Type)]
#[serde(untagged)]
pub enum ValorSql {
    Null,
    Bool(bool),
    Entero(i32),
    Decimal(f64),
    Texto(String),
    Lista(Vec<String>),
}

impl fmt::Display for ValorSql {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValorSql::Null => Ok(()),
            ValorSql::Bool(b) => write!(f, "{}", if *b { "Sí" } else { "No" }),
            ValorSql::Entero(n) => write!(f, "{}", n),
            ValorSql::Decimal(n) => write!(f, "{}", n),
            ValorSql::Texto(s) => write!(f, "{}", s),
            ValorSql::Lista(items) => write!(f, "{}", items.join(", ")),
        }
    }
}

impl From<&ValorSql> for SqlValue {
    fn from(val: &ValorSql) -> Self {
        match val {
            ValorSql::Null => SqlValue::Null,
            ValorSql::Bool(b) => SqlValue::Integer(if *b { 1 } else { 0 }),
            ValorSql::Entero(n) => SqlValue::Integer(*n as i64),
            ValorSql::Decimal(n) => SqlValue::Real(*n),
            ValorSql::Texto(s) => SqlValue::Text(s.clone()),
            ValorSql::Lista(items) => {
                SqlValue::Text(serde_json::to_string(items).unwrap_or_else(|_| "[]".into()))
            }
        }
    }
}

// 3. Habilita pasar `&val` directo en `params![&val]` o `params_from_iter`
impl ToSql for ValorSql {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        match self {
            ValorSql::Null => Ok(ToSqlOutput::Borrowed(ValueRef::Null)),
            ValorSql::Texto(s) => Ok(ToSqlOutput::Borrowed(ValueRef::Text(s.as_bytes()))),
            otro => Ok(ToSqlOutput::Owned(SqlValue::from(otro))),
        }
    }
}
