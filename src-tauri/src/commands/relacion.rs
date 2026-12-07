use crate::error::{AppError, CmdResult};
use crate::models::relacion::{
    ActualizarTipoRelacionInput, Cardinalidad, CrearRelacionInput, CrearTipoRelacionInput,
    FiltrarRelacionesInput, Relacion, TipoRelacion,
};
use crate::state::AppState;
use chrono::Local;
use rusqlite::{
    OptionalExtension, Row, Transaction, params,
    types::{ToSql, Value as SqlValue},
};
use tauri::State;

// ==========================================
// HELPERS INTERNOS
// ==========================================

fn ahora_sin_segundos() -> String {
    Local::now().format("%Y-%m-%dT%H:%M").to_string()
}

fn mapear_tipo_relacion(row: &Row) -> rusqlite::Result<TipoRelacion> {
    Ok(TipoRelacion {
        id: row.get(0)?,
        nombre: row.get(1)?,
        categoria_origen_id: row.get(2)?,
        categoria_destino_id: row.get(3)?,
        cardinalidad: row.get(4)?,
        guardar_historial: row.get::<_, i32>(5)? != 0,
    })
}

fn mapear_relacion(row: &Row) -> rusqlite::Result<Relacion> {
    Ok(Relacion {
        id: row.get(0)?,
        tipo_relacion_id: row.get(1)?,
        origen_id: row.get(2)?,
        destino_id: row.get(3)?,
        fecha_hora_creacion: row.get(4)?,
    })
}

fn validar_cardinalidad(
    tx: &Transaction<'_>,
    tipo: &TipoRelacion,
    origen_id: i32,
    destino_id: i32,
) -> CmdResult<()> {
    match tipo.cardinalidad {
        // 1:1 -> Ni el origen ni el destino pueden tener otra relación de este tipo
        Cardinalidad::UnoAUno => {
            let origen_ocupado: i32 = tx.query_row(
                "SELECT COUNT(*) FROM Relaciones WHERE tipo_relacion_id = ?1 AND origen_id = ?2",
                params![tipo.id, origen_id],
                |r| r.get(0),
            )?;
            if origen_ocupado > 0 {
                return Err(AppError::CardinalityViolation(format!(
                    "Regla 1:1 ('{}'): el registro origen {} ya tiene un vínculo activo.",
                    tipo.nombre, origen_id
                )));
            }

            let destino_ocupado: i32 = tx.query_row(
                "SELECT COUNT(*) FROM Relaciones WHERE tipo_relacion_id = ?1 AND destino_id = ?2",
                params![tipo.id, destino_id],
                |r| r.get(0),
            )?;
            if destino_ocupado > 0 {
                return Err(AppError::CardinalityViolation(format!(
                    "Regla 1:1 ('{}'): el registro destino {} ya tiene un vínculo activo.",
                    tipo.nombre, destino_id
                )));
            }
        }

        // 1:N -> 1 origen tiene N destinos; cada destino solo puede pertenecer a 1 origen
        Cardinalidad::UnoAMuchos => {
            let destino_ocupado: i32 = tx.query_row(
                "SELECT COUNT(*) FROM Relaciones WHERE tipo_relacion_id = ?1 AND destino_id = ?2",
                params![tipo.id, destino_id],
                |r| r.get(0),
            )?;
            if destino_ocupado > 0 {
                return Err(AppError::CardinalityViolation(format!(
                    "Regla 1:N ('{}'): el registro destino {} ya está asignado a otro origen.",
                    tipo.nombre, destino_id
                )));
            }
        }

        // N:1 -> N orígenes apuntan a 1 destino; cada origen solo puede apuntar a 1 destino
        Cardinalidad::MuchosAUno => {
            let origen_ocupado: i32 = tx.query_row(
                "SELECT COUNT(*) FROM Relaciones WHERE tipo_relacion_id = ?1 AND origen_id = ?2",
                params![tipo.id, origen_id],
                |r| r.get(0),
            )?;
            if origen_ocupado > 0 {
                return Err(AppError::CardinalityViolation(format!(
                    "Regla N:1 ('{}'): el registro origen {} ya pertenece a otro destino.",
                    tipo.nombre, origen_id
                )));
            }
        }

        // N:M -> Solo evita duplicados exactos (la restricción UNIQUE de SQLite ya lo cubre)
        Cardinalidad::MuchosAMuchos => {}
    }

    Ok(())
}

