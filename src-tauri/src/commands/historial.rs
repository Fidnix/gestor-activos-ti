use crate::error::{AppError, CmdResult};
use crate::models::historial::{
    ExportarCorteInventarioInput, FiltrarHistorialInput, HistorialPaginadoOutput,
    HistorialRelacionItem,
};
use crate::state::AppState;
use rusqlite::{
    Row,
    types::{ToSql, Value as SqlValue},
};
use tauri::State;

// ==========================================
// HELPERS INTERNOS
// ==========================================

fn mapear_historial_item(row: &Row) -> rusqlite::Result<HistorialRelacionItem> {
    Ok(HistorialRelacionItem {
        id: row.get(0)?,
        tipo_relacion_id: row.get(1)?,
        origen_id: row.get(2)?,
        destino_id: row.get(3)?,
        fecha_hora_inicio: row.get(4)?,
        fecha_hora_fin: row.get(5)?,
    })
}

// ==========================================
// COMANDOS TAURI
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn obtener_historial_relaciones(
    state: State<AppState>,
    input: FiltrarHistorialInput,
) -> CmdResult<HistorialPaginadoOutput> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    // Evita límites inválidos o consultas excesivas
    let limit = input.limit.clamp(1, 200);
    let fetch_limit = limit + 1;

    let mut sql = String::from(
        "SELECT id, tipo_relacion_id, origen_id, destino_id, fecha_hora_inicio, fecha_hora_fin
         FROM Historial_Relaciones
         WHERE 1 = 1",
    );

    let mut bind_values: Vec<SqlValue> = Vec::new();
    let mut param_idx = 1;

    if let Some(reg_id) = input.registro_id {
        sql.push_str(&format!(
            " AND (origen_id = ?{p} OR destino_id = ?{p})",
            p = param_idx
        ));
        bind_values.push(SqlValue::Integer(reg_id as i64));
        param_idx += 1;
    }

    if let Some(tipo_id) = input.tipo_relacion_id {
        sql.push_str(&format!(" AND tipo_relacion_id = ?{}", param_idx));
        bind_values.push(SqlValue::Integer(tipo_id as i64));
        param_idx += 1;
    }

    // Some(true) -> solo relaciones activas | Some(false) -> solo finalizadas | None -> todas
    match input.solo_activas {
        Some(true) => sql.push_str(" AND fecha_hora_fin IS NULL"),
        Some(false) => sql.push_str(" AND fecha_hora_fin IS NOT NULL"),
        None => {}
    }

    if let Some(desde) = input.desde {
        let d = desde.trim();
        if !d.is_empty() {
            sql.push_str(&format!(" AND fecha_hora_inicio >= ?{}", param_idx));
            bind_values.push(SqlValue::Text(d.to_string()));
            param_idx += 1;
        }
    }

    if let Some(hasta) = input.hasta {
        let h = hasta.trim();
        if !h.is_empty() {
            sql.push_str(&format!(" AND fecha_hora_inicio <= ?{}", param_idx));
            bind_values.push(SqlValue::Text(h.to_string()));
            param_idx += 1;
        }
    }

    if let Some(cursor_id) = input.cursor_id {
        sql.push_str(&format!(" AND id < ?{}", param_idx));
        bind_values.push(SqlValue::Integer(cursor_id as i64));
        param_idx += 1;
    }

    sql.push_str(&format!(" ORDER BY id DESC LIMIT ?{}", param_idx));
    bind_values.push(SqlValue::Integer(fetch_limit as i64));

    let params_ref: Vec<&dyn ToSql> = bind_values.iter().map(|v| v as &dyn ToSql).collect();

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_ref.as_slice(), mapear_historial_item)?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }

    // Si vino 1 fila extra, confirmamos que hay más páginas y la descartamos
    let has_more = items.len() > limit as usize;
    if has_more {
        items.pop();
    }

    let next_cursor = if has_more {
        items.last().map(|item| item.id)
    } else {
        None
    };

    Ok(HistorialPaginadoOutput { items, next_cursor })
}

#[tauri::command]
#[specta::specta]
pub fn exportar_corte_inventario(
    _state: State<AppState>,
    _input: ExportarCorteInventarioInput,
) -> CmdResult<String> {
    // TODO: Implementar generación del corte de inventario a `input.fecha_corte`:
    // 1. Consultar `Historial_Relaciones` filtrando por intervalo activo en la fecha de corte:
    //    `WHERE fecha_hora_inicio <= ?fecha AND (fecha_hora_fin IS NULL OR fecha_hora_fin > ?fecha)`
    //    (opcionalmente filtrando por `input.categoria_id` vía JOIN con `Registros`).
    // 2. Resolver los datos (`json_values`) de origen/destino y el nombre del `Tipos_Relacion`.
    // 3. Exportar el resultado en `input.ruta_destino` según `input.formato` ("xlsx" | "pdf")
    //    y devolver la ruta final generada.
    Err(AppError::Validation(
        "La exportación de corte histórico aún no está implementada.".into(),
    ))
}
