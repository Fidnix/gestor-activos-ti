use crate::domain::categoria::{
    CampoEliminado, CampoValidado, CategoriaValidada, ConfigCampo, EliminacionOpcion,
    RenombreCampo, RenombreOpcion, planificar_actualizacion,
};
use crate::error::{AppError, CmdResult};
use crate::models::categoria::{
    ActualizarCategoriaInput, CampoFormulario, Categoria, CrearCategoriaInput, TipoCategoria,
    TipoInput,
};
use crate::state::AppState;
use crate::utils::sql::{es_violacion_fk, parse_json_opt};
use crate::utils::texto;
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use std::collections::HashSet;
use tauri::State;

// ==========================================
// HELPERS DE MAPEO Y CONVERSIÓN A SQL
// ==========================================

fn mapear_categoria(row: &Row) -> rusqlite::Result<Categoria> {
    Ok(Categoria {
        id: row.get(0)?,
        icono: row.get(1)?,
        nombre: row.get(2)?,
        tipo: row.get(3)?,
        registrar_fechas: row.get::<_, i32>(4)? != 0,
    })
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

fn obtener_campos_tx(conn: &Connection, categoria_id: i32) -> CmdResult<Vec<CampoFormulario>> {
    let mut stmt = conn.prepare(
        "SELECT id, orden_tabla, entidad_id, nombre_campo, tipo_input, es_obligatorio,
                valor_defecto, help_tool, descripcion,
                regexp_formato, opciones, auto_opciones, unidades, currency, auto_date, auto_time
         FROM Formularios_Campos
         WHERE entidad_id = ?1
         ORDER BY orden_tabla ASC",
    )?;

    let rows = stmt.query_map(params![categoria_id], mapear_campo)?;
    let mut campos = Vec::new();
    for row in rows {
        campos.push(row?);
    }
    Ok(campos)
}

/// Desempaqueta `ConfigCampo` en las columnas exactas de `Formularios_Campos`.
struct ColumnasConfig<'a> {
    tipo_input: TipoInput,
    regexp_formato: Option<&'a str>,
    opciones_json: Option<String>,
    auto_opciones: bool,
    unidades: Option<&'a str>,
    currency: Option<&'a str>,
    auto_date: bool,
    auto_time: bool,
}

fn extraer_columnas_config(config: &ConfigCampo) -> CmdResult<ColumnasConfig<'_>> {
    let mut cols = ColumnasConfig {
        tipo_input: config.tipo_input(),
        regexp_formato: None,
        opciones_json: None,
        auto_opciones: false,
        unidades: None,
        currency: None,
        auto_date: false,
        auto_time: false,
    };

    match config {
        ConfigCampo::Texto { regexp } => {
            cols.regexp_formato = regexp.as_deref();
        }
        ConfigCampo::Entero { unidades } | ConfigCampo::Decimal { unidades } => {
            cols.unidades = unidades.as_deref();
        }
        ConfigCampo::Moneda { currency } => {
            cols.currency = currency.as_deref();
        }
        ConfigCampo::Fecha { auto_date } => {
            cols.auto_date = *auto_date;
        }
        ConfigCampo::Hora { auto_time } => {
            cols.auto_time = *auto_time;
        }
        ConfigCampo::Select {
            opciones,
            auto_opciones,
        }
        | ConfigCampo::MultiSelect {
            opciones,
            auto_opciones,
        } => {
            cols.opciones_json = Some(serde_json::to_string(opciones)?);
            cols.auto_opciones = *auto_opciones;
        }
        ConfigCampo::AreaTexto | ConfigCampo::Booleano => {}
    }

    Ok(cols)
}

