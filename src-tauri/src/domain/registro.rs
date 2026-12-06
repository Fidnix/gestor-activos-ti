use crate::domain::categoria::{CampoValidado, ConfigCampo, EvaluacionOpcion};
use crate::error::{AppError, CmdResult};
use crate::models::categoria::Opciones;
use crate::models::valor_sql::ValorSql;
use chrono::{NaiveDate, NaiveTime};
use regex::Regex;
use std::collections::{HashMap, HashSet};

// ==========================================
// 1. TIPOS DEL DOMINIO
// ==========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoRegistro {
    Crear,
    Actualizar,
}

/// Fecha y hora inyectadas desde `commands` para mantener el dominio 100 % puro y determinista.
#[derive(Debug, Clone)]
pub struct ContextoTiempo {
    pub fecha: String, // "YYYY-MM-DD"
    pub hora: String,  // "HH:MM"
}

/// Labels nuevos detectados en campos `Select` / `MultiSelect` con `auto_opciones = true`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NuevasOpcionesCampo {
    pub campo_id: i32,
    pub labels: Vec<String>,
}

/// Resultado validado y normalizado listo para persistir en `Registros.json_values`.
#[derive(Debug, Clone)]
pub struct RegistroValidado {
    pub json_values: HashMap<String, ValorSql>,
    pub nuevas_opciones: Vec<NuevasOpcionesCampo>,
}

// ==========================================
// 2. HELPERS DE NORMALIZACIÓN Y PARSEO
// ==========================================

/// Determina si un `ValorSql` es funcionalmente vacío.
fn es_vacio(val: &ValorSql) -> bool {
    match val {
        ValorSql::Null => true,
        ValorSql::Texto(s) => s.trim().is_empty(),
        ValorSql::Lista(items) => items.iter().all(|s| s.trim().is_empty()),
        _ => false,
    }
}

/// Convierte el `valor_defecto` almacenado como `TEXT` en `Formularios_Campos` a `ValorSql`.
fn parsear_valor_defecto(config: &ConfigCampo, raw: &str) -> CmdResult<ValorSql> {
    let val = raw.trim();
    match config {
        ConfigCampo::Texto { .. }
        | ConfigCampo::AreaTexto
        | ConfigCampo::Fecha { .. }
        | ConfigCampo::Hora { .. }
        | ConfigCampo::Select { .. } => Ok(ValorSql::Texto(val.to_string())),
        ConfigCampo::Entero { .. } => val.parse::<i32>().map(ValorSql::Entero).map_err(|_| {
            AppError::Validation(format!("Valor por defecto entero inválido: '{}'.", val))
        }),
        ConfigCampo::Decimal { .. } | ConfigCampo::Moneda { .. } => val
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(ValorSql::Decimal)
            .ok_or_else(|| {
                AppError::Validation(format!("Valor por defecto decimal inválido: '{}'.", val))
            }),
        ConfigCampo::MultiSelect { .. } => {
            let items: Vec<String> = if val.starts_with('[') {
                serde_json::from_str(val).map_err(|_| {
                    AppError::Validation(
                        "Valor por defecto de MultiSelect con JSON inválido.".into(),
                    )
                })?
            } else {
                val.split([',', ';'])
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            };
            Ok(ValorSql::Lista(items))
        }
        ConfigCampo::Booleano => match val.to_lowercase().as_str() {
            "true" | "1" | "si" | "sí" => Ok(ValorSql::Bool(true)),
            "false" | "0" | "no" => Ok(ValorSql::Bool(false)),
            _ => Err(AppError::Validation(format!(
                "Valor por defecto booleano inválido: '{}'.",
                val
            ))),
        },
    }
}

/// Resuelve `auto_date`, `auto_time` o `valor_defecto` cuando el campo llega vacío al crear.
fn resolver_valor_automatico(
    campo: &CampoValidado,
    tiempo: &ContextoTiempo,
) -> CmdResult<Option<ValorSql>> {
    match &campo.config {
        ConfigCampo::Fecha { auto_date: true } => {
            return Ok(Some(ValorSql::Texto(tiempo.fecha.clone())));
        }
        ConfigCampo::Hora { auto_time: true } => {
            return Ok(Some(ValorSql::Texto(tiempo.hora.clone())));
        }
        _ => {}
    }

    match &campo.valor_defecto {
        Some(def) => parsear_valor_defecto(&campo.config, def).map(Some),
        None => Ok(None),
    }
}