// ==========================================
// COMANDOS: TIPOS DE RELACIÓN
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn obtener_tipos_relacion(
    state: State<AppState>,
    categoria_id: Option<i32>,
) -> CmdResult<Vec<TipoRelacion>> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let mut lista = Vec::new();

    match categoria_id {
        Some(cat_id) => {
            let mut stmt = conn.prepare(
                "SELECT id, nombre, categoria_origen_id, categoria_destino_id, cardinalidad, guardar_historial
                 FROM Tipos_Relacion
                 WHERE categoria_origen_id = ?1 OR categoria_destino_id = ?1
                 ORDER BY id ASC",
            )?;
            let rows = stmt.query_map(params![cat_id], mapear_tipo_relacion)?;
            for row in rows {
                lista.push(row?);
            }
        }
        None => {
            let mut stmt = conn.prepare(
                "SELECT id, nombre, categoria_origen_id, categoria_destino_id, cardinalidad, guardar_historial
                 FROM Tipos_Relacion
                 ORDER BY id ASC",
            )?;
            let rows = stmt.query_map([], mapear_tipo_relacion)?;
            for row in rows {
                lista.push(row?);
            }
        }
    }

    Ok(lista)
}

#[tauri::command]
#[specta::specta]
pub fn crear_tipo_relacion(
    state: State<AppState>,
    input: CrearTipoRelacionInput,
) -> CmdResult<i32> {
    if input.nombre.trim().is_empty() {
        return Err(AppError::Validation(
            "El nombre del tipo de relación es obligatorio.".into(),
        ));
    }

    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    // Verificar que ambas categorías existan y estén activas
    let origen_existe: bool = conn.query_row(
        "SELECT COUNT(*) FROM Categorias WHERE id = ?1",
        params![input.categoria_origen_id],
        |r| Ok(r.get::<_, i32>(0)? > 0),
    )?;
    if !origen_existe {
        return Err(AppError::NotFound(format!(
            "La categoría origen {} no existe o fue eliminada.",
            input.categoria_origen_id
        )));
    }

    let destino_existe: bool = conn.query_row(
        "SELECT COUNT(*) FROM Categorias WHERE id = ?1",
        params![input.categoria_destino_id],
        |r| Ok(r.get::<_, i32>(0)? > 0),
    )?;
    if !destino_existe {
        return Err(AppError::NotFound(format!(
            "La categoría destino {} no existe o fue eliminada.",
            input.categoria_destino_id
        )));
    }

    conn.execute(
        "INSERT INTO Tipos_Relacion (nombre, categoria_origen_id, categoria_destino_id, cardinalidad, guardar_historial)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.nombre,
            input.categoria_origen_id,
            input.categoria_destino_id,
            input.cardinalidad,
            input.guardar_historial,
        ],
    )?;

    Ok(conn.last_insert_rowid() as i32)
}

#[tauri::command]
#[specta::specta]
pub fn actualizar_tipo_relacion(
    state: State<AppState>,
    input: ActualizarTipoRelacionInput,
) -> CmdResult<()> {
    if input.nombre.trim().is_empty() {
        return Err(AppError::Validation(
            "El nombre del tipo de relación es obligatorio.".into(),
        ));
    }

    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let afectadas = conn.execute(
        "UPDATE Tipos_Relacion
         SET nombre = ?1, cardinalidad = ?2, guardar_historial = ?3
         WHERE id = ?4",
        params![
            input.nombre,
            input.cardinalidad,
            input.guardar_historial,
            input.id
        ],
    )?;

    if afectadas == 0 {
        return Err(AppError::NotFound(format!(
            "Tipo de relación con ID {} no encontrado.",
            input.id
        )));
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn eliminar_tipo_relacion(state: State<AppState>, id: i32) -> CmdResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let en_uso: i32 = conn.query_row(
        "SELECT COUNT(*) FROM Relaciones WHERE tipo_relacion_id = ?1",
        params![id],
        |r| r.get(0),
    )?;

    if en_uso > 0 {
        return Err(AppError::Validation(format!(
            "No se puede eliminar: hay {} relaciones activas usando esta regla.",
            en_uso
        )));
    }

    let afectadas = conn.execute("DELETE FROM Tipos_Relacion WHERE id = ?1", params![id])?;

    if afectadas == 0 {
        return Err(AppError::NotFound(format!(
            "Tipo de relación con ID {} no encontrado.",
            id
        )));
    }

    Ok(())
}

// ==========================================
// COMANDOS: RELACIONES (ARISTAS DEL GRAFO)
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn obtener_relaciones(
    state: State<AppState>,
    input: FiltrarRelacionesInput,
) -> CmdResult<Vec<Relacion>> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let mut sql = String::from(
        "SELECT id, tipo_relacion_id, origen_id, destino_id, fecha_hora_creacion
         FROM Relaciones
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
    }

    sql.push_str(" ORDER BY id DESC");

    let params_ref: Vec<&dyn ToSql> = bind_values.iter().map(|v| v as &dyn ToSql).collect();
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_ref.as_slice(), mapear_relacion)?;

    let mut relaciones = Vec::new();
    for row in rows {
        relaciones.push(row?);
    }

    Ok(relaciones)
}

