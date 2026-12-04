use serde::{Deserialize, Serialize};
use specta::Type;

// --- Enums ---

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
pub enum TipoCategoria {
    #[serde(rename = "P")]
    Participante,
    #[serde(rename = "C")]
    Componente,
}

impl_sql_enum!(TipoCategoria {
    Participante => "P",
    Componente => "C",
});

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
pub enum TipoInput {
    #[serde(rename = "T")]
    Texto,
    #[serde(rename = "A")]
    AreaTexto,
    #[serde(rename = "I")]
    Entero,
    #[serde(rename = "F")]
    Decimal,
    #[serde(rename = "C")]
    Moneda,
    #[serde(rename = "D")]
    Fecha,
    #[serde(rename = "H")]
    Hora,
    #[serde(rename = "S")]
    Select,
    #[serde(rename = "M")]
    MultiSelect,
    #[serde(rename = "B")]
    Booleano,
}

impl_sql_enum!(TipoInput {
    Texto => "T",
    AreaTexto => "A",
    Entero => "I",
    Decimal => "F",
    Moneda => "C",
    Fecha => "D",
    Hora => "H",
    Select => "S",
    MultiSelect => "M",
    Booleano => "B",
});

#[derive(Serialize, Deserialize, Debug, Clone, Type, PartialEq)]
pub struct Opciones {
    pub id: i32,
    pub label: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct OpcionInput {
    #[serde(default)]
    pub id: Option<i32>,
    pub label: String,
}

// --- Structs de BD (SELECT) ---

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct Categoria {
    pub id: i32,
    pub icono: String,
    pub nombre: String,
    pub tipo: TipoCategoria,
    pub registrar_fechas: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct CampoFormulario {
    pub id: i32,
    pub orden_tabla: i32,
    pub entidad_id: i32,
    pub nombre_campo: String,
    pub tipo_input: TipoInput,
    pub es_obligatorio: bool,
    pub valor_defecto: Option<String>,
    pub help_tool: Option<String>,
    pub descripcion: Option<String>,
    pub regexp_formato: Option<String>,
    pub opciones: Option<Vec<Opciones>>,
    pub auto_opciones: bool,
    pub unidades: Option<String>,
    pub currency: Option<String>,
    pub auto_date: bool,
    pub auto_time: bool,
}

// --- Inputs (Crear) ---

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct CrearCampoFormularioInput {
    pub nombre_campo: String,
    pub tipo_input: TipoInput,
    pub es_obligatorio: bool,
    pub valor_defecto: Option<String>,
    pub help_tool: Option<String>,
    pub descripcion: Option<String>,
    pub regexp_formato: Option<String>,
    pub opciones: Option<Vec<OpcionInput>>,
    pub auto_opciones: bool,
    pub unidades: Option<String>,
    pub currency: Option<String>,
    pub auto_date: bool,
    pub auto_time: bool,
    pub orden_tabla: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct CrearCategoriaInput {
    pub icono: String,
    pub nombre: String,
    pub tipo: TipoCategoria,
    pub registrar_fechas: bool,
    pub campos: Vec<CrearCampoFormularioInput>,
}

// --- Inputs (Actualizar) ---

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct ActualizarCampoFormularioInput {
    #[serde(default)]
    pub id: Option<i32>,
    pub nombre_campo: String,
    pub tipo_input: TipoInput,
    pub es_obligatorio: bool,
    pub valor_defecto: Option<String>,
    pub help_tool: Option<String>,
    pub descripcion: Option<String>,
    pub regexp_formato: Option<String>,
    /// `Some(id)` si el campo ya existe en BD; `None` si se acaba de agregar al editar.
    pub opciones: Option<Vec<OpcionInput>>,
    pub auto_opciones: bool,
    pub unidades: Option<String>,
    pub currency: Option<String>,
    pub auto_date: bool,
    pub auto_time: bool,
    pub orden_tabla: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct ActualizarCategoriaInput {
    pub id: i32,
    pub icono: String,
    pub nombre: String,
    pub tipo: TipoCategoria,
    pub registrar_fechas: bool,
    pub campos: Vec<ActualizarCampoFormularioInput>,
}
