use crate::models::valor_sql::ValorSql;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::HashMap;

// --- Enums ---

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
pub enum TipoFormato {
    #[serde(rename = "docx")]
    Docx,
    #[serde(rename = "xlsx")]
    Xlsx,
    #[serde(rename = "csv")]
    Csv,
    #[serde(rename = "json")]
    Json,
}

impl_sql_enum!(TipoFormato {
    Docx => "docx",
    Xlsx => "xlsx",
    Csv => "csv",
    Json => "json",
});

impl TipoFormato {
    pub fn requiere_plantilla(self) -> bool {
        matches!(self, TipoFormato::Docx | TipoFormato::Xlsx)
    }

    pub fn extension(self) -> &'static str {
        match self {
            TipoFormato::Docx => "docx",
            TipoFormato::Xlsx => "xlsx",
            TipoFormato::Csv => "csv",
            TipoFormato::Json => "json",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
#[serde(tag = "tipo_input")]
pub enum ParametroMapeo {
    Select {
        token: String,
        categoria_id: i32,
    },
    Date {
        token: String,
        default_now: bool,
    },
    Text {
        token: String,
        default_value: Option<String>,
    },
}

// --- Structs ---

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct EtiquetaMapeo {
    pub token: String,
    pub tag: String,
    #[serde(default)]
    pub es_lista: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct FormatoExportacion {
    pub id: i32,
    pub nombre: String,
    pub tipo_formato: TipoFormato,
    pub nombre_formato: String,
    pub ruta_archivo: Option<String>,
    pub consulta_sql: String,
    pub mapeo_parametros: Vec<ParametroMapeo>,
    pub mapeo_etiquetas: Vec<EtiquetaMapeo>,
    pub generar_multiples_archivos: bool,
}

// --- Inputs ---

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct CrearFormatoInput {
    pub nombre: String,
    pub tipo_formato: TipoFormato,
    pub nombre_formato: String,
    pub ruta_archivo: Option<String>,
    pub consulta_sql: String,
    pub mapeo_parametros: Vec<ParametroMapeo>,
    pub mapeo_etiquetas: Vec<EtiquetaMapeo>,
    pub generar_multiples_archivos: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct ActualizarFormatoInput {
    pub id: i32,
    pub nombre: String,
    pub tipo_formato: TipoFormato,
    pub nombre_formato: String,
    pub ruta_archivo: Option<String>,
    pub consulta_sql: String,
    pub mapeo_parametros: Vec<ParametroMapeo>,
    pub mapeo_etiquetas: Vec<EtiquetaMapeo>,
    pub generar_multiples_archivos: bool,
}

#[derive(Serialize, Deserialize, Debug, Type)]
pub struct EjecutarSqlReadonlyInput {
    pub consulta_sql: String,
    pub parametros: HashMap<String, ValorSql>,
}

#[derive(Serialize, Deserialize, Debug, Type)]
pub struct GenerarDocumentoInput {
    pub formato_id: i32,
    pub parametros: HashMap<String, ValorSql>,
    pub ruta_destino: String,
}

// --- Outputs ---

#[derive(Serialize, Deserialize, Debug, Type)]
pub struct InspeccionSqlOutput {
    pub columnas: Vec<String>,
    pub parametros_detectados: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Type)]
pub struct ResultadoSqlReadonlyOutput {
    pub columnas: Vec<String>,
    pub filas: Vec<HashMap<String, ValorSql>>,
}

#[derive(Serialize, Deserialize, Debug, Type)]
pub struct GenerarDocumentoOutput {
    pub archivos_generados: Vec<String>,
}
