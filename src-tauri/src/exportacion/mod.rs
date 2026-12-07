use std::collections::HashMap;
use std::fs;
use std::path::Path;

use chrono::Local;
use tauri::State;

use crate::error::{AppError, CmdResult};
use crate::models::formato_exportacion::{
    FormatoExportacion, GenerarDocumentoOutput, ParametroMapeo,
};
use crate::models::valor_sql::ValorSql;
use crate::state::AppState;

use self::renderers::{ContextoRender, renderizar};
use self::sql_engine::ejecutar_sql_interno;
use self::storage::resolver_nombre_archivo;

pub mod renderers;
pub mod sql_engine;
pub mod storage;

pub fn generar_desde_formato(
    state: &State<AppState>,
    formato: FormatoExportacion,
    parametros: HashMap<String, ValorSql>,
    ruta_destino: &str,
) -> CmdResult<GenerarDocumentoOutput> {
    // 1. Validar plantilla física solo cuando el tipo de formato la requiere (docx/xlsx)
    let ruta_plantilla = if formato.tipo_formato.requiere_plantilla() {
        let ruta_str = formato.ruta_archivo.as_deref().ok_or_else(|| {
            AppError::FileSystem(format!(
                "El formato '{}' requiere una plantilla (.{}), pero no tiene archivo asociado.",
                formato.nombre,
                formato.tipo_formato.extension()
            ))
        })?;

        let path = Path::new(ruta_str);
        if !path.exists() || !path.is_file() {
            return Err(AppError::FileSystem(format!(
                "No se encuentra el archivo de plantilla en '{}'.",
                ruta_str
            )));
        }
        Some(path)
    } else {
        None
    };

    let extension = formato.tipo_formato.extension();

    // 2. Completar valores por defecto definidos en mapeo_parametros
    let mut parametros_resueltos = parametros;
    for param in &formato.mapeo_parametros {
        match param {
            ParametroMapeo::Date { token, default_now }
                if *default_now && !parametros_resueltos.contains_key(token) =>
            {
                let hoy = Local::now().format("%Y-%m-%d").to_string();
                parametros_resueltos.insert(token.clone(), ValorSql::Texto(hoy));
            }
            ParametroMapeo::Text {
                token,
                default_value: Some(val),
            } if !parametros_resueltos.contains_key(token) => {
                parametros_resueltos.insert(token.clone(), ValorSql::Texto(val.clone()));
            }
            _ => {}
        }
    }

    // 3. Ejecutar la consulta SQL en modo solo lectura
    let resultado = ejecutar_sql_interno(state, &formato.consulta_sql, &parametros_resueltos)?;

    if resultado.filas.is_empty() {
        return Err(AppError::NotFound(
            "La consulta SQL no devolvió registros con los parámetros proporcionados.".into(),
        ));
    }

    // 4. Generar 1 archivo por registro o 1 archivo consolidado
    let destino_base = Path::new(ruta_destino);
    let mut archivos_generados = Vec::new();

    if formato.generar_multiples_archivos {
        let carpeta_destino = if destino_base.extension().is_some() {
            destino_base.parent().unwrap_or(destino_base)
        } else {
            destino_base
        };

        fs::create_dir_all(carpeta_destino).map_err(|e| {
            AppError::FileSystem(format!("No se pudo crear la carpeta destino: {}", e))
        })?;

        let mut nombres_usados: HashMap<String, usize> = HashMap::new();

        for (idx, fila) in resultado.filas.iter().enumerate() {
            let nombre_archivo = resolver_nombre_archivo(
                &formato.nombre_formato,
                fila,
                &formato.mapeo_etiquetas,
                extension,
            )?;

            let count = nombres_usados
                .entry(nombre_archivo.to_lowercase())
                .and_modify(|c| *c += 1)
                .or_insert(1);

            let nombre_final = if *count == 1 {
                nombre_archivo
            } else {
                let stem = Path::new(&nombre_archivo)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("documento");
                format!("{} ({}).{}", stem, count, extension)
            };

            let ruta_salida = carpeta_destino.join(nombre_final);
            let ctx = ContextoRender {
                ruta_plantilla,
                ruta_salida: &ruta_salida,
                columnas: &resultado.columnas,
                filas: &resultado.filas[idx..=idx],
                mapeo_etiquetas: &formato.mapeo_etiquetas,
            };

            renderizar(formato.tipo_formato, &ctx)?;
            archivos_generados.push(ruta_salida.to_string_lossy().to_string());
        }
    } else {
        let primera_fila = &resultado.filas[0];
        let ruta_salida = if destino_base.extension().is_some() {
            destino_base.to_path_buf()
        } else {
            let nombre_archivo = resolver_nombre_archivo(
                &formato.nombre_formato,
                primera_fila,
                &formato.mapeo_etiquetas,
                extension,
            )?;
            destino_base.join(nombre_archivo)
        };

        let ctx = ContextoRender {
            ruta_plantilla,
            ruta_salida: &ruta_salida,
            columnas: &resultado.columnas,
            filas: &resultado.filas,
            mapeo_etiquetas: &formato.mapeo_etiquetas,
        };

        renderizar(formato.tipo_formato, &ctx)?;
        archivos_generados.push(ruta_salida.to_string_lossy().to_string());
    }

    Ok(GenerarDocumentoOutput { archivos_generados })
}
