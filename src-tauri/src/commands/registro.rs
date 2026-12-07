use crate::domain::categoria::CampoValidado;
use crate::domain::registro::{
    ContextoTiempo, ModoRegistro, NuevasOpcionesCampo, anexar_nuevas_opciones, validar_registro,
};
use crate::error::{AppError, CmdResult};
use crate::models::categoria::{CampoFormulario, Opciones};
use crate::models::registro::{
    ActualizarRegistroInput, CrearRegistroInput, EliminarRegistrosLoteInput,
    ExportarRegistrosCsvInput, FiltrarRegistrosInput, ImportarRegistrosInput,
    ImportarRegistrosOutput, Registro,
};
use crate::models::valor_sql::ValorSql;
use crate::state::AppState;
use chrono::{DateTime, Local};
use rusqlite::{
    ErrorCode, OptionalExtension, Row, Transaction, params,
    types::{ToSql, Type as SqlType, Value as SqlValue},
};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use tauri::State;

// ==========================================
// HELPERS INTERNOS
// ==========================================

fn formatear_timestamp(ahora: DateTime<Local>) -> String {
    ahora.format("%Y-%m-%dT%H:%M").to_string()
}

fn construir_contexto_tiempo(ahora: DateTime<Local>) -> ContextoTiempo {
    ContextoTiempo {
        fecha: ahora.format("%Y-%m-%d").to_string(),
        hora: ahora.format("%H:%M").to_string(),
    }
}

fn es_violacion_fk(err: &rusqlite::Error) -> bool {
    matches!(
        err,
        rusqlite::Error::SqliteFailure(ffi_err, _)
            if ffi_err.code == ErrorCode::ConstraintViolation
    )
}

fn json_path_param(campo: &str) -> String {
    let escaped = campo.replace('\\', "\\\\").replace('"', "\\\"");
    format!("$.\"{}\"", escaped)
}

fn parse_json_opt<T: DeserializeOwned>(
    raw: Option<String>,
    col_idx: usize,
) -> rusqlite::Result<Option<T>> {
    match raw {
        Some(s) => serde_json::from_str(&s).map(Some).map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(col_idx, SqlType::Text, Box::new(e))
        }),
        None => Ok(None),
    }
}

fn mapear_campo(row: &Row) -> rusqlite::Result<CampoFormulario> {
    Ok(CampoFormulario {
        id: row.get(0)?,
        orden_tabla: row.get(1)?,
        entidad_id: row.get(2)?,
        nombre_campo: row.get(3)?,
        tipo_input: row.get(4)?,
        es_obligatorio: row.get::<_, i32>(5)? != 0,
        valor_defecto: row.get(6)?,
        help_tool: row.get(7)?,
        descripcion: row.get(8)?,
        regexp_formato: row.get(9)?,
        opciones: parse_json_opt(row.get(10)?, 10)?,
        auto_opciones: row.get::<_, i32>(11)? != 0,
        unidades: row.get(12)?,
        currency: row.get(13)?,
        auto_date: row.get::<_, i32>(14)? != 0,
        auto_time: row.get::<_, i32>(15)? != 0,
    })
}

fn obtener_campos_validados_tx(
    tx: &Transaction<'_>,
    categoria_id: i32,
) -> CmdResult<Vec<CampoValidado>> {
    let mut stmt = tx.prepare(
        "SELECT id, orden_tabla, entidad_id, nombre_campo, tipo_input, es_obligatorio,
                valor_defecto, help_tool, descripcion,
                regexp_formato, opciones, auto_opciones, unidades, currency, auto_date, auto_time
         FROM Formularios_Campos
         WHERE entidad_id = ?1
         ORDER BY orden_tabla ASC",
    )?;

    let raw_campos = stmt
        .query_map(params![categoria_id], mapear_campo)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    raw_campos
        .into_iter()
        .map(CampoValidado::try_from)
        .collect()
}

fn mapear_registro(row: &Row) -> rusqlite::Result<Registro> {
    let raw_json: String = row.get(2)?;
    let json_values: HashMap<String, ValorSql> = serde_json::from_str(&raw_json)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(2, SqlType::Text, Box::new(e)))?;

    Ok(Registro {
        id: row.get(0)?,
        categoria_id: row.get(1)?,
        json_values,
        fecha_hora_creacion: row.get(3)?,
        fecha_hora_actualizacion: row.get(4)?,
    })
}

fn obtener_registro_interno(tx: &Transaction<'_>, id: i32) -> CmdResult<Registro> {
    tx.query_row(
        "SELECT id, categoria_id, json_values, fecha_hora_creacion, fecha_hora_actualizacion
         FROM Registros
         WHERE id = ?1",
        params![id],
        mapear_registro,
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound(format!("Registro con ID {} no encontrado.", id)))
}

