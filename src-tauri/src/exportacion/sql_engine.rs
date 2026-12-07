use std::collections::HashMap;

use crate::models::formato_exportacion::InspeccionSqlOutput;
use rusqlite::{
    Connection, OpenFlags, ToSql,
    types::{Value as SqlValue, ValueRef},
};
use std::collections::HashSet;
use tauri::State;

use crate::{
    error::{AppError, CmdResult},
    models::{formato_exportacion::ResultadoSqlReadonlyOutput, valor_sql::ValorSql},
    state::AppState,
};

/// Obtiene la ruta exacta del archivo SQLite desde la conexión activa y abre
/// una sesión nueva estrictamente en modo SOLO LECTURA.
pub fn abrir_conexion_readonly(state: &State<AppState>) -> CmdResult<Connection> {
    let db_path: String = {
        let conn = state
            .db
            .lock()
            .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

        let mut stmt = conn.prepare("PRAGMA database_list")?;
        let mut rows = stmt.query([])?;
        let mut ruta = String::new();

        while let Some(row) = rows.next()? {
            let nombre: String = row.get(1)?;
            if nombre == "main" {
                ruta = row.get(2)?;
                break;
            }
        }
        ruta
    };

    if db_path.trim().is_empty() {
        return Err(AppError::Database(
            "No se pudo determinar la ruta física de la base de datos.".into(),
        ));
    }

    let conn = Connection::open_with_flags(
        &db_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| AppError::Database(format!("No se pudo abrir conexión de solo lectura: {}", e)))?;

    // Doble seguro a nivel de sesión SQLite
    conn.execute_batch("PRAGMA query_only = ON;")
        .map_err(|e| AppError::Database(format!("Error al activar PRAGMA query_only: {}", e)))?;

    Ok(conn)
}

pub fn ejecutar_sql_interno(
    state: &State<AppState>,
    consulta_sql: &str,
    parametros: &HashMap<String, ValorSql>,
) -> CmdResult<ResultadoSqlReadonlyOutput> {
    if consulta_sql.trim().is_empty() {
        return Err(AppError::SqlSyntax("La consulta SQL está vacía.".into()));
    }

    let conn = abrir_conexion_readonly(state)?;
    let mut stmt = conn
        .prepare(consulta_sql)
        .map_err(|e| AppError::SqlSyntax(e.to_string()))?;

    if !stmt.readonly() {
        return Err(AppError::SqlSyntax(
            "Solo se permiten consultas de lectura (SELECT).".into(),
        ));
    }

    // Vincula los parámetros nombrados presentes en la consulta ($id, :fecha, etc.)
    let mut valores_sql: Vec<(String, SqlValue)> = Vec::new();
    for (k, v) in parametros {
        if stmt.parameter_index(k).ok().flatten().is_some() {
            valores_sql.push((k.clone(), SqlValue::from(v)));
        } else if !k.starts_with('$') && !k.starts_with(':') {
            let con_prefijo = format!("${}", k);
            if stmt.parameter_index(&con_prefijo).ok().flatten().is_some() {
                valores_sql.push((con_prefijo, SqlValue::from(v)));
            }
        }
    }

    let params_ref: Vec<(&str, &dyn ToSql)> = valores_sql
        .iter()
        .map(|(k, v)| (k.as_str(), v as &dyn ToSql))
        .collect();

    let columnas: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();

    let mut rows = stmt
        .query(params_ref.as_slice())
        .map_err(|e| AppError::SqlSyntax(format!("Error al ejecutar la consulta: {}", e)))?;

    let mut filas = Vec::new();

    while let Some(row) = rows.next()? {
        let mut fila = HashMap::new();

        for (i, col_name) in columnas.iter().enumerate() {
            let val = match row.get_ref(i)? {
                ValueRef::Null => ValorSql::Null,
                ValueRef::Integer(num) => match i32::try_from(num) {
                    Ok(n) => ValorSql::Entero(n),
                    Err(_) => ValorSql::Decimal(num as f64),
                },
                ValueRef::Real(num) => ValorSql::Decimal(num),
                ValueRef::Text(bytes) => {
                    ValorSql::Texto(String::from_utf8_lossy(bytes).to_string())
                }
                ValueRef::Blob(bytes) => ValorSql::Texto(format!("<BLOB {} bytes>", bytes.len())),
            };
            fila.insert(col_name.clone(), val);
        }

        filas.push(fila);
    }

    Ok(ResultadoSqlReadonlyOutput { columnas, filas })
}

pub fn inspeccionar_sql_interno(
    state: &State<AppState>,
    consulta_sql: &str,
) -> CmdResult<InspeccionSqlOutput> {
    if consulta_sql.trim().is_empty() {
        return Err(AppError::SqlSyntax("La consulta SQL está vacía.".into()));
    }

    let conn = abrir_conexion_readonly(state)?;
    let stmt = conn
        .prepare(consulta_sql)
        .map_err(|e| AppError::SqlSyntax(e.to_string()))?;

    if !stmt.readonly() {
        return Err(AppError::SqlSyntax(
            "Solo se permiten consultas de lectura (SELECT).".into(),
        ));
    }

    let columnas: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();

    let mut vistos = HashSet::new();
    let mut parametros_detectados = Vec::new();

    for i in 1..=stmt.parameter_count() {
        if let Some(nombre) = stmt.parameter_name(i)
            && vistos.insert(nombre.to_string())
        {
            parametros_detectados.push(nombre.to_string());
        }
    }

    Ok(InspeccionSqlOutput {
        columnas,
        parametros_detectados,
    })
}
