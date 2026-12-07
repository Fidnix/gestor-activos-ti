use serde::{Deserialize, Serialize};

// --- Structs ---
#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct HistorialRelacionItem {
    pub id: i32,
    pub tipo_relacion_id: Option<i32>,
    pub origen_id: Option<i32>,
    pub destino_id: Option<i32>,
    pub fecha_hora_inicio: String,
    pub fecha_hora_fin: Option<String>, // None = relación aún activa
}

// --- Inputs ---
#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct FiltrarHistorialInput {
    pub registro_id: Option<i32>, // Busca en origen_id o destino_id
    pub tipo_relacion_id: Option<i32>,
    pub solo_activas: Option<bool>, // fecha_hora_fin IS NULL
    pub desde: Option<String>,      // ISO 8601
    pub hasta: Option<String>,      // ISO 8601
    pub cursor_id: Option<i32>,     // Infinite scroll
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct ExportarCorteInventarioInput {
    pub fecha_corte: String, // ISO 8601
    pub formato: String,     // "xlsx" | "pdf"
    pub categoria_id: Option<i32>,
    pub ruta_destino: String,
}

// --- Outputs ---
#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct HistorialPaginadoOutput {
    pub items: Vec<HistorialRelacionItem>,
    pub next_cursor: Option<i32>,
}

// --- Comandos ---
// obtener_historial_relaciones(input: FiltrarHistorialInput) -> CmdResult<HistorialPaginadoOutput>
// exportar_corte_inventario(input: ExportarCorteInventarioInput) -> CmdResult<String>
