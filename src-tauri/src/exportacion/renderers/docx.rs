use std::{
    collections::HashMap,
    fs,
    io::{Read, Write},
};

use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::{
    domain::formato_exportacion::{construir_reemplazos_fila, obtener_placeholders_lista},
    error::{AppError, CmdResult},
    exportacion::renderers::{
        ContextoRender,
        xml_utils::{encontrar_spans_etiqueta, reemplazar_en_xml},
    },
    models::{formato_exportacion::EtiquetaMapeo, valor_sql::ValorSql},
};

/// Busca la siguiente etiqueta de apertura `<tag_name` con delimitador XML válido desde `from`.
fn encontrar_siguiente_etiqueta(xml: &str, from: usize, tag_name: &str) -> Option<usize> {
    let open_prefix = format!("<{}", tag_name);
    let mut pos = from;

    while let Some(rel) = xml[pos..].find(&open_prefix) {
        let start = pos + rel;
        let after = start + open_prefix.len();

        let valid = xml
            .as_bytes()
            .get(after)
            .is_some_and(|b| matches!(b, b'>' | b' ' | b'\t' | b'\n' | b'\r' | b'/'));

        if valid {
            return Some(start);
        }
        pos = after;
    }

    None
}

/// Dado el índice inicial de `<tag_name ...>`, devuelve el índice inmediatamente posterior
/// a su `</tag_name>` emparejado (o a `/>` si es autocerrada), respetando anidamiento.
fn encontrar_fin_bloque(xml: &str, start: usize, tag_name: &str) -> Option<usize> {
    let close_tag = format!("</{}>", tag_name);
    let mut depth = 0usize;
    let mut scan = start;

    while scan < xml.len() {
        let next_open = encontrar_siguiente_etiqueta(xml, scan, tag_name);
        let next_close = xml[scan..].find(&close_tag).map(|i| scan + i);

        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                let gt_rel = xml[o..].find('>')?;
                let gt_pos = o + gt_rel;
                let es_autocerrada = xml.as_bytes()[gt_pos - 1] == b'/';

                if es_autocerrada {
                    if depth == 0 {
                        return Some(gt_pos + 1);
                    }
                } else {
                    depth += 1;
                }
                scan = gt_pos + 1;
            }
            (Some(o), None) => {
                let gt_rel = xml[o..].find('>')?;
                let gt_pos = o + gt_rel;
                let es_autocerrada = xml.as_bytes()[gt_pos - 1] == b'/';

                if es_autocerrada && depth == 0 {
                    return Some(gt_pos + 1);
                }
                if !es_autocerrada {
                    depth += 1;
                }
                scan = gt_pos + 1;
            }
            (_, Some(c)) => {
                depth = depth.saturating_sub(1);
                scan = c + close_tag.len();
                if depth == 0 {
                    return Some(scan);
                }
            }
            (None, None) => break,
        }
    }

    None
}

fn extraer_texto_plano_docx(bloque_xml: &str) -> String {
    encontrar_spans_etiqueta(bloque_xml, "w:t")
        .into_iter()
        .map(|(s, e)| &bloque_xml[s..e])
        .collect()
}

/// Clona cualquier fila `<w:tr>...</w:tr>` que contenga al menos una etiqueta marcada
/// con `es_lista = true` (o el marcador explícito `{#filas}...{/filas}`).
fn expandir_filas_tabla_docx(
    xml: &str,
    filas: &[HashMap<String, ValorSql>],
    mapeo_etiquetas: &[EtiquetaMapeo],
    placeholders_lista: &[String],
) -> CmdResult<String> {
    if placeholders_lista.is_empty() && !xml.contains("filas") {
        return Ok(xml.to_string());
    }

    let mut out = String::with_capacity(xml.len());
    let mut cursor = 0;

    while let Some(tr_start) = encontrar_siguiente_etiqueta(xml, cursor, "w:tr") {
        let Some(tr_end) = encontrar_fin_bloque(xml, tr_start, "w:tr") else {
            break;
        };

        out.push_str(&xml[cursor..tr_start]);
        let tr_block = &xml[tr_start..tr_end];
        let texto_fila = extraer_texto_plano_docx(tr_block);

        let tiene_bloque_explicito =
            texto_fila.contains("{#filas}") && texto_fila.contains("{/filas}");
        let tiene_etiqueta_lista = placeholders_lista
            .iter()
            .any(|tag| texto_fila.contains(tag.as_str()));

        if tiene_bloque_explicito || tiene_etiqueta_lista {
            for fila in filas {
                let mut reemplazos = construir_reemplazos_fila(fila, mapeo_etiquetas)?;
                if tiene_bloque_explicito {
                    reemplazos.insert("{#filas}".to_string(), String::new());
                    reemplazos.insert("{/filas}".to_string(), String::new());
                }
                out.push_str(&reemplazar_en_xml(tr_block, "w:t", &reemplazos));
            }
        } else {
            out.push_str(tr_block);
        }

        cursor = tr_end;
    }

    out.push_str(&xml[cursor..]);
    Ok(out)
}