fn insertar_campo_tx(
    tx: &Transaction<'_>,
    categoria_id: i32,
    campo: &CampoValidado,
) -> CmdResult<()> {
    let cols = extraer_columnas_config(&campo.config)?;
    tx.execute(
        "INSERT INTO Formularios_Campos (
            orden_tabla, entidad_id, nombre_campo, tipo_input, es_obligatorio,
            valor_defecto, help_tool, descripcion,
            regexp_formato, opciones, auto_opciones, unidades, currency, auto_date, auto_time
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            campo.orden_tabla,
            categoria_id,
            campo.nombre_campo,
            cols.tipo_input,
            campo.es_obligatorio,
            campo.valor_defecto,
            campo.help_tool,
            campo.descripcion,
            cols.regexp_formato,
            cols.opciones_json,
            cols.auto_opciones,
            cols.unidades,
            cols.currency,
            cols.auto_date,
            cols.auto_time,
        ],
    )?;
    Ok(())
}

fn actualizar_campo_tx(tx: &Transaction<'_>, id: i32, campo: &CampoValidado) -> CmdResult<()> {
    let cols = extraer_columnas_config(&campo.config)?;
    tx.execute(
        "UPDATE Formularios_Campos
         SET orden_tabla = ?1, nombre_campo = ?2, tipo_input = ?3, es_obligatorio = ?4,
             valor_defecto = ?5, help_tool = ?6, descripcion = ?7,
             regexp_formato = ?8, opciones = ?9, auto_opciones = ?10,
             unidades = ?11, currency = ?12, auto_date = ?13, auto_time = ?14
         WHERE id = ?15",
        params![
            campo.orden_tabla,
            campo.nombre_campo,
            cols.tipo_input,
            campo.es_obligatorio,
            campo.valor_defecto,
            campo.help_tool,
            campo.descripcion,
            cols.regexp_formato,
            cols.opciones_json,
            cols.auto_opciones,
            cols.unidades,
            cols.currency,
            cols.auto_date,
            cols.auto_time,
            id,
        ],
    )?;
    Ok(())
}

fn sincronizar_campos_tx(
    tx: &Transaction<'_>,
    categoria_id: i32,
    campos: &[CampoValidado],
    eliminados: &[CampoEliminado],
) -> CmdResult<()> {
    for eliminado in eliminados {
        tx.execute(
            "DELETE FROM Formularios_Campos WHERE id = ?1 AND entidad_id = ?2",
            params![eliminado.id, categoria_id],
        )?;
    }

    for campo in campos {
        match campo.id {
            Some(id) => actualizar_campo_tx(tx, id, campo)?,
            None => insertar_campo_tx(tx, categoria_id, campo)?,
        }
    }
    Ok(())
}

// ==========================================
// HELPERS DE MIGRACIÓN SOBRE `Registros`
// ==========================================

/// Path JSON para usar en `params![path]`: $."Nombre Campo"
fn json_path_param(campo: &str) -> String {
    let escaped = campo.replace('\\', "\\\\").replace('"', "\\\"");
    format!("$.\"{}\"", escaped)
}

/// Bloquea eliminar una opción si algún registro todavía la usa.
fn verificar_opciones_no_en_uso(
    tx: &Transaction<'_>,
    categoria_id: i32,
    eliminaciones: &[EliminacionOpcion],
) -> CmdResult<()> {
    for elim in eliminaciones {
        let path = json_path_param(&elim.nombre_campo);

        let usos: i32 = if elim.es_multiselect {
            tx.query_row(
                "SELECT COUNT(*)
                 FROM Registros r
                 WHERE r.categoria_id = ?1
                   AND json_type(r.json_values, ?2) = 'array'
                   AND EXISTS (
                       SELECT 1 FROM json_each(r.json_values, ?2)
                       WHERE value = ?3
                   )",
                params![categoria_id, &path, &elim.valor],
                |r| r.get(0),
            )?
        } else {
            tx.query_row(
                "SELECT COUNT(*)
                 FROM Registros
                 WHERE categoria_id = ?1
                   AND json_extract(json_values, ?2) = ?3",
                params![categoria_id, &path, &elim.valor],
                |r| r.get(0),
            )?
        };

        if usos > 0 {
            return Err(AppError::Validation(format!(
                "No puedes eliminar la opción '{}' de '{}' porque {} registro(s) aún la usan.",
                elim.valor, elim.nombre_campo, usos
            )));
        }
    }
    Ok(())
}