/// Persiste las opciones nuevas detectadas por `validar_registro` en campos con `auto_opciones = 1`.
fn aplicar_nuevas_opciones_tx(
    tx: &Transaction<'_>,
    nuevas: &[NuevasOpcionesCampo],
) -> CmdResult<()> {
    for item in nuevas {
        if item.labels.is_empty() {
            continue;
        }

        let raw_opciones: Option<String> = tx
            .query_row(
                "SELECT opciones FROM Formularios_Campos WHERE id = ?1",
                params![item.campo_id],
                |r| r.get(0),
            )
            .optional()?
            .flatten();

        let existentes: Vec<Opciones> = match raw_opciones {
            Some(ref s) if !s.trim().is_empty() => serde_json::from_str(s)?,
            _ => Vec::new(),
        };

        if let Some(actualizadas) = anexar_nuevas_opciones(&existentes, &item.labels) {
            let nuevo_json = serde_json::to_string(&actualizadas)?;
            tx.execute(
                "UPDATE Formularios_Campos SET opciones = ?1 WHERE id = ?2",
                params![nuevo_json, item.campo_id],
            )?;
        }
    }

    Ok(())
}

// ==========================================
// COMANDOS TAURI
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn obtener_registros(
    state: State<AppState>,
    input: FiltrarRegistrosInput,
) -> CmdResult<Vec<Registro>> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let mut sql = String::from(
        "SELECT id, categoria_id, json_values, fecha_hora_creacion, fecha_hora_actualizacion
         FROM Registros
         WHERE categoria_id = ?1",
    );

    let mut bind_values: Vec<SqlValue> = vec![SqlValue::Integer(input.categoria_id as i64)];
    let mut param_idx = 2;

    if let Some(rel_id) = input.relacionado_con_id {
        sql.push_str(&format!(
            " AND EXISTS (
                SELECT 1 FROM Relaciones rel
                WHERE (rel.origen_id = Registros.id AND rel.destino_id = ?{p})
                   OR (rel.destino_id = Registros.id AND rel.origen_id = ?{p})
            )",
            p = param_idx
        ));
        bind_values.push(SqlValue::Integer(rel_id as i64));
        param_idx += 1;
    }

    if let Some(busqueda) = input.busqueda_global {
        let q = busqueda.trim();
        if !q.is_empty() {
            sql.push_str(&format!(
                " AND LOWER(json_values) LIKE '%' || LOWER(?{}) || '%'",
                param_idx
            ));
            bind_values.push(SqlValue::Text(q.to_string()));
            param_idx += 1;
        }
    }

    for (campo, valor) in input.filtros_campo {
        let v = valor.trim();
        if v.is_empty() {
            continue;
        }
        let json_path = json_path_param(&campo);
        sql.push_str(&format!(
            " AND LOWER(COALESCE(CAST(json_extract(json_values, ?{}) AS TEXT), '')) LIKE '%' || LOWER(?{}) || '%'",
            param_idx,
            param_idx + 1
        ));
        bind_values.push(SqlValue::Text(json_path));
        bind_values.push(SqlValue::Text(v.to_string()));
        param_idx += 2;
    }

    sql.push_str(" ORDER BY id DESC");

    let params_ref: Vec<&dyn ToSql> = bind_values.iter().map(|v| v as &dyn ToSql).collect();

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_ref.as_slice(), mapear_registro)?;

    let mut registros = Vec::new();
    for row in rows {
        registros.push(row?);
    }

    Ok(registros)
}

#[tauri::command]
#[specta::specta]
pub fn crear_registro(state: State<AppState>, input: CrearRegistroInput) -> CmdResult<Registro> {
    let mut conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let tx = conn.transaction()?;

    let registrar_fechas: bool = tx
        .query_row(
            "SELECT registrar_fechas FROM Categorias WHERE id = ?1",
            params![input.categoria_id],
            |row| Ok(row.get::<_, i32>(0)? != 0),
        )
        .optional()?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "La categoría con ID {} no existe.",
                input.categoria_id
            ))
        })?;

    // 1. Leer esquema y validar/normalizar en el dominio puro
    let campos = obtener_campos_validados_tx(&tx, input.categoria_id)?;
    let ahora = Local::now();
    let tiempo = construir_contexto_tiempo(ahora);
    let validado = validar_registro(&campos, input.json_values, ModoRegistro::Crear, &tiempo)?;

    // 2. Persistir registro normalizado
    let json_str = serde_json::to_string(&validado.json_values)?;
    let timestamp = registrar_fechas.then(|| formatear_timestamp(ahora));

    tx.execute(
        "INSERT INTO Registros (categoria_id, json_values, fecha_hora_creacion, fecha_hora_actualizacion)
         VALUES (?1, ?2, ?3, ?4)",
        params![input.categoria_id, json_str, &timestamp, &timestamp],
    )?;

    let nuevo_id = tx.last_insert_rowid() as i32;

    // 3. Persistir opciones nuevas si hubo `auto_opciones`
    aplicar_nuevas_opciones_tx(&tx, &validado.nuevas_opciones)?;

    let registro = obtener_registro_interno(&tx, nuevo_id)?;
    tx.commit()?;
    Ok(registro)
}

