use std::{collections::HashMap, path::Path};

use crate::{
    error::{AppError, CmdResult},
    models::{
        formato_exportacion::{EtiquetaMapeo, TipoFormato},
        valor_sql::ValorSql,
    },
};

pub mod csv;
pub mod docx;
pub mod json;
pub mod xlsx;
pub mod xml_utils;

pub struct ContextoRender<'a> {
    pub ruta_plantilla: Option<&'a Path>, // None para CSV y JSON
    pub ruta_salida: &'a Path,
    #[allow(dead_code)] // Se usará en csv.rs y json.rs
    pub columnas: &'a [String],
    pub filas: &'a [HashMap<String, ValorSql>],
    pub mapeo_etiquetas: &'a [EtiquetaMapeo],
}

pub fn renderizar(formato: TipoFormato, ctx: &ContextoRender<'_>) -> CmdResult<()> {
    match formato {
        TipoFormato::Docx => docx::renderizar(ctx),
        TipoFormato::Xlsx => Err(AppError::Validation(
            "El motor de exportación XLSX aún no está implementado.".into(),
        )),
        TipoFormato::Csv => Err(AppError::Validation(
            "El motor de exportación CSV aún no está implementado.".into(),
        )),
        TipoFormato::Json => Err(AppError::Validation(
            "El motor de exportación JSON aún no está implementado.".into(),
        )),
    }
}
