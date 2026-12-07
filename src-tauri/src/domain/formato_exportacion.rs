use std::collections::HashMap;

use crate::{
    error::{AppError, CmdResult},
    models::{formato_exportacion::EtiquetaMapeo, valor_sql::ValorSql},
};

/// Valida que todos los `token` configurados en `mapeo_etiquetas` existan en las
/// columnas devueltas por el SQL (detecta errores incluso si la consulta devuelve 0 filas).
fn validar_columnas_mapeo(columnas: &[String], mapeo_etiquetas: &[EtiquetaMapeo]) -> CmdResult<()> {
    for et in mapeo_etiquetas {
        let token = et.token.trim();
        if !columnas.iter().any(|col| col == token) {
            return Err(AppError::Validation(format!(
                "La etiqueta '{}' apunta a la columna '{}', pero la consulta SQL no la devuelve.",
                et.tag, token
            )));
        }
    }
    Ok(())
}

fn insertar_placeholder(map: &mut HashMap<String, String>, clave: &str, valor: &str) {
    let limpia = clave.trim().trim_start_matches('{').trim_end_matches('}');
    if limpia.is_empty() {
        return;
    }
    map.insert(format!("{{{}}}", limpia), valor.to_string());
    map.insert(format!("{{{{{}}}}}", limpia), valor.to_string());
}

pub fn construir_reemplazos_fila(
    fila: &HashMap<String, ValorSql>,
    mapeo_etiquetas: &[EtiquetaMapeo],
) -> CmdResult<HashMap<String, String>> {
    let mut map = HashMap::new();

    // 1. Permite usar directamente el nombre de la columna SQL como {columna}
    for (col, val) in fila {
        let texto = val.to_string();
        insertar_placeholder(&mut map, col, &texto);
    }

    // 2. Aplica el mapeo explícito { token (columna SQL) -> tag (etiqueta en plantilla) }
    for et in mapeo_etiquetas {
        let token = et.token.trim();
        let val = fila.get(token).ok_or_else(|| {
            AppError::Validation(format!(
                "La etiqueta '{}' apunta a la columna '{}', pero la consulta SQL no devolvió esa columna.",
                et.tag, token
            ))
        })?;

        let texto = val.to_string();
        insertar_placeholder(&mut map, &et.tag, &texto);
    }

    Ok(map)
}

/// Devuelve todos los placeholders (`{tag}` y `{{tag}}`) marcados con `es_lista = true`.
pub fn obtener_placeholders_lista(mapeo_etiquetas: &[EtiquetaMapeo]) -> Vec<String> {
    let mut tags = Vec::new();

    for et in mapeo_etiquetas.iter().filter(|e| e.es_lista) {
        let base = et.tag.trim().trim_start_matches('{').trim_end_matches('}');
        let limpia = if base.is_empty() {
            et.token.trim()
        } else {
            base
        };

        if !limpia.is_empty() {
            tags.push(format!("{{{}}}", limpia));
            tags.push(format!("{{{{{}}}}}", limpia));
        }
    }

    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn etiqueta(token: &str, tag: &str) -> EtiquetaMapeo {
        EtiquetaMapeo {
            token: token.into(),
            tag: tag.into(),
            es_lista: false,
        }
    }

    #[test]
    fn null_en_columna_existente_se_reemplaza_por_cadena_vacia() {
        let mut fila = HashMap::new();
        fila.insert("nombre".into(), ValorSql::Texto("Ana".into()));
        fila.insert("accesorio".into(), ValorSql::Null);

        let mapeo = vec![etiqueta("accesorio", "{acc}")];
        let res = construir_reemplazos_fila(&fila, &mapeo).unwrap();

        assert_eq!(res.get("{nombre}").map(String::as_str), Some("Ana"));
        assert_eq!(res.get("{acc}").map(String::as_str), Some(""));
        assert_eq!(res.get("{{acc}}").map(String::as_str), Some(""));
    }

    #[test]
    fn columna_inexistente_en_fila_devuelve_error_de_validacion() {
        let mut fila = HashMap::new();
        fila.insert("nombre".into(), ValorSql::Texto("Ana".into()));

        let mapeo = vec![etiqueta("apellido", "apellidos")];
        let res = construir_reemplazos_fila(&fila, &mapeo);

        assert!(matches!(res, Err(AppError::Validation(_))));
    }

    #[test]
    fn validar_columnas_detecta_typo_aunque_no_haya_filas() {
        let columnas = vec!["nombre".into(), "dni".into()];
        let mapeo_ok = vec![etiqueta("dni", "documento")];
        let mapeo_mal = vec![etiqueta("apellido", "apellidos")];

        assert!(validar_columnas_mapeo(&columnas, &mapeo_ok).is_ok());
        assert!(matches!(
            validar_columnas_mapeo(&columnas, &mapeo_mal),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn lista_y_booleano_se_formatean_con_display() {
        let mut fila = HashMap::new();
        fila.insert("activo".into(), ValorSql::Bool(true));
        fila.insert(
            "puertos".into(),
            ValorSql::Lista(vec!["USB-C".into(), "HDMI".into()]),
        );

        let res = construir_reemplazos_fila(&fila, &[]).unwrap();

        assert_eq!(res.get("{activo}").map(String::as_str), Some("Sí"));
        assert_eq!(
            res.get("{puertos}").map(String::as_str),
            Some("USB-C, HDMI")
        );
    }
}