/// Bloquea pasar un campo a obligatorio si hay registros existentes donde está vacío o NULL.
fn verificar_campos_no_nulos(
    tx: &Transaction<'_>,
    categoria_id: i32,
    campos: &[String],
) -> CmdResult<()> {
    for nombre in campos {
        let path = json_path_param(nombre);
        let vacios: i32 = tx.query_row(
            "SELECT COUNT(*)
             FROM Registros
             WHERE categoria_id = ?1
               AND (
                   json_type(json_values, ?2) IS NULL
                   OR json_type(json_values, ?2) = 'null'
                   OR (json_type(json_values, ?2) = 'text' AND trim(json_extract(json_values, ?2)) = '')
                   OR (json_type(json_values, ?2) = 'array' AND json_array_length(json_values, ?2) = 0)
               )",
            params![categoria_id, &path],
            |r| r.get(0),
        )?;

        if vacios > 0 {
            return Err(AppError::Validation(format!(
                "No puedes marcar '{}' como obligatorio porque {} registro(s) lo tienen vacío. Asigna un valor por defecto o completa los registros primero.",
                nombre, vacios
            )));
        }
    }
    Ok(())
}

/// Elimina llaves de campos borrados en `Registros.json_values`.
fn limpiar_campos_eliminados(
    tx: &Transaction<'_>,
    categoria_id: i32,
    eliminados: &[CampoEliminado],
) -> CmdResult<()> {
    for elim in eliminados {
        let path = json_path_param(&elim.nombre_campo);
        tx.execute(
            "UPDATE Registros
             SET json_values = json_remove(json_values, ?1)
             WHERE categoria_id = ?2
               AND json_type(json_values, ?1) IS NOT NULL",
            params![&path, categoria_id],
        )?;
    }
    Ok(())
}

/// Mueve llaves renombradas en `Registros.json_values`: {"Nro Serie": "X"} -> {"Serie": "X"}
fn aplicar_renombres_campos(
    tx: &Transaction<'_>,
    categoria_id: i32,
    renombres: &[RenombreCampo],
) -> CmdResult<()> {
    for r in renombres {
        let path_viejo = json_path_param(&r.de);
        let path_nuevo = json_path_param(&r.a);
        tx.execute(
            "UPDATE Registros
             SET json_values = json_remove(
                 json_set(json_values, ?1, json_extract(json_values, ?2)),
                 ?2
             )
             WHERE categoria_id = ?3
               AND json_type(json_values, ?2) IS NOT NULL",
            params![&path_nuevo, &path_viejo, categoria_id],
        )?;
    }
    Ok(())
}

/// Propaga renombres de opciones (`"Lenvo"` -> `"Lenovo"`) en Select y MultiSelect.
fn aplicar_renombres_opciones(
    tx: &Transaction<'_>,
    categoria_id: i32,
    renombres: &[RenombreOpcion],
) -> CmdResult<()> {
    for r in renombres {
        let path = json_path_param(&r.nombre_campo);

        if !r.es_multiselect {
            tx.execute(
                "UPDATE Registros
                 SET json_values = json_set(json_values, ?1, ?2)
                 WHERE categoria_id = ?3
                   AND json_extract(json_values, ?1) = ?4",
                params![&path, &r.a, categoria_id, &r.de],
            )?;
            continue;
        }

        // Para MultiSelect, actualizamos el arreglo JSON en los registros afectados
        let mut stmt = tx.prepare(
            "SELECT r.id, json_extract(r.json_values, ?1)
             FROM Registros r
             WHERE r.categoria_id = ?2
               AND json_type(r.json_values, ?1) = 'array'
               AND EXISTS (
                   SELECT 1 FROM json_each(r.json_values, ?1)
                   WHERE value = ?3
               )",
        )?;

        let filas: Vec<(i32, String)> = stmt
            .query_map(params![&path, categoria_id, &r.de], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);

        for (reg_id, raw_array) in filas {
            let mut items: Vec<String> = serde_json::from_str(&raw_array)?;
            for item in &mut items {
                if item == &r.de {
                    *item = r.a.clone();
                }
            }
            let nuevo_array = serde_json::to_string(&items)?;
            tx.execute(
                "UPDATE Registros
                 SET json_values = json_set(json_values, ?1, json(?2))
                 WHERE id = ?3",
                params![&path, &nuevo_array, reg_id],
            )?;
        }
    }
    Ok(())
}