/// Valida y normaliza un valor concreto contra un `CampoValidado`.
/// Devuelve `(ValorSql normalizado, labels nuevos para auto_opciones)`.
fn validar_y_normalizar_campo(
    campo: &CampoValidado,
    valor: ValorSql,
) -> CmdResult<(ValorSql, Vec<String>)> {
    let nombre = &campo.nombre_campo;

    match (&campo.config, valor) {
        (ConfigCampo::Texto { regexp }, ValorSql::Texto(s)) => {
            let limpio = s.trim().to_string();
            if let Some(patron) = regexp {
                let re = Regex::new(patron).map_err(|_| {
                    AppError::Validation(format!("Regex inválida configurada en '{}'.", nombre))
                })?;
                if !re.is_match(&limpio) {
                    return Err(AppError::Validation(format!(
                        "El campo '{}' ('{}') no cumple el formato '{}'.",
                        nombre, limpio, patron
                    )));
                }
            }
            Ok((ValorSql::Texto(limpio), vec![]))
        }

        (ConfigCampo::AreaTexto, ValorSql::Texto(s)) => {
            Ok((ValorSql::Texto(s.trim().to_string()), vec![]))
        }

        (ConfigCampo::Entero { .. }, ValorSql::Entero(n)) => Ok((ValorSql::Entero(n), vec![])),

        (ConfigCampo::Decimal { .. } | ConfigCampo::Moneda { .. }, ValorSql::Decimal(n)) => {
            if !n.is_finite() {
                return Err(AppError::Validation(format!(
                    "El campo '{}' debe ser un número finito válido.",
                    nombre
                )));
            }
            Ok((ValorSql::Decimal(n), vec![]))
        }

        // En JSON un número exacto (ej. 100) se deserializa como `Entero` antes que `Decimal`
        (ConfigCampo::Decimal { .. } | ConfigCampo::Moneda { .. }, ValorSql::Entero(n)) => {
            Ok((ValorSql::Decimal(n as f64), vec![]))
        }

        (ConfigCampo::Fecha { .. }, ValorSql::Texto(s)) => {
            let limpio = s.trim();
            NaiveDate::parse_from_str(limpio, "%Y-%m-%d").map_err(|_| {
                AppError::Validation(format!(
                    "El campo '{}' ('{}') debe tener formato de fecha YYYY-MM-DD.",
                    nombre, limpio
                ))
            })?;
            Ok((ValorSql::Texto(limpio.to_string()), vec![]))
        }

        (ConfigCampo::Hora { .. }, ValorSql::Texto(s)) => {
            let limpio = s.trim();
            NaiveTime::parse_from_str(limpio, "%H:%M")
                .or_else(|_| NaiveTime::parse_from_str(limpio, "%H:%M:%S"))
                .map_err(|_| {
                    AppError::Validation(format!(
                        "El campo '{}' ('{}') debe tener formato de hora HH:MM.",
                        nombre, limpio
                    ))
                })?;
            Ok((ValorSql::Texto(limpio.to_string()), vec![]))
        }

        (ConfigCampo::Booleano, ValorSql::Bool(b)) => Ok((ValorSql::Bool(b), vec![])),

        (
            ConfigCampo::Select {
                opciones,
                auto_opciones,
            },
            ValorSql::Texto(s),
        ) => match ConfigCampo::evaluar_opcion(opciones, *auto_opciones, &s) {
            Ok(EvaluacionOpcion::Existente(label)) => Ok((ValorSql::Texto(label), vec![])),
            Ok(EvaluacionOpcion::Nueva(label)) => Ok((ValorSql::Texto(label.clone()), vec![label])),
            Err(msg) => Err(AppError::Validation(format!("En '{}': {}", nombre, msg))),
        },

        (
            ConfigCampo::MultiSelect {
                opciones,
                auto_opciones,
            },
            ValorSql::Lista(items),
        ) => {
            let mut vistos = HashSet::new();
            let mut normalizados = Vec::new();
            let mut nuevos = Vec::new();

            for raw in items {
                let limpio = raw.trim();
                if limpio.is_empty() {
                    continue;
                }

                match ConfigCampo::evaluar_opcion(opciones, *auto_opciones, limpio) {
                    Ok(EvaluacionOpcion::Existente(label)) => {
                        if vistos.insert(label.to_lowercase()) {
                            normalizados.push(label);
                        }
                    }
                    Ok(EvaluacionOpcion::Nueva(label)) => {
                        if vistos.insert(label.to_lowercase()) {
                            normalizados.push(label.clone());
                            nuevos.push(label);
                        }
                    }
                    Err(msg) => {
                        return Err(AppError::Validation(format!("En '{}': {}", nombre, msg)));
                    }
                }
            }

            Ok((ValorSql::Lista(normalizados), nuevos))
        }

        _ => Err(AppError::Validation(format!(
            "Tipo de dato inválido para el campo '{}' (se esperaba {:?}).",
            nombre,
            campo.config.tipo_input()
        ))),
    }
}

