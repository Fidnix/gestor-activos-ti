use crate::error::{AppError, CmdResult};
use crate::models::categoria::{
    ActualizarCampoFormularioInput, ActualizarCategoriaInput, CampoFormulario,
    CrearCampoFormularioInput, CrearCategoriaInput, OpcionInput, Opciones, TipoCategoria,
    TipoInput,
};
use crate::utils::texto;
use chrono::{NaiveDate, NaiveTime};
use regex::Regex;
use std::collections::{HashMap, HashSet};

/// Quita opciones vacías o con label repetido, y asigna IDs nuevos a las que llegan con `None`.
pub fn limpiar_opciones(raw: Option<Vec<OpcionInput>>) -> Vec<Opciones> {
    let items = raw.unwrap_or_default();

    // Buscamos el ID más alto ya existente para asignar max_id + 1 a las nuevas
    let mut siguiente_id = items
        .iter()
        .filter_map(|o| o.id)
        .filter(|&id| id > 0)
        .max()
        .unwrap_or(0);

    let mut labels_vistos = HashSet::new();
    let mut ids_usados = HashSet::new();
    let mut limpias = Vec::new();

    for opt in items {
        let label = opt.label.trim().to_string();
        if label.is_empty() {
            continue;
        }
        // Evita duplicados por mayúsculas/minúsculas (ej. "Lenovo" y "lenovo")
        if !labels_vistos.insert(label.to_lowercase()) {
            continue;
        }

        let id = match opt.id {
            Some(existente) if existente > 0 && ids_usados.insert(existente) => existente,
            _ => {
                siguiente_id += 1;
                ids_usados.insert(siguiente_id);
                siguiente_id
            }
        };

        limpias.push(Opciones { id, label });
    }

    limpias
}

// ==========================================
// DOMINIO VALIDADO Y REGLAS POR TIPO
// ==========================================

/// Resultado de evaluar un texto contra un campo Select / MultiSelect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvaluacionOpcion {
    /// Coincidió con una opción ya existente (devuelve su label canónico, ej. "Lenovo").
    Existente(String),
    /// No existía, pero `auto_opciones = true` permite crearla al guardar el registro.
    Nueva(String),
}

#[derive(Debug, Clone)]
pub enum ConfigCampo {
    Texto {
        regexp: Option<String>,
    },
    AreaTexto,
    Entero {
        unidades: Option<String>,
    },
    Decimal {
        unidades: Option<String>,
    },
    Moneda {
        currency: Option<String>,
    },
    Fecha {
        auto_date: bool,
    },
    Hora {
        auto_time: bool,
    },
    Select {
        opciones: Vec<Opciones>,
        auto_opciones: bool,
    },
    MultiSelect {
        opciones: Vec<Opciones>,
        auto_opciones: bool,
    },
    Booleano,
}

impl ConfigCampo {
    pub fn tipo_input(&self) -> TipoInput {
        match self {
            Self::Texto { .. } => TipoInput::Texto,
            Self::AreaTexto => TipoInput::AreaTexto,
            Self::Entero { .. } => TipoInput::Entero,
            Self::Decimal { .. } => TipoInput::Decimal,
            Self::Moneda { .. } => TipoInput::Moneda,
            Self::Fecha { .. } => TipoInput::Fecha,
            Self::Hora { .. } => TipoInput::Hora,
            Self::Select { .. } => TipoInput::Select,
            Self::MultiSelect { .. } => TipoInput::MultiSelect,
            Self::Booleano => TipoInput::Booleano,
        }
    }

    /// Define qué cambios de tipo son seguros cuando la categoría ya tiene registros.
    pub fn es_compatible_con(&self, nuevo: &Self) -> bool {
        use TipoInput::*;
        match (self.tipo_input(), nuevo.tipo_input()) {
            (a, b) if a == b => true,
            (Texto, AreaTexto) | (AreaTexto, Texto) => true,
            (Entero, Decimal) | (Entero, Moneda) => true,
            (Select, Texto) | (Select, AreaTexto) => true,
            _ => false,
        }
    }

