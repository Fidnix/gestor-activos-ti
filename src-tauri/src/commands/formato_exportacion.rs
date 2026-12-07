use crate::error::{AppError, CmdResult};
use crate::exportacion::generar_desde_formato;
use crate::exportacion::sql_engine::{ejecutar_sql_interno, inspeccionar_sql_interno};
use crate::exportacion::storage::{copiar_archivo_a_formatos, eliminar_archivo_interno};
use crate::models::formato_exportacion::{
    ActualizarFormatoInput, CrearFormatoInput, EjecutarSqlReadonlyInput, FormatoExportacion,
    GenerarDocumentoInput, GenerarDocumentoOutput, InspeccionSqlOutput, ResultadoSqlReadonlyOutput,
    TipoFormato,
};
use crate::state::AppState;
use rusqlite::{OptionalExtension, Row, params, types::Type as SqlType};
use std::path::Path;
use tauri::{AppHandle, State};

// ==========================================
// HELPERS INTERNOS
// ==========================================

fn validar_campos_formato<'a>(
    nombre: &str,
    tipo_formato: TipoFormato,
    nombre_formato: &str,
    ruta_archivo: &'a Option<String>,
    consulta_sql: &str,
) -> CmdResult<Option<&'a str>> {
    if nombre.trim().is_empty() {
        return Err(AppError::Validation(
            "El nombre del formato es obligatorio.".into(),
        ));
    }
    if nombre_formato.trim().is_empty() {
        return Err(AppError::Validation(
            "La plantilla de nombre de archivo es obligatoria.".into(),
        ));
    }
    if consulta_sql.trim().is_empty() {
        return Err(AppError::Validation(
            "La consulta SQL es obligatoria.".into(),
        ));
    }

    if tipo_formato.requiere_plantilla() {
        let ruta = ruta_archivo
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .ok_or_else(|| {
                AppError::Validation(format!(
                    "Debe seleccionar una plantilla (.{}) para este tipo de formato.",
                    tipo_formato.extension()
                ))
            })?;

        let ext_esperada = tipo_formato.extension();
        let ext_actual = Path::new(ruta)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase());

        if ext_actual.as_deref() != Some(ext_esperada) {
            return Err(AppError::Validation(format!(
                "La plantilla seleccionada debe tener extensión '.{}'.",
                ext_esperada
            )));
        }

        Ok(Some(ruta))
    } else {
        Ok(None)
    }
}

fn mapear_formato(row: &Row) -> rusqlite::Result<FormatoExportacion> {
    let raw_parametros: String = row.get(6)?;
    let raw_etiquetas: String = row.get(7)?;

    let mapeo_parametros = serde_json::from_str(&raw_parametros)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(6, SqlType::Text, Box::new(e)))?;

    let mapeo_etiquetas = serde_json::from_str(&raw_etiquetas)
        .map_err(|e| rusqlite::Error::FromSqlConversionFailure(7, SqlType::Text, Box::new(e)))?;

    Ok(FormatoExportacion {
        id: row.get(0)?,
        nombre: row.get(1)?,
        tipo_formato: row.get(2)?,
        nombre_formato: row.get(3)?,
        ruta_archivo: row.get(4)?,
        consulta_sql: row.get(5)?,
        mapeo_parametros,
        mapeo_etiquetas,
        generar_multiples_archivos: row.get::<_, i32>(8)? != 0,
    })
}

fn obtener_formato_interno(state: &State<AppState>, id: i32) -> CmdResult<FormatoExportacion> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    conn.query_row(
        "SELECT id, nombre, tipo_formato, nombre_formato, ruta_archivo, consulta_sql,
                mapeo_parametros, mapeo_etiquetas, generar_multiples_archivos
         FROM Formatos_Exportacion
         WHERE id = ?1",
        params![id],
        mapear_formato,
    )
    .optional()?
    .ok_or_else(|| {
        AppError::NotFound(format!(
            "Formato de exportación con ID {} no encontrado.",
            id
        ))
    })
}

// ==========================================
// COMANDOS TAURI (CRUD)
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn obtener_formatos(state: State<AppState>) -> CmdResult<Vec<FormatoExportacion>> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let mut stmt = conn.prepare(
        "SELECT id, nombre, tipo_formato, nombre_formato, ruta_archivo, consulta_sql,
                mapeo_parametros, mapeo_etiquetas, generar_multiples_archivos
         FROM Formatos_Exportacion
         ORDER BY id DESC",
    )?;

    let rows = stmt.query_map([], mapear_formato)?;
    let mut formatos = Vec::new();
    for row in rows {
        formatos.push(row?);
    }

    Ok(formatos)
}

#[tauri::command]
#[specta::specta]
pub fn obtener_formato_por_id(state: State<AppState>, id: i32) -> CmdResult<FormatoExportacion> {
    obtener_formato_interno(&state, id)
}