// ==========================================
// HELPERS: VISTAS DINÁMICAS POR CATEGORÍA
// ==========================================

/// Construye el literal SQL seguro para json_extract dentro de CREATE VIEW: '$."Nombre Campo"'
fn escapar_json_path_sql(campo: &str) -> String {
    let json_escaped = campo.replace('\\', "\\\\").replace('"', "\\\"");
    let sql_escaped = json_escaped.replace('\'', "''");
    format!("'$.\"{}\"'", sql_escaped)
}

fn sincronizar_vista_categoria(
    conn: &Connection,
    categoria_id: i32,
    nombre_categoria: &str,
    registrar_fechas: bool,
    vista_anterior: Option<&str>,
) -> CmdResult<()> {
    if let Some(anterior) = vista_anterior {
        let anterior_con_id = format!("{}_{}", anterior, categoria_id);
        conn.execute_batch(&format!(
            "DROP VIEW IF EXISTS \"{}\";\nDROP VIEW IF EXISTS \"{}\";",
            anterior.replace('"', "\"\""),
            anterior_con_id.replace('"', "\"\"")
        ))?;
    }

    let vista_base = texto::slugify_identificador(nombre_categoria, "v_");

    if vista_anterior.is_none() || vista_anterior == Some(vista_base.as_str()) {
        conn.execute_batch(&format!(
            "DROP VIEW IF EXISTS \"{}\";",
            vista_base.replace('"', "\"\"")
        ))?;
    }

    let colisiona: i32 = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'view' AND name = ?1",
        params![&vista_base],
        |r| r.get(0),
    )?;

    let vista_final = if colisiona > 0 {
        format!("{}_{}", vista_base, categoria_id)
    } else {
        vista_base
    };

    conn.execute_batch(&format!(
        "DROP VIEW IF EXISTS \"{}\";",
        vista_final.replace('"', "\"\"")
    ))?;

    let mut stmt = conn.prepare(
        "SELECT nombre_campo
         FROM Formularios_Campos
         WHERE entidad_id = ?1
         ORDER BY orden_tabla ASC",
    )?;
    let rows = stmt.query_map(params![categoria_id], |r| r.get::<_, String>(0))?;

    let mut usados = HashSet::new();
    usados.insert("id".to_string());
    if registrar_fechas {
        usados.insert("fecha_hora_creacion".to_string());
        usados.insert("fecha_hora_actualizacion".to_string());
    }

    let mut columnas_sql = vec!["    id".to_string()];

    for row in rows {
        let nombre_campo = row?;
        let col_base = texto::slugify_identificador(&nombre_campo, "");
        let mut col_final = col_base.clone();
        let mut sufijo = 2;

        while !usados.insert(col_final.clone()) {
            col_final = format!("{}_{}", col_base, sufijo);
            sufijo += 1;
        }

        columnas_sql.push(format!(
            "    json_extract(json_values, {}) AS \"{}\"",
            escapar_json_path_sql(&nombre_campo),
            col_final
        ));
    }

    if registrar_fechas {
        columnas_sql.push("    fecha_hora_creacion".to_string());
        columnas_sql.push("    fecha_hora_actualizacion".to_string());
    }

    let ddl = format!(
        "CREATE VIEW \"{}\" AS\nSELECT\n{}\nFROM Registros\nWHERE categoria_id = {};",
        vista_final.replace('"', "\"\""),
        columnas_sql.join(",\n"),
        categoria_id
    );

    conn.execute_batch(&ddl)?;
    Ok(())
}