/// Clona párrafos `<w:p>...</w:p>` (texto plano, viñetas y listas numeradas) ubicados
/// fuera de tablas `<w:tbl>` que contengan etiquetas marcadas con `es_lista = true`.
fn expandir_parrafos_lista_docx(
    xml: &str,
    filas: &[HashMap<String, ValorSql>],
    mapeo_etiquetas: &[EtiquetaMapeo],
    placeholders_lista: &[String],
) -> CmdResult<String> {
    if placeholders_lista.is_empty() {
        return Ok(xml.to_string());
    }

    let mut out = String::with_capacity(xml.len());
    let mut cursor = 0;

    while cursor < xml.len() {
        let next_tbl = encontrar_siguiente_etiqueta(xml, cursor, "w:tbl");
        let next_p = encontrar_siguiente_etiqueta(xml, cursor, "w:p");

        // Salta tablas completas: sus filas ya fueron procesadas en `expandir_filas_tabla_docx`
        if let Some(tbl_start) = next_tbl
            && next_p.is_none_or(|p_start| tbl_start < p_start)
        {
            let Some(tbl_end) = encontrar_fin_bloque(xml, tbl_start, "w:tbl") else {
                break;
            };
            out.push_str(&xml[cursor..tbl_end]);
            cursor = tbl_end;
            continue;
        }

        let Some(p_start) = next_p else {
            break;
        };
        let Some(p_end) = encontrar_fin_bloque(xml, p_start, "w:p") else {
            break;
        };

        out.push_str(&xml[cursor..p_start]);
        let p_block = &xml[p_start..p_end];
        let texto_parrafo = extraer_texto_plano_docx(p_block);

        let tiene_etiqueta_lista = placeholders_lista
            .iter()
            .any(|tag| texto_parrafo.contains(tag.as_str()));

        if tiene_etiqueta_lista {
            for fila in filas {
                let reemplazos = construir_reemplazos_fila(fila, mapeo_etiquetas)?;
                out.push_str(&reemplazar_en_xml(p_block, "w:t", &reemplazos));
            }
        } else {
            out.push_str(p_block);
        }

        cursor = p_end;
    }

    out.push_str(&xml[cursor..]);
    Ok(out)
}

pub fn renderizar(ctx: &ContextoRender<'_>) -> CmdResult<()> {
    let ruta_plantilla = ctx.ruta_plantilla.ok_or_else(|| {
        AppError::Validation("El formato DOCX requiere una plantilla física.".into())
    })?;

    let primera_fila = ctx.filas.first().ok_or_else(|| {
        AppError::NotFound("No hay registros para generar el documento DOCX.".into())
    })?;

    let reemplazos_escalares = construir_reemplazos_fila(primera_fila, ctx.mapeo_etiquetas)?;
    let placeholders_lista = obtener_placeholders_lista(ctx.mapeo_etiquetas);

    let archivo_entrada = fs::File::open(ruta_plantilla).map_err(|e| {
        AppError::FileSystem(format!(
            "No se pudo abrir la plantilla '{}': {}",
            ruta_plantilla.display(),
            e
        ))
    })?;

    let mut archive = ZipArchive::new(archivo_entrada).map_err(|e| {
        AppError::FileSystem(format!(
            "La plantilla no es un archivo DOCX (ZIP) válido: {}",
            e
        ))
    })?;

    if let Some(parent) = ctx.ruta_salida.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            AppError::FileSystem(format!("No se pudo crear la carpeta destino: {}", e))
        })?;
    }

    let archivo_salida = fs::File::create(ctx.ruta_salida).map_err(|e| {
        AppError::FileSystem(format!(
            "No se pudo crear el archivo '{}': {}",
            ctx.ruta_salida.display(),
            e
        ))
    })?;

    let mut writer = ZipWriter::new(archivo_salida);

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| AppError::FileSystem(format!("Error leyendo entrada ZIP: {}", e)))?;

        let entry_name = entry
            .name()
            .map_err(|e| AppError::FileSystem(format!("Nombre de entrada ZIP inválido: {}", e)))?
            .into_owned();
        let options = SimpleFileOptions::default().compression_method(entry.compression());

        if entry.is_dir() {
            writer
                .add_directory(&entry_name, options)
                .map_err(|e| AppError::FileSystem(e.to_string()))?;
            continue;
        }

        let es_documento_principal = entry_name == "word/document.xml";
        let es_header_o_footer = (entry_name.starts_with("word/header")
            || entry_name.starts_with("word/footer"))
            && entry_name.ends_with(".xml");

        writer
            .start_file(&entry_name, options)
            .map_err(|e| AppError::FileSystem(e.to_string()))?;

        if es_documento_principal || es_header_o_footer {
            let mut xml = String::new();
            entry
                .read_to_string(&mut xml)
                .map_err(|e| AppError::FileSystem(format!("Error leyendo XML interno: {}", e)))?;

            if es_documento_principal {
                xml = expandir_filas_tabla_docx(
                    &xml,
                    ctx.filas,
                    ctx.mapeo_etiquetas,
                    &placeholders_lista,
                )?;
                xml = expandir_parrafos_lista_docx(
                    &xml,
                    ctx.filas,
                    ctx.mapeo_etiquetas,
                    &placeholders_lista,
                )?;
            }

            let xml_procesado = reemplazar_en_xml(&xml, "w:t", &reemplazos_escalares);
            writer
                .write_all(xml_procesado.as_bytes())
                .map_err(|e| AppError::FileSystem(e.to_string()))?;
        } else {
            let mut bytes = Vec::new();
            entry
                .read_to_end(&mut bytes)
                .map_err(|e| AppError::FileSystem(e.to_string()))?;
            writer
                .write_all(&bytes)
                .map_err(|e| AppError::FileSystem(e.to_string()))?;
        }
    }

    writer
        .finish()
        .map_err(|e| AppError::FileSystem(format!("Error finalizando archivo DOCX: {}", e)))?;

    Ok(())
}
