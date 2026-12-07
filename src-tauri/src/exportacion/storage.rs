use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use chrono::Local;
use tauri::{AppHandle, Manager};

use crate::{
    domain::formato_exportacion::construir_reemplazos_fila,
    error::{AppError, CmdResult},
    models::{formato_exportacion::EtiquetaMapeo, valor_sql::ValorSql},
};

pub fn sanitizar_nombre_archivo(nombre: &str) -> String {
    let limpio: String = nombre
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();

    let trimmed = limpio.trim().trim_end_matches('.');
    if trimmed.is_empty() {
        "documento".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn resolver_nombre_archivo(
    patron: &str,
    fila: &HashMap<String, ValorSql>,
    mapeo_etiquetas: &[EtiquetaMapeo],
    extension: &str,
) -> CmdResult<String> {
    let ahora = Local::now();
    let mut nombre = patron.to_string();

    // Tokens de fecha (@YYYY, @MM, @DD, @AA / @YY)
    nombre = nombre
        .replace("@YYYY", &ahora.format("%Y").to_string())
        .replace("@MM", &ahora.format("%m").to_string())
        .replace("@DD", &ahora.format("%d").to_string())
        .replace("@AA", &ahora.format("%y").to_string())
        .replace("@YY", &ahora.format("%y").to_string());

    // Etiquetas dinámicas de la fila ({nombre}, {dni}, etc.)
    let reemplazos = construir_reemplazos_fila(fila, mapeo_etiquetas)?;
    let mut pares: Vec<(&String, &String)> = reemplazos.iter().collect();
    pares.sort_by_key(|a| std::cmp::Reverse(a.0.len()));

    for (k, v) in pares {
        nombre = nombre.replace(k.as_str(), v.as_str());
    }

    let base = sanitizar_nombre_archivo(&nombre);
    let ext_sufijo = format!(".{}", extension);

    if base.to_lowercase().ends_with(&ext_sufijo) {
        Ok(base)
    } else {
        Ok(format!("{}{}", base, ext_sufijo))
    }
}

pub fn obtener_dir_formatos(app: &AppHandle) -> CmdResult<PathBuf> {
    let mut dir = app.path().app_data_dir().map_err(|e| {
        AppError::FileSystem(format!(
            "No se pudo obtener el directorio AppData de la aplicación: {}",
            e
        ))
    })?;
    dir.push("formatos");
    Ok(dir)
}

pub fn copiar_archivo_a_formatos(app: &AppHandle, ruta_origen: &str) -> CmdResult<String> {
    let origen = Path::new(ruta_origen);

    if !origen.exists() || !origen.is_file() {
        return Err(AppError::FileSystem(format!(
            "El archivo de plantilla no existe o no es válido: '{}'",
            ruta_origen
        )));
    }

    let nombre_archivo = origen
        .file_name()
        .ok_or_else(|| AppError::FileSystem("Ruta de plantilla inválida.".into()))?
        .to_string_lossy();

    let destino_dir = obtener_dir_formatos(app)?;
    fs::create_dir_all(&destino_dir).map_err(|e| {
        AppError::FileSystem(format!(
            "No se pudo crear la carpeta 'formatos' en AppData: {}",
            e
        ))
    })?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();

    let destino = destino_dir.join(format!("{}_{}", timestamp, nombre_archivo));

    fs::copy(origen, &destino).map_err(|e| {
        AppError::FileSystem(format!("No se pudo copiar la plantilla a AppData: {}", e))
    })?;

    Ok(destino.to_string_lossy().to_string())
}

/// Elimina el archivo físico solo si vive dentro de AppData/formatos.
/// Ignora errores si el archivo ya fue borrado manualmente del disco.
pub fn eliminar_archivo_interno(app: &AppHandle, ruta: &str) {
    if let Ok(dir_formatos) = obtener_dir_formatos(app) {
        let path = Path::new(ruta);
        if path.starts_with(&dir_formatos) {
            let _ = fs::remove_file(path);
        }
    }
}