fn eliminar_vista_categoria(
    conn: &Connection,
    categoria_id: i32,
    nombre_categoria: &str,
) -> CmdResult<()> {
    let vista_base = texto::slugify_identificador(nombre_categoria, "v_");
    let vista_con_id = format!("{}_{}", vista_base, categoria_id);

    conn.execute_batch(&format!(
        "DROP VIEW IF EXISTS \"{}\";\nDROP VIEW IF EXISTS \"{}\";",
        vista_base.replace('"', "\"\""),
        vista_con_id.replace('"', "\"\"")
    ))?;
    Ok(())
}

#[allow(dead_code)]
pub fn sincronizar_todas_las_vistas(conn: &Connection) -> CmdResult<()> {
    let mut stmt = conn.prepare("SELECT id, nombre, registrar_fechas FROM Categorias")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i32>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, i32>(2)? != 0,
        ))
    })?;

    for row in rows {
        let (id, nombre, registrar_fechas) = row?;
        sincronizar_vista_categoria(conn, id, &nombre, registrar_fechas, None)?;
    }

    Ok(())
}

// ==========================================
// COMANDOS TAURI
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn obtener_categorias(
    state: State<AppState>,
    tipo: Option<TipoCategoria>,
) -> CmdResult<Vec<Categoria>> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let mut categorias = Vec::new();

    match tipo {
        Some(t) => {
            let mut stmt = conn.prepare(
                "SELECT id, icono, nombre, tipo, registrar_fechas
                 FROM Categorias
                 WHERE tipo = ?1",
            )?;
            let rows = stmt.query_map(params![t], mapear_categoria)?;
            for row in rows {
                categorias.push(row?);
            }
        }
        None => {
            let mut stmt = conn.prepare(
                "SELECT id, icono, nombre, tipo, registrar_fechas
                 FROM Categorias",
            )?;
            let rows = stmt.query_map([], mapear_categoria)?;
            for row in rows {
                categorias.push(row?);
            }
        }
    }

    Ok(categorias)
}

#[tauri::command]
#[specta::specta]
pub fn obtener_categoria_por_id(state: State<AppState>, id: i32) -> CmdResult<Categoria> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    conn.query_row(
        "SELECT id, icono, nombre, tipo, registrar_fechas
         FROM Categorias
         WHERE id = ?1",
        params![id],
        mapear_categoria,
    )
    .optional()?
    .ok_or_else(|| AppError::NotFound(format!("Categoría con ID {} no encontrada.", id)))
}

#[tauri::command]
#[specta::specta]
pub fn obtener_campos_por_categoria(
    state: State<AppState>,
    categoria_id: i32,
) -> CmdResult<Vec<CampoFormulario>> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    obtener_campos_tx(&conn, categoria_id)
}

// ==========================================
// LÓGICA CORE (TESTEABLE SIN TAURI STATE)
// ==========================================

pub(crate) fn crear_categoria_core(
    conn: &mut Connection,
    input: CrearCategoriaInput,
) -> CmdResult<i32> {
    let validada = CategoriaValidada::try_from(input)?;
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO Categorias (icono, nombre, tipo, registrar_fechas)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            validada.icono,
            validada.nombre,
            validada.tipo,
            validada.registrar_fechas
        ],
    )?;

    let categoria_id = tx.last_insert_rowid() as i32;

    for campo in &validada.campos {
        insertar_campo_tx(&tx, categoria_id, campo)?;
    }

    sincronizar_vista_categoria(
        &tx,
        categoria_id,
        &validada.nombre,
        validada.registrar_fechas,
        None,
    )?;

    tx.commit()?;
    Ok(categoria_id)
}