#[tauri::command]
#[specta::specta]
pub fn crear_formato_exportacion(
    app: AppHandle,
    state: State<AppState>,
    input: CrearFormatoInput,
) -> CmdResult<i32> {
    let ruta_validada = validar_campos_formato(
        &input.nombre,
        input.tipo_formato,
        &input.nombre_formato,
        &input.ruta_archivo,
        &input.consulta_sql,
    )?;

    let parametros_json = serde_json::to_string(&input.mapeo_parametros)?;
    let etiquetas_json = serde_json::to_string(&input.mapeo_etiquetas)?;

    let ruta_interna = match ruta_validada {
        Some(origen) => Some(copiar_archivo_a_formatos(&app, origen)?),
        None => None,
    };

    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let resultado = conn.execute(
        "INSERT INTO Formatos_Exportacion (
            nombre, tipo_formato, nombre_formato, ruta_archivo, consulta_sql,
            mapeo_parametros, mapeo_etiquetas, generar_multiples_archivos
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            input.nombre,
            input.tipo_formato,
            input.nombre_formato,
            &ruta_interna,
            input.consulta_sql,
            parametros_json,
            etiquetas_json,
            input.generar_multiples_archivos,
        ],
    );

    if let Err(e) = resultado {
        if let Some(ref ruta) = ruta_interna {
            eliminar_archivo_interno(&app, ruta);
        }
        return Err(AppError::from(e));
    }

    Ok(conn.last_insert_rowid() as i32)
}

#[tauri::command]
#[specta::specta]
pub fn actualizar_formato_exportacion(
    app: AppHandle,
    state: State<AppState>,
    input: ActualizarFormatoInput,
) -> CmdResult<()> {
    let ruta_validada = validar_campos_formato(
        &input.nombre,
        input.tipo_formato,
        &input.nombre_formato,
        &input.ruta_archivo,
        &input.consulta_sql,
    )?;

    let parametros_json = serde_json::to_string(&input.mapeo_parametros)?;
    let etiquetas_json = serde_json::to_string(&input.mapeo_etiquetas)?;

    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let ruta_actual: Option<String> = conn
        .query_row(
            "SELECT ruta_archivo FROM Formatos_Exportacion WHERE id = ?1",
            params![input.id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "No se pudo actualizar: el formato con ID {} no existe.",
                input.id
            ))
        })?;

    let mut archivo_nuevo_copiado: Option<String> = None;
    let ruta_final: Option<String> = match ruta_validada {
        None => None,
        Some(nueva_ruta) if ruta_actual.as_deref() == Some(nueva_ruta) => ruta_actual.clone(),
        Some(nueva_ruta) => {
            let copiada = copiar_archivo_a_formatos(&app, nueva_ruta)?;
            archivo_nuevo_copiado = Some(copiada.clone());
            Some(copiada)
        }
    };

    let resultado = conn.execute(
        "UPDATE Formatos_Exportacion
         SET nombre = ?1, tipo_formato = ?2, nombre_formato = ?3, ruta_archivo = ?4,
             consulta_sql = ?5, mapeo_parametros = ?6, mapeo_etiquetas = ?7,
             generar_multiples_archivos = ?8
         WHERE id = ?9",
        params![
            input.nombre,
            input.tipo_formato,
            input.nombre_formato,
            &ruta_final,
            input.consulta_sql,
            parametros_json,
            etiquetas_json,
            input.generar_multiples_archivos,
            input.id,
        ],
    );

    if let Err(e) = resultado {
        if let Some(ref nueva) = archivo_nuevo_copiado {
            eliminar_archivo_interno(&app, nueva);
        }
        return Err(AppError::from(e));
    }

    if let Some(ref anterior) = ruta_actual
        && ruta_final.as_deref() != Some(anterior.as_str())
    {
        eliminar_archivo_interno(&app, anterior);
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn eliminar_formato_exportacion(
    app: AppHandle,
    state: State<AppState>,
    id: i32,
) -> CmdResult<()> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::Database("Error al obtener lock de la base de datos".into()))?;

    let ruta_actual: Option<String> = conn
        .query_row(
            "SELECT ruta_archivo FROM Formatos_Exportacion WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("El formato con ID {} no existe.", id)))?;

    conn.execute(
        "DELETE FROM Formatos_Exportacion WHERE id = ?1",
        params![id],
    )?;

    if let Some(ref ruta) = ruta_actual {
        eliminar_archivo_interno(&app, ruta);
    }

    Ok(())
}

// ==========================================
// COMANDOS TAURI: SQL Y GENERACIÓN
// ==========================================

#[tauri::command]
#[specta::specta]
pub fn inspeccionar_sql(
    state: State<AppState>,
    consulta_sql: String,
) -> CmdResult<InspeccionSqlOutput> {
    inspeccionar_sql_interno(&state, &consulta_sql)
}

#[tauri::command]
#[specta::specta]
pub fn ejecutar_consulta_readonly(
    state: State<AppState>,
    input: EjecutarSqlReadonlyInput,
) -> CmdResult<ResultadoSqlReadonlyOutput> {
    ejecutar_sql_interno(&state, &input.consulta_sql, &input.parametros)
}

#[tauri::command]
#[specta::specta]
pub fn generar_documento(
    state: State<AppState>,
    input: GenerarDocumentoInput,
) -> CmdResult<GenerarDocumentoOutput> {
    let formato = obtener_formato_interno(&state, input.formato_id)?;
    generar_desde_formato(&state, formato, input.parametros, &input.ruta_destino)
}
