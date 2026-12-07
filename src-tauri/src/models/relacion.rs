use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
pub enum Cardinalidad {
    #[serde(rename = "1:1")]
    UnoAUno,
    #[serde(rename = "1:N")]
    UnoAMuchos,
    #[serde(rename = "N:1")]
    MuchosAUno,
    #[serde(rename = "N:M")]
    MuchosAMuchos,
}

impl_sql_enum!(Cardinalidad {
    UnoAUno => "1:1",
    UnoAMuchos => "1:N",
    MuchosAUno => "N:1",
    MuchosAMuchos => "N:M"
});

// --- Structs ---
#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct TipoRelacion {
    pub id: i32,
    pub nombre: String,
    pub categoria_origen_id: i32,
    pub categoria_destino_id: i32,
    pub cardinalidad: Cardinalidad,
    pub guardar_historial: bool,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct Relacion {
    pub id: i32,
    pub tipo_relacion_id: i32,
    pub origen_id: i32,
    pub destino_id: i32,
    pub fecha_hora_creacion: String,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
// --- Inputs ---
pub struct CrearTipoRelacionInput {
    pub nombre: String,
    pub categoria_origen_id: i32,
    pub categoria_destino_id: i32,
    pub cardinalidad: Cardinalidad,
    pub guardar_historial: bool,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct ActualizarTipoRelacionInput {
    pub id: i32,
    pub nombre: String,
    pub cardinalidad: Cardinalidad,
    pub guardar_historial: bool,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct FiltrarRelacionesInput {
    pub registro_id: Option<i32>, // Como origen o destino
    pub tipo_relacion_id: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, specta::Type)]
pub struct CrearRelacionInput {
    pub tipo_relacion_id: i32,
    pub origen_id: i32,
    pub destino_id: i32,
}

// --- Comandos ---
// obtener_tipos_relacion(categoria_id: Option<i32>) -> CmdResult<Vec<TipoRelacion>>
// crear_tipo_relacion(input: CrearTipoRelacionInput) -> CmdResult<i32>
// actualizar_tipo_relacion(input: ActualizarTipoRelacionInput) -> CmdResult<()>
// eliminar_tipo_relacion(id: i32) -> CmdResult<()>
//
// obtener_relaciones(input: FiltrarRelacionesInput) -> CmdResult<Vec<Relacion>>
// crear_relacion(input: CrearRelacionInput) -> CmdResult<Relacion> // Valida categorías + cardinalidad + abre Historial si guardar_historial=true
// eliminar_relacion(id: i32) -> CmdResult<()>                      // Borra de Relaciones + cierra fecha_hora_fin en Historial