pub(crate) fn actualizar_categoria_core(
    conn: &mut Connection,
    input: ActualizarCategoriaInput,
) -> CmdResult<()> {
    let validada = CategoriaValidada::try_from(input)?;
    let cat_id = validada
        .id
        .ok_or_else(|| AppError::Validation("Falta el ID de la categoría.".into()))?;

    let tx = conn.transaction()?;

    let nombre_anterior: String = tx
        .query_row(
            "SELECT nombre FROM Categorias WHERE id = ?1",
            params![cat_id],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "No se pudo actualizar: la categoría {} no existe.",
                cat_id
            ))
        })?;

    // 1. Leer estado actual en BD
    let campos_actuales: Vec<CampoValidado> = obtener_campos_tx(&tx, cat_id)?
        .into_iter()
        .map(CampoValidado::try_from)
        .collect::<CmdResult<Vec<_>>>()?;

    let tiene_registros: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM Registros WHERE categoria_id = ?1)",
        params![cat_id],
        |r| r.get(0),
    )?;

    // 2. Planificar migraciones en memoria (lógica pura del dominio)
    let plan = planificar_actualizacion(&campos_actuales, &validada.campos, tiene_registros)?;

    // 3. Ejecutar validaciones y migraciones sobre `Registros` en orden seguro
    if tiene_registros {
        verificar_opciones_no_en_uso(&tx, cat_id, &plan.opciones_a_eliminar)?;
        verificar_campos_no_nulos(&tx, cat_id, &plan.campos_a_verificar_no_nulos)?;
        limpiar_campos_eliminados(&tx, cat_id, &plan.campos_a_eliminar)?;
        aplicar_renombres_campos(&tx, cat_id, &plan.campos_a_renombrar)?;
        aplicar_renombres_opciones(&tx, cat_id, &plan.opciones_a_renombrar)?;
    }

    // 4. Actualizar categoría y sincronizar campos respetando IDs
    tx.execute(
        "UPDATE Categorias
         SET icono = ?1, nombre = ?2, tipo = ?3, registrar_fechas = ?4
         WHERE id = ?5",
        params![
            validada.icono,
            validada.nombre,
            validada.tipo,
            validada.registrar_fechas,
            cat_id
        ],
    )?;

    sincronizar_campos_tx(&tx, cat_id, &validada.campos, &plan.campos_a_eliminar)?;

    // 5. Recrear vista dinámica
    let vista_anterior = texto::slugify_identificador(&nombre_anterior, "v_");
    sincronizar_vista_categoria(
        &tx,
        cat_id,
        &validada.nombre,
        validada.registrar_fechas,
        Some(&vista_anterior),
    )?;

    tx.commit()?;
    Ok(())
}

pub(crate) fn eliminar_categoria_core(conn: &mut Connection, id: i32) -> CmdResult<()> {
    let tx = conn.transaction()?;

    let nombre: String = tx
        .query_row(
            "SELECT nombre FROM Categorias WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("La categoría {} no existe.", id)))?;

    tx.execute("DELETE FROM Categorias WHERE id = ?1", params![id])
        .map_err(|e| {
            if es_violacion_fk(&e) {
                AppError::Validation(
                    "No se puede eliminar la categoría porque tiene registros o tipos de relación asociados."
                        .into(),
                )
            } else {
                AppError::Database(e.to_string())
            }
        })?;

    eliminar_vista_categoria(&tx, id, &nombre)?;

    tx.commit()?;
    Ok(())
}

// ==========================================
// WRAPPERS TAURI
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn crear_categoria_con_formulario(
    state: State<AppState>,
    input: CrearCategoriaInput,
) -> CmdResult<i32> {
    let mut conn = state.conn()?;
    crear_categoria_core(&mut conn, input)
}

#[tauri::command]
#[specta::specta]
pub fn actualizar_categoria_con_formulario(
    state: State<AppState>,
    input: ActualizarCategoriaInput,
) -> CmdResult<()> {
    let mut conn = state.conn()?;
    actualizar_categoria_core(&mut conn, input)
}

#[tauri::command]
#[specta::specta]
pub fn eliminar_categoria(state: State<AppState>, id: i32) -> CmdResult<()> {
    let mut conn = state.conn()?;
    eliminar_categoria_core(&mut conn, id)
}

#[cfg(test)]
#[path = "categoria_tests.rs"]
mod tests;
