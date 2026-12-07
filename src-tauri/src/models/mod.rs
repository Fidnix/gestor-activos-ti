#[macro_export]
macro_rules! impl_sql_enum {
    ($enum_name:ident { $($variant:ident => $str_val:literal),+ $(,)? }) => {
        impl rusqlite::types::ToSql for $enum_name {
            fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
                let s = match self {
                    $(Self::$variant => $str_val),+
                };
                Ok(rusqlite::types::ToSqlOutput::from(s))
            }
        }

        impl rusqlite::types::FromSql for $enum_name {
            fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
                match value.as_str()? {
                    $($str_val => Ok(Self::$variant)),+,
                    otro => Err(rusqlite::types::FromSqlError::Other(
                        format!("Valor inválido en BD para {}: '{}'", stringify!($enum_name), otro).into(),
                    )),
                }
            }
        }
    };
}

pub mod categoria;
pub mod formato_exportacion;
pub mod historial;
pub mod registro;
pub mod relacion;
pub mod valor_sql;