#[tauri::command]
#[specta::specta]
pub fn crear_relacion(state: State<AppState>, input: CrearRelacionInput) -> CmdResult<Relacion> {
    if input.origen_id == input.destino_id {
        return Err(AppError::Validation(
            "Un registro no puede relacionarse consigo mismo.".into(),
        ));
    }

    let mut conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let tx = conn.transaction()?;

    // 1. Obtener regla de relación
    let tipo: TipoRelacion = tx
        .query_row(
            "SELECT id, nombre, categoria_origen_id, categoria_destino_id, cardinalidad, guardar_historial
             FROM Tipos_Relacion
             WHERE id = ?1",
            params![input.tipo_relacion_id],
            mapear_tipo_relacion,
        )
        .optional()?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "El tipo de relación {} no existe.",
                input.tipo_relacion_id
            ))
        })?;

    // 2. Validar que ambos registros existan, estén activos y coincidan con las categorías de la regla
    let cat_origen: i32 = tx
        .query_row(
            "SELECT categoria_id FROM Registros WHERE id = ?1",
            params![input.origen_id],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "El registro origen {} no existe o fue eliminado.",
                input.origen_id
            ))
        })?;

    if cat_origen != tipo.categoria_origen_id {
        return Err(AppError::CategoryMismatch(format!(
            "El registro origen {} no pertenece a la categoría requerida por '{}'.",
            input.origen_id, tipo.nombre
        )));
    }

    let cat_destino: i32 = tx
        .query_row(
            "SELECT categoria_id FROM Registros WHERE id = ?1",
            params![input.destino_id],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "El registro destino {} no existe o fue eliminado.",
                input.destino_id
            ))
        })?;

    if cat_destino != tipo.categoria_destino_id {
        return Err(AppError::CategoryMismatch(format!(
            "El registro destino {} no pertenece a la categoría requerida por '{}'.",
            input.destino_id, tipo.nombre
        )));
    }

    // 3. Validar duplicado exacto y cardinalidad (1:1, 1:N, N:1, N:M)
    let ya_existe: i32 = tx.query_row(
        "SELECT COUNT(*) FROM Relaciones WHERE tipo_relacion_id = ?1 AND origen_id = ?2 AND destino_id = ?3",
        params![input.tipo_relacion_id, input.origen_id, input.destino_id],
        |r| r.get(0),
    )?;
    if ya_existe > 0 {
        return Err(AppError::CardinalityViolation(
            "Esta relación exacta ya se encuentra activa.".into(),
        ));
    }

    validar_cardinalidad(&tx, &tipo, input.origen_id, input.destino_id)?;

    // 4. Insertar arista activa
    let ahora = ahora_sin_segundos();
    tx.execute(
        "INSERT INTO Relaciones (tipo_relacion_id, origen_id, destino_id, fecha_hora_creacion)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            input.tipo_relacion_id,
            input.origen_id,
            input.destino_id,
            &ahora
        ],
    )?;

    let nueva_relacion_id = tx.last_insert_rowid() as i32;

    // 5. Abrir intervalo en Historial_Relaciones si el tipo lo exige
    if tipo.guardar_historial {
        tx.execute(
            "INSERT INTO Historial_Relaciones (origen_id, destino_id, tipo_relacion_id, fecha_hora_inicio, fecha_hora_fin)
             VALUES (?1, ?2, ?3, ?4, NULL)",
            params![
                input.origen_id,
                input.destino_id,
                input.tipo_relacion_id,
                &ahora
            ],
        )?;
    }

    tx.commit()?;

    Ok(Relacion {
        id: nueva_relacion_id,
        tipo_relacion_id: input.tipo_relacion_id,
        origen_id: input.origen_id,
        destino_id: input.destino_id,
        fecha_hora_creacion: ahora,
    })
}

#[tauri::command]
#[specta::specta]
pub fn eliminar_relacion(state: State<AppState>, id: i32) -> CmdResult<()> {
    let mut conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let tx = conn.transaction()?;

    // 1. Obtener datos de la relación antes de borrarla para poder cerrar su historial
    let relacion: Relacion = tx
        .query_row(
            "SELECT id, tipo_relacion_id, origen_id, destino_id, fecha_hora_creacion
             FROM Relaciones
             WHERE id = ?1",
            params![id],
            mapear_relacion,
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("Relación con ID {} no encontrada.", id)))?;

    // 2. Eliminar arista activa
    tx.execute("DELETE FROM Relaciones WHERE id = ?1", params![id])?;

    // 3. Cerrar el intervalo abierto en Historial_Relaciones (si existiera)
    let ahora = ahora_sin_segundos();
    tx.execute(
        "UPDATE Historial_Relaciones
         SET fecha_hora_fin = ?1
         WHERE tipo_relacion_id = ?2
           AND origen_id = ?3
           AND destino_id = ?4
           AND fecha_hora_fin IS NULL",
        params![
            ahora,
            relacion.tipo_relacion_id,
            relacion.origen_id,
            relacion.destino_id
        ],
    )?;

    tx.commit()?;
    Ok(())
}
