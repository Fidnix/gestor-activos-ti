use serde::{Deserialize, Serialize};
use specta;
use std::collections::HashMap;

use crate::models::valor_sql::ValorSql;

// --- Structs ---
#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct Registro {
    pub id: i32,
    pub categoria_id: i32,
    pub json_values: HashMap<String, ValorSql>,
    pub fecha_hora_creacion: Option<String>, // ISO 8601 si registrar_fechas = true
    pub fecha_hora_actualizacion: Option<String>, // ISO 8601 si registrar_fechas = true
}

// --- Inputs ---
#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct FiltrarRegistrosInput {
    pub categoria_id: i32,
    pub busqueda_global: Option<String>,
    pub filtros_campo: HashMap<String, String>,
    pub relacionado_con_id: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct CrearRegistroInput {
    pub categoria_id: i32,
    pub json_values: HashMap<String, ValorSql>,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct ActualizarRegistroInput {
    pub id: i32,
    pub json_values: HashMap<String, ValorSql>,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct EliminarRegistrosLoteInput {
    pub ids: Vec<i32>,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct ImportarRegistrosInput {
    pub categoria_id: i32,
    pub ruta_archivo: String,                    // CSV / XLSX
    pub mapeo_columnas: HashMap<String, String>, // cabecera_archivo -> nombre_campo
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct ExportarRegistrosCsvInput {
    pub categoria_id: i32,
    pub ids: Option<Vec<i32>>, // None = todos los activos
    pub columnas: Vec<String>, // Orden exacto
    pub fecha_revision: Option<String>,
    pub ruta_destino: String,
}

// --- Outputs ---
#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct ErrorFilaImportacion {
    pub fila: i32,
    pub mensaje: String,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct ImportarRegistrosOutput {
    pub insertados: i32,
    pub errores: Vec<ErrorFilaImportacion>,
}