    /// Evalúa una opción individual respetando siempre la lista existente antes de `auto_opciones`.
    pub fn evaluar_opcion(
        opciones: &[Opciones],
        auto_opciones: bool,
        valor: &str,
    ) -> Result<EvaluacionOpcion, String> {
        let val = valor.trim();

        if let Some(encontrada) = opciones
            .iter()
            .find(|o| texto::igual_sin_mayusculas(&o.label, val))
        {
            return Ok(EvaluacionOpcion::Existente(encontrada.label.clone()));
        }

        if auto_opciones {
            Ok(EvaluacionOpcion::Nueva(val.to_string()))
        } else {
            Err(format!(
                "'{}' no está dentro de las opciones permitidas.",
                val
            ))
        }
    }

    /// Valida un valor en formato texto (sirve para `valor_defecto` y celdas CSV).
    pub fn validar_valor_texto(&self, valor: &str) -> Result<(), String> {
        let val = valor.trim();
        if val.is_empty() {
            return Ok(());
        }

        match self {
            Self::Texto { regexp } => {
                if let Some(patron) = regexp {
                    let re = Regex::new(patron)
                        .map_err(|_| "Expresión regular inválida.".to_string())?;
                    if !re.is_match(val) {
                        return Err(format!("'{}' no cumple el formato '{}'.", val, patron));
                    }
                }
                Ok(())
            }
            Self::AreaTexto => Ok(()),
            Self::Entero { .. } => val
                .parse::<i32>()
                .map(|_| ())
                .map_err(|_| format!("'{}' no es un número entero válido.", val)),
            Self::Decimal { .. } | Self::Moneda { .. } => {
                let normalizado = val.replace(',', ".");
                match normalizado.parse::<f64>() {
                    Ok(n) if n.is_finite() => Ok(()),
                    _ => Err(format!("'{}' no es un número decimal válido.", val)),
                }
            }
            Self::Fecha { .. } => NaiveDate::parse_from_str(val, "%Y-%m-%d")
                .map(|_| ())
                .map_err(|_| format!("'{}' debe tener formato de fecha YYYY-MM-DD.", val)),
            Self::Hora { .. } => NaiveTime::parse_from_str(val, "%H:%M")
                .or_else(|_| NaiveTime::parse_from_str(val, "%H:%M:%S"))
                .map(|_| ())
                .map_err(|_| format!("'{}' debe tener formato de hora HH:MM.", val)),
            Self::Select {
                opciones,
                auto_opciones,
            } => Self::evaluar_opcion(opciones, *auto_opciones, val).map(|_| ()),
            Self::MultiSelect {
                opciones,
                auto_opciones,
            } => {
                let items: Vec<String> = if val.starts_with('[') {
                    serde_json::from_str(val)
                        .map_err(|_| "Formato de lista JSON inválido.".to_string())?
                } else {
                    val.split([',', ';'])
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                };

                for item in items {
                    Self::evaluar_opcion(opciones, *auto_opciones, &item)?;
                }
                Ok(())
            }
            Self::Booleano => match val.to_lowercase().as_str() {
                "true" | "false" | "1" | "0" | "si" | "sí" | "no" => Ok(()),
                _ => Err(format!("'{}' no es un valor booleano válido.", val)),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct CampoValidado {
    pub id: Option<i32>,
    pub orden_tabla: i32,
    pub nombre_campo: String,
    pub es_obligatorio: bool,
    pub valor_defecto: Option<String>,
    pub help_tool: Option<String>,
    pub descripcion: Option<String>,
    pub config: ConfigCampo,
}

#[derive(Debug, Clone)]
pub struct CategoriaValidada {
    pub id: Option<i32>,
    pub icono: String,
    pub nombre: String,
    pub slug_vista: String,
    pub tipo: TipoCategoria,
    pub registrar_fechas: bool,
    pub campos: Vec<CampoValidado>,
}

// ==========================================
// CONSTRUCCIÓN Y TRY_FROM (PUERTA DE ENTRADA)
// ==========================================

struct CampoRaw {
    id: Option<i32>,
    orden_tabla: i32,
    nombre_campo: String,
    tipo_input: TipoInput,
    es_obligatorio: bool,
    valor_defecto: Option<String>,
    help_tool: Option<String>,
    descripcion: Option<String>,
    regexp_formato: Option<String>,
    opciones: Option<Vec<OpcionInput>>,
    auto_opciones: bool,
    unidades: Option<String>,
    currency: Option<String>,
    auto_date: bool,
    auto_time: bool,
}

impl CampoValidado {
    fn construir(raw: CampoRaw) -> CmdResult<Self> {
        let nombre_campo = raw.nombre_campo.trim().to_string();
        if nombre_campo.is_empty() {
            return Err(AppError::Validation(
                "El nombre del campo no puede estar vacío.".into(),
            ));
        }

        let config = match raw.tipo_input {
            TipoInput::Texto => {
                let regexp = texto::limpiar_opt(raw.regexp_formato);
                if let Some(ref patron) = regexp {
                    Regex::new(patron).map_err(|_| {
                        AppError::Validation(format!(
                            "Expresión regular inválida en '{}'.",
                            nombre_campo
                        ))
                    })?;
                }
                ConfigCampo::Texto { regexp }
            }
            TipoInput::AreaTexto => ConfigCampo::AreaTexto,
            TipoInput::Entero => ConfigCampo::Entero {
                unidades: texto::limpiar_opt(raw.unidades),
            },
            TipoInput::Decimal => ConfigCampo::Decimal {
                unidades: texto::limpiar_opt(raw.unidades),
            },
            TipoInput::Moneda => {
                let currency = texto::limpiar_opt(raw.currency).map(|c| c.to_uppercase());
                if let Some(ref c) = currency
                    && (c.len() != 3 || !c.chars().all(|ch| ch.is_ascii_alphabetic()))
                {
                    return Err(AppError::Validation(format!(
                        "La moneda de '{}' debe tener 3 letras (ej. PEN, USD).",
                        nombre_campo
                    )));
                }
                ConfigCampo::Moneda { currency }
            }
            TipoInput::Fecha => ConfigCampo::Fecha {
                auto_date: raw.auto_date,
            },
            TipoInput::Hora => ConfigCampo::Hora {
                auto_time: raw.auto_time,
            },
            TipoInput::Select | TipoInput::MultiSelect => {
                let opciones = limpiar_opciones(raw.opciones);
                if opciones.is_empty() && !raw.auto_opciones {
                    return Err(AppError::Validation(format!(
                        "'{}' requiere al menos una opción o tener 'auto_opciones' activo.",
                        nombre_campo
                    )));
                }
                if raw.tipo_input == TipoInput::Select {
                    ConfigCampo::Select {
                        opciones,
                        auto_opciones: raw.auto_opciones,
                    }
                } else {
                    ConfigCampo::MultiSelect {
                        opciones,
                        auto_opciones: raw.auto_opciones,
                    }
                }
            }
            TipoInput::Booleano => ConfigCampo::Booleano,
        };

        let valor_defecto = texto::limpiar_opt(raw.valor_defecto);
        if valor_defecto.is_some()
            && matches!(config, ConfigCampo::Fecha { .. } | ConfigCampo::Hora { .. })
        {
            return Err(AppError::Validation(format!(
                "El campo '{}' no admite valor por defecto manual; usa 'auto_date' o 'auto_time'.",
                nombre_campo
            )));
        }
        if let Some(ref def) = valor_defecto {
            config.validar_valor_texto(def).map_err(|msg| {
                AppError::Validation(format!(
                    "Valor por defecto inválido en '{}': {}",
                    nombre_campo, msg
                ))
            })?;
        }

        Ok(Self {
            id: raw.id,
            orden_tabla: raw.orden_tabla,
            nombre_campo,
            es_obligatorio: raw.es_obligatorio,
            valor_defecto,
            help_tool: texto::limpiar_opt(raw.help_tool),
            descripcion: texto::limpiar_opt(raw.descripcion),
            config,
        })
    }
}

impl TryFrom<CrearCampoFormularioInput> for CampoValidado {
    type Error = AppError;

    fn try_from(input: CrearCampoFormularioInput) -> CmdResult<Self> {
        Self::construir(CampoRaw {
            id: None,
            orden_tabla: input.orden_tabla,
            nombre_campo: input.nombre_campo,
            tipo_input: input.tipo_input,
            es_obligatorio: input.es_obligatorio,
            valor_defecto: input.valor_defecto,
            help_tool: input.help_tool,
            descripcion: input.descripcion,
            regexp_formato: input.regexp_formato,
            opciones: input.opciones,
            auto_opciones: input.auto_opciones,
            unidades: input.unidades,
            currency: input.currency,
            auto_date: input.auto_date,
            auto_time: input.auto_time,
        })
    }
}

impl TryFrom<ActualizarCampoFormularioInput> for CampoValidado {
    type Error = AppError;

    fn try_from(input: ActualizarCampoFormularioInput) -> CmdResult<Self> {
        Self::construir(CampoRaw {
            id: input.id,
            orden_tabla: input.orden_tabla,
            nombre_campo: input.nombre_campo,
            tipo_input: input.tipo_input,
            es_obligatorio: input.es_obligatorio,
            valor_defecto: input.valor_defecto,
            help_tool: input.help_tool,
            descripcion: input.descripcion,
            regexp_formato: input.regexp_formato,
            opciones: input.opciones,
            auto_opciones: input.auto_opciones,
            unidades: input.unidades,
            currency: input.currency,
            auto_date: input.auto_date,
            auto_time: input.auto_time,
        })
    }
}

impl TryFrom<CampoFormulario> for CampoValidado {
    type Error = AppError;

    fn try_from(input: CampoFormulario) -> CmdResult<Self> {
        let opciones = input.opciones.map(|lista| {
            lista
                .into_iter()
                .map(|o| OpcionInput {
                    id: Some(o.id),
                    label: o.label,
                })
                .collect()
        });

        Self::construir(CampoRaw {
            id: Some(input.id),
            orden_tabla: input.orden_tabla,
            nombre_campo: input.nombre_campo,
            tipo_input: input.tipo_input,
            es_obligatorio: input.es_obligatorio,
            valor_defecto: input.valor_defecto,
            help_tool: input.help_tool,
            descripcion: input.descripcion,
            regexp_formato: input.regexp_formato,
            opciones,
            auto_opciones: input.auto_opciones,
            unidades: input.unidades,
            currency: input.currency,
            auto_date: input.auto_date,
            auto_time: input.auto_time,
        })
    }
}

impl CategoriaValidada {
    fn construir(
        id: Option<i32>,
        icono: String,
        nombre: String,
        tipo: TipoCategoria,
        registrar_fechas: bool,
        mut campos: Vec<CampoValidado>,
    ) -> CmdResult<Self> {
        let nombre = nombre.trim().to_string();
        if nombre.is_empty() {
            return Err(AppError::Validation(
                "El nombre de la categoría es obligatorio.".into(),
            ));
        }

        let icono = texto::limpiar_opt(Some(icono)).unwrap_or_else(|| "folder".into());
        let slug_vista = texto::slugify_identificador(&nombre, "v_");

        let mut slugs_usados = HashSet::new();
        slugs_usados.insert("id".to_string());
        if registrar_fechas {
            slugs_usados.insert("fecha_hora_creacion".to_string());
            slugs_usados.insert("fecha_hora_actualizacion".to_string());
        }

        for (i, campo) in campos.iter_mut().enumerate() {
            campo.orden_tabla = (i + 1) as i32;

            let slug_col = texto::slugify_identificador(&campo.nombre_campo, "");
            if !slugs_usados.insert(slug_col) {
                return Err(AppError::Validation(format!(
                    "El campo '{}' está duplicado o choca con una columna reservada.",
                    campo.nombre_campo
                )));
            }
        }

        Ok(Self {
            id,
            icono,
            nombre,
            slug_vista,
            tipo,
            registrar_fechas,
            campos,
        })
    }
}

impl TryFrom<CrearCategoriaInput> for CategoriaValidada {
    type Error = AppError;

    fn try_from(input: CrearCategoriaInput) -> CmdResult<Self> {
        let campos = input
            .campos
            .into_iter()
            .map(CampoValidado::try_from)
            .collect::<CmdResult<Vec<_>>>()?;

        Self::construir(
            None,
            input.icono,
            input.nombre,
            input.tipo,
            input.registrar_fechas,
            campos,
        )
    }
}

impl TryFrom<ActualizarCategoriaInput> for CategoriaValidada {
    type Error = AppError;

    fn try_from(input: ActualizarCategoriaInput) -> CmdResult<Self> {
        let campos = input
            .campos
            .into_iter()
            .map(CampoValidado::try_from)
            .collect::<CmdResult<Vec<_>>>()?;

        Self::construir(
            Some(input.id),
            input.icono,
            input.nombre,
            input.tipo,
            input.registrar_fechas,
            campos,
        )
    }
}

// ==========================================
// PLAN DE MIGRACIÓN AL ACTUALIZAR (PURO, SIN SQL)
// ==========================================

#[derive(Debug, Clone)]
pub struct CampoEliminado {
    pub id: i32,
    pub nombre_campo: String,
}

#[derive(Debug, Clone)]
pub struct RenombreCampo {
    pub de: String,
    pub a: String,
}

#[derive(Debug, Clone)]
pub struct RenombreOpcion {
    /// Usa el nombre NUEVO del campo (se ejecuta después de `campos_a_renombrar`).
    pub nombre_campo: String,
    pub es_multiselect: bool,
    pub de: String,
    pub a: String,
}

#[derive(Debug, Clone)]
pub struct EliminacionOpcion {
    /// Usa el nombre VIEJO del campo (se verifica en BD antes de mutar `Registros`).
    pub nombre_campo: String,
    pub es_multiselect: bool,
    pub valor: String,
}

#[derive(Debug, Default)]
pub struct PlanActualizacionCategoria {
    pub campos_a_eliminar: Vec<CampoEliminado>,
    pub campos_a_renombrar: Vec<RenombreCampo>,
    pub opciones_a_renombrar: Vec<RenombreOpcion>,
    pub opciones_a_eliminar: Vec<EliminacionOpcion>,
    /// Campos que pasaron de opcional -> obligatorio sin valor por defecto/automático:
    /// SQL debe verificar que ningún registro existente los tenga vacíos o NULL.
    pub campos_a_verificar_no_nulos: Vec<String>,
}

/// Indica si el campo puede autocompletarse en registros existentes o nuevos.
fn tiene_valor_automatico(campo: &CampoValidado) -> bool {
    campo.valor_defecto.is_some()
        || matches!(
            campo.config,
            ConfigCampo::Fecha { auto_date: true } | ConfigCampo::Hora { auto_time: true }
        )
}

/// Detecta ciclos o cadenas de renombre (ej. "A" -> "B" y "B" -> "A" o "B" -> "C")
/// sin dar falso positivo si solo cambias mayúsculas en el mismo elemento ("lenovo" -> "Lenovo").
fn hay_cruce_renombres(pares: &[(&str, &str)]) -> bool {
    pares.iter().enumerate().any(|(i, (_, destino))| {
        pares
            .iter()
            .enumerate()
            .any(|(j, (origen, _))| i != j && texto::igual_sin_mayusculas(*destino, *origen))
    })
}

/// Compara los campos actuales en BD contra los nuevos y devuelve qué debe validarse/migrar en `Registros`.
pub fn planificar_actualizacion(
    campos_actuales: &[CampoValidado],
    campos_nuevos: &[CampoValidado],
    tiene_registros: bool,
) -> CmdResult<PlanActualizacionCategoria> {
    let mut plan = PlanActualizacionCategoria::default();

    let actuales_por_id: HashMap<i32, &CampoValidado> = campos_actuales
        .iter()
        .filter_map(|c| c.id.map(|id| (id, c)))
        .collect();

    // 1. Validar que los IDs recibidos no estén duplicados y pertenezcan a esta categoría
    let mut nuevos_ids = HashSet::new();
    for campo in campos_nuevos {
        if let Some(id) = campo.id {
            if !nuevos_ids.insert(id) {
                return Err(AppError::Validation(format!(
                    "El campo con ID {} está duplicado en la actualización.",
                    id
                )));
            }
            if !actuales_por_id.contains_key(&id) {
                return Err(AppError::Validation(format!(
                    "El campo '{}' tiene un ID ({}) que no pertenece a esta categoría.",
                    campo.nombre_campo, id
                )));
            }
        }
    }

    // 2. Campos que existían en BD y fueron quitados del formulario
    for campo_viejo in campos_actuales {
        if let Some(id) = campo_viejo.id
            && !nuevos_ids.contains(&id)
        {
            plan.campos_a_eliminar.push(CampoEliminado {
                id,
                nombre_campo: campo_viejo.nombre_campo.clone(),
            });
        }
    }

    // 3. Evaluar campos nuevos (`id: None`) y existentes (`id: Some`)
    for campo_nuevo in campos_nuevos {
        // Caso A: Campo nuevo agregado en la actualización
        let Some(id_campo) = campo_nuevo.id else {
            if tiene_registros && campo_nuevo.es_obligatorio && !tiene_valor_automatico(campo_nuevo)
            {
                return Err(AppError::Validation(format!(
                    "El nuevo campo obligatorio '{}' requiere un valor por defecto, 'auto_date' o 'auto_time' porque ya existen registros.",
                    campo_nuevo.nombre_campo
                )));
            }
            continue;
        };

        // Caso B: Campo existente (garantizado presente en `actuales_por_id` por el paso 1)
        let campo_viejo = actuales_por_id[&id_campo];

        // B.1 Compatibilidad de tipo si ya hay registros
        if tiene_registros && !campo_viejo.config.es_compatible_con(&campo_nuevo.config) {
            return Err(AppError::Validation(format!(
                "No puedes cambiar '{}' de {:?} a {:?} porque la categoría ya tiene registros.",
                campo_nuevo.nombre_campo,
                campo_viejo.config.tipo_input(),
                campo_nuevo.config.tipo_input()
            )));
        }

        // B.2 Cambio de opcional (false) -> obligatorio (true) sin valor por defecto/automático
        if tiene_registros
            && !campo_viejo.es_obligatorio
            && campo_nuevo.es_obligatorio
            && !tiene_valor_automatico(campo_nuevo)
        {
            plan.campos_a_verificar_no_nulos
                .push(campo_viejo.nombre_campo.clone());
        }

        // B.3 Renombre del campo (se migrará la llave en `Registros.json_values`)
        if campo_viejo.nombre_campo != campo_nuevo.nombre_campo {
            plan.campos_a_renombrar.push(RenombreCampo {
                de: campo_viejo.nombre_campo.clone(),
                a: campo_nuevo.nombre_campo.clone(),
            });
        }

        // B.4 Diff de opciones para Select / MultiSelect
        let (opts_viejas, opts_nuevas, es_multi) = match (&campo_viejo.config, &campo_nuevo.config)
        {
            (ConfigCampo::Select { opciones: v, .. }, ConfigCampo::Select { opciones: n, .. }) => {
                (v, n, false)
            }
            (
                ConfigCampo::MultiSelect { opciones: v, .. },
                ConfigCampo::MultiSelect { opciones: n, .. },
            ) => (v, n, true),
            _ => continue,
        };

        let mapa_nuevas: HashMap<i32, &str> = opts_nuevas
            .iter()
            .map(|o| (o.id, o.label.as_str()))
            .collect();

        let mut renombres_campo_actual = Vec::new();

        for vieja in opts_viejas {
            match mapa_nuevas.get(&vieja.id) {
                Some(&nuevo_label) if nuevo_label != vieja.label => {
                    renombres_campo_actual.push(RenombreOpcion {
                        nombre_campo: campo_nuevo.nombre_campo.clone(),
                        es_multiselect: es_multi,
                        de: vieja.label.clone(),
                        a: nuevo_label.to_string(),
                    });
                }
                None => {
                    plan.opciones_a_eliminar.push(EliminacionOpcion {
                        nombre_campo: campo_viejo.nombre_campo.clone(),
                        es_multiselect: es_multi,
                        valor: vieja.label.clone(),
                    });
                }
                _ => {}
            }
        }

        // Verificar cruces entre opciones renombradas del mismo campo
        let pares_opts: Vec<(&str, &str)> = renombres_campo_actual
            .iter()
            .map(|r| (r.de.as_str(), r.a.as_str()))
            .collect();
        if hay_cruce_renombres(&pares_opts) {
            return Err(AppError::Validation(format!(
                "No puedes intercambiar o encadenar nombres de opciones en '{}' en un mismo guardado. Hazlo en dos pasos.",
                campo_nuevo.nombre_campo
            )));
        }

        plan.opciones_a_renombrar.extend(renombres_campo_actual);
    }

    // 4. Verificar cruces entre campos renombrados
    let pares_campos: Vec<(&str, &str)> = plan
        .campos_a_renombrar
        .iter()
        .map(|r| (r.de.as_str(), r.a.as_str()))
        .collect();
    if hay_cruce_renombres(&pares_campos) {
        return Err(AppError::Validation(
            "No puedes intercambiar o encadenar nombres de campos en un mismo guardado. Hazlo en dos pasos.".into(),
        ));
    }

    Ok(plan)
}

#[cfg(test)]
#[path = "categoria_tests.rs"]
mod tests;