#[tauri::command]
#[specta::specta]
pub fn actualizar_registro(
    state: State<AppState>,
    input: ActualizarRegistroInput,
) -> CmdResult<Registro> {
    let mut conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let tx = conn.transaction()?;

    let (categoria_id, registrar_fechas): (i32, bool) = tx
        .query_row(
            "SELECT r.categoria_id, c.registrar_fechas
             FROM Registros r
             JOIN Categorias c ON c.id = r.categoria_id
             WHERE r.id = ?1",
            params![input.id],
            |row| Ok((row.get(0)?, row.get::<_, i32>(1)? != 0)),
        )
        .optional()?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "No se pudo actualizar: el registro {} no existe.",
                input.id
            ))
        })?;

    // 1. Leer esquema y validar/normalizar en el dominio puro
    let campos = obtener_campos_validados_tx(&tx, categoria_id)?;
    let ahora = Local::now();
    let tiempo = construir_contexto_tiempo(ahora);
    let validado = validar_registro(
        &campos,
        input.json_values,
        ModoRegistro::Actualizar,
        &tiempo,
    )?;

    // 2. Persistir registro actualizado
    let json_str = serde_json::to_string(&validado.json_values)?;

    if registrar_fechas {
        let timestamp = formatear_timestamp(ahora);
        tx.execute(
            "UPDATE Registros
             SET json_values = ?1, fecha_hora_actualizacion = ?2
             WHERE id = ?3",
            params![json_str, timestamp, input.id],
        )?;
    } else {
        tx.execute(
            "UPDATE Registros
             SET json_values = ?1
             WHERE id = ?2",
            params![json_str, input.id],
        )?;
    }

    // 3. Persistir opciones nuevas si hubo `auto_opciones`
    aplicar_nuevas_opciones_tx(&tx, &validado.nuevas_opciones)?;

    let registro = obtener_registro_interno(&tx, input.id)?;
    tx.commit()?;
    Ok(registro)
}

#[tauri::command]
#[specta::specta]
pub fn eliminar_registro(state: State<AppState>, id: i32) -> CmdResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let afectadas = conn
        .execute("DELETE FROM Registros WHERE id = ?1", params![id])
        .map_err(|e| {
            if es_violacion_fk(&e) {
                AppError::Validation(
                    "No se puede eliminar el registro porque tiene relaciones activas o historial asociado."
                        .into(),
                )
            } else {
                AppError::Database(e.to_string())
            }
        })?;
    if afectadas == 0 {
        return Err(AppError::NotFound(format!("El registro {} no existe.", id)));
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn eliminar_registros_lote(
    state: State<AppState>,
    input: EliminarRegistrosLoteInput,
) -> CmdResult<i32> {
    if input.ids.is_empty() {
        return Ok(0);
    }

    let mut conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let tx = conn.transaction()?;
    let mut eliminados = 0;

    for id in input.ids {
        let afectadas = tx
            .execute("DELETE FROM Registros WHERE id = ?1", params![id])
            .map_err(|e| {
                if es_violacion_fk(&e) {
                    AppError::Validation(format!(
                        "No se puede eliminar el registro #{} porque tiene relaciones activas o historial asociado.",
                        id
                    ))
                } else {
                    AppError::Database(e.to_string())
                }
            })?;

        eliminados += afectadas as i32;
    }

    tx.commit()?;
    Ok(eliminados)
}

#[tauri::command]
#[specta::specta]
pub fn importar_registros_lote(
    _state: State<AppState>,
    _input: ImportarRegistrosInput,
) -> CmdResult<ImportarRegistrosOutput> {
    Err(AppError::Validation(
        "La importación por lotes aún no está implementada.".into(),
    ))
}

#[tauri::command]
#[specta::specta]
pub fn exportar_registros_csv(
    _state: State<AppState>,
    _input: ExportarRegistrosCsvInput,
) -> CmdResult<String> {
    Err(AppError::Validation(
        "La exportación rápida a CSV aún no está implementada.".into(),
    ))
}