// ==========================================
// 3. PUERTAS DE ENTRADA DEL DOMINIO
// ==========================================

/// Valida y normaliza un registro completo contra el esquema de su categoría.
pub fn validar_registro(
    campos: &[CampoValidado],
    mut raw_values: HashMap<String, ValorSql>,
    modo: ModoRegistro,
    tiempo: &ContextoTiempo,
) -> CmdResult<RegistroValidado> {
    // 1. Bloquear llaves que no pertenecen al formulario de la categoría
    let nombres_validos: HashSet<&str> = campos.iter().map(|c| c.nombre_campo.as_str()).collect();
    for llave in raw_values.keys() {
        if !nombres_validos.contains(llave.as_str()) {
            return Err(AppError::Validation(format!(
                "El campo '{}' no pertenece al esquema de esta categoría.",
                llave
            )));
        }
    }

    let mut json_values = HashMap::with_capacity(campos.len());
    let mut nuevas_opciones = Vec::new();

    // 2. Evaluar cada campo definido en el esquema
    for campo in campos {
        let entrada = raw_values
            .remove(&campo.nombre_campo)
            .filter(|v| !es_vacio(v));

        let valor_efectivo = match entrada {
            Some(v) => Some(v),
            None if modo == ModoRegistro::Crear => resolver_valor_automatico(campo, tiempo)?,
            None => None,
        };

        let Some(valor) = valor_efectivo else {
            if campo.es_obligatorio {
                return Err(AppError::Validation(format!(
                    "El campo '{}' es obligatorio.",
                    campo.nombre_campo
                )));
            }
            continue;
        };

        let (normalizado, labels_nuevos) = validar_y_normalizar_campo(campo, valor)?;
        json_values.insert(campo.nombre_campo.clone(), normalizado);

        if !labels_nuevos.is_empty()
            && let Some(campo_id) = campo.id
        {
            nuevas_opciones.push(NuevasOpcionesCampo {
                campo_id,
                labels: labels_nuevos,
            });
        }
    }

    Ok(RegistroValidado {
        json_values,
        nuevas_opciones,
    })
}

/// Incorpora `nuevos_labels` a una lista existente de `Opciones` asignando IDs secuenciales
/// (`max_id + 1`) y deduplicando sin distinguir mayúsculas/minúsculas.
/// Devuelve `Some(lista_actualizada)` solo si realmente se agregó al menos una opción.
pub fn anexar_nuevas_opciones(
    existentes: &[Opciones],
    nuevos_labels: &[String],
) -> Option<Vec<Opciones>> {
    let mut resultado = existentes.to_vec();
    let mut vistos: HashSet<String> = resultado
        .iter()
        .map(|o| o.label.trim().to_lowercase())
        .collect();
    let mut next_id = resultado.iter().map(|o| o.id).max().unwrap_or(0) + 1;
    let mut cambio = false;

    for raw in nuevos_labels {
        let limpio = raw.trim();
        if limpio.is_empty() {
            continue;
        }
        if vistos.insert(limpio.to_lowercase()) {
            resultado.push(Opciones {
                id: next_id,
                label: limpio.to_string(),
            });
            next_id += 1;
            cambio = true;
        }
    }

    cambio.then_some(resultado)
}

#[cfg(test)]
#[path = "registro_tests.rs"]
mod tests;
