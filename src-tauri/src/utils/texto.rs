/// Convierte `Some("")` o `Some("   ")` en `None`, y recorta espacios si hay contenido.
pub fn limpiar_opt(val: Option<String>) -> Option<String> {
    val.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Convierte "Número de Serie" -> "numero_de_serie" y "Personas" -> "v_personas".
pub fn slugify_identificador(texto: &str, prefijo: &str) -> String {
    let mut limpio = String::with_capacity(texto.len());
    let mut prev_underscore = false;

    for ch in texto.chars() {
        let normalizado = match ch {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => Some('a'),
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => Some('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => Some('u'),
            'ñ' | 'Ñ' => Some('n'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        };

        match normalizado {
            Some(c) => {
                limpio.push(c);
                prev_underscore = false;
            }
            None if !prev_underscore && !limpio.is_empty() => {
                limpio.push('_');
                prev_underscore = true;
            }
            None => {}
        }
    }

    let trimmed = limpio.trim_end_matches('_');
    let base = if trimmed.is_empty() {
        "sin_nombre"
    } else {
        trimmed
    };

    let mut resultado = format!("{}{}", prefijo, base);
    if resultado.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        resultado.insert_str(0, "c_");
    }
    resultado
}

pub fn igual_sin_mayusculas(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}
