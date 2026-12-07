use std::collections::HashMap;

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Encuentra todos los rangos de contenido (start, end) dentro de `<tag_name ...>CONTENIDO</tag_name>`.
/// Ignora etiquetas autocerradas (`<w:t/>`) y evita falsos positivos (`<t` vs `<tbl>`).
pub fn encontrar_spans_etiqueta(xml: &str, tag_name: &str) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let open_prefix = format!("<{}", tag_name);
    let close_tag = format!("</{}>", tag_name);
    let mut pos = 0;

    while let Some(rel) = xml[pos..].find(&open_prefix) {
        let tag_start = pos + rel;
        let after_name = tag_start + open_prefix.len();

        let Some(next_byte) = xml.as_bytes().get(after_name).copied() else {
            break;
        };

        // El carácter posterior al nombre de etiqueta debe ser delimitador XML
        if !matches!(next_byte, b'>' | b' ' | b'\t' | b'\n' | b'\r' | b'/') {
            pos = after_name;
            continue;
        }

        let Some(gt_rel) = xml[after_name..].find('>') else {
            break;
        };
        let gt_pos = after_name + gt_rel;

        // Etiqueta autocerrada (<w:t/>)
        if xml.as_bytes()[gt_pos - 1] == b'/' {
            pos = gt_pos + 1;
            continue;
        }

        let content_start = gt_pos + 1;
        let Some(close_rel) = xml[content_start..].find(&close_tag) else {
            break;
        };
        let content_end = content_start + close_rel;

        spans.push((content_start, content_end));
        pos = content_end + close_tag.len();
    }

    spans
}

/// Reemplaza placeholders incluso cuando Word/Excel partieron `{etiqueta}` en múltiples
/// nodos XML consecutivos (XML splitting), preservando intacto el formato del primer nodo.
pub fn reemplazar_en_xml(
    xml: &str,
    tag_name: &str,
    reemplazos: &HashMap<String, String>,
) -> String {
    if reemplazos.is_empty() {
        return xml.to_string();
    }

    let spans = encontrar_spans_etiqueta(xml, tag_name);
    if spans.is_empty() {
        return xml.to_string();
    }

    let mut full_text = String::new();
    let mut span_ranges: Vec<(usize, usize)> = Vec::with_capacity(spans.len());

    for &(s, e) in &spans {
        let f_start = full_text.len();
        full_text.push_str(&xml[s..e]);
        span_ranges.push((f_start, full_text.len()));
    }

    if !full_text.contains('{') {
        return xml.to_string();
    }

    // Ordenamos por longitud descendente para priorizar `{{tag}}` sobre `{tag}`
    let mut pares: Vec<(&String, &String)> = reemplazos.iter().collect();
    pares.sort_by_key(|a| std::cmp::Reverse(a.0.len()));

    let mut matches: Vec<(usize, usize, &str)> = Vec::new();
    let mut cursor = 0;

    while cursor < full_text.len() {
        if full_text.as_bytes()[cursor] == b'{'
            && let Some((key, val)) = pares
                .iter()
                .find(|(k, _)| full_text[cursor..].starts_with(k.as_str()))
        {
            matches.push((cursor, cursor + key.len(), val.as_str()));
            cursor += key.len();
            continue;
        }

        let ch = full_text[cursor..].chars().next().unwrap();
        cursor += ch.len_utf8();
    }

    if matches.is_empty() {
        return xml.to_string();
    }

    // Reconstruimos el contenido de cada span aplicando los reemplazos que lo cruzan
    let mut resultado = String::with_capacity(xml.len() + 128);
    let mut xml_cursor = 0;

    for (idx, &(s, e)) in spans.iter().enumerate() {
        resultado.push_str(&xml[xml_cursor..s]);

        let (sp_start, sp_end) = span_ranges[idx];
        let mut pos = sp_start;

        for &(m_start, m_end, repl) in &matches {
            if m_end <= sp_start {
                continue;
            }
            if m_start >= sp_end {
                break;
            }

            if m_start > pos {
                resultado.push_str(&full_text[pos..m_start]);
            }
            if m_start >= sp_start && m_start < sp_end {
                resultado.push_str(&xml_escape(repl));
            }
            pos = m_end.min(sp_end);
        }

        if pos < sp_end {
            resultado.push_str(&full_text[pos..sp_end]);
        }

        xml_cursor = e;
    }

    resultado.push_str(&xml[xml_cursor..]);
    resultado
}
