use super::*;
use crate::{
    db::abrir_conexion_memoria,
    models::categoria::{ActualizarCampoFormularioInput, CrearCampoFormularioInput, OpcionInput},
};

// ==========================================
// HELPERS DE BD EN MEMORIA
// ==========================================

fn vista_existe(conn: &Connection, nombre: &str) -> bool {
    let count: i32 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'view' AND name = ?1",
            params![nombre],
            |r| r.get(0),
        )
        .unwrap();
    count > 0
}

fn insertar_registro_raw(conn: &Connection, cat_id: i32, json_values: &str) -> i32 {
    conn.execute(
        "INSERT INTO Registros (categoria_id, json_values) VALUES (?1, ?2)",
        params![cat_id, json_values],
    )
    .unwrap();
    conn.last_insert_rowid() as i32
}

fn campo_crear(nombre: &str, tipo: TipoInput) -> CrearCampoFormularioInput {
    CrearCampoFormularioInput {
        nombre_campo: nombre.into(),
        tipo_input: tipo,
        es_obligatorio: false,
        valor_defecto: None,
        help_tool: None,
        descripcion: None,
        regexp_formato: None,
        opciones: None,
        auto_opciones: false,
        unidades: None,
        currency: None,
        auto_date: false,
        auto_time: false,
        orden_tabla: 1,
    }
}

fn campo_actualizar(
    id: Option<i32>,
    nombre: &str,
    tipo: TipoInput,
) -> ActualizarCampoFormularioInput {
    ActualizarCampoFormularioInput {
        id,
        nombre_campo: nombre.into(),
        tipo_input: tipo,
        es_obligatorio: false,
        valor_defecto: None,
        help_tool: None,
        descripcion: None,
        regexp_formato: None,
        opciones: None,
        auto_opciones: false,
        unidades: None,
        currency: None,
        auto_date: false,
        auto_time: false,
        orden_tabla: 1,
    }
}

// ==========================================
// TESTS DE INTEGRACIÓN (SQLITE REAL)
// ==========================================

#[test]
fn crear_categoria_genera_campos_y_vista_funcional() {
    let mut conn = abrir_conexion_memoria();

    let cat_id = crear_categoria_core(
        &mut conn,
        CrearCategoriaInput {
            icono: "laptop".into(),
            nombre: "Laptops".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![campo_crear("Número de Serie", TipoInput::Texto)],
        },
    )
    .unwrap();

    assert!(vista_existe(&conn, "v_laptops"));

    insertar_registro_raw(&conn, cat_id, r#"{"Número de Serie": "SN-001"}"#);

    let serie: String = conn
        .query_row("SELECT numero_de_serie FROM v_laptops LIMIT 1", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(serie, "SN-001");
}

#[test]
fn actualizar_renombra_campo_y_opcion_select_en_registros_y_vista() {
    let mut conn = abrir_conexion_memoria();

    let mut marca = campo_crear("Marca", TipoInput::Select);
    marca.opciones = Some(vec![OpcionInput {
        id: None,
        label: "Lenvo".into(),
    }]);

    let cat_id = crear_categoria_core(
        &mut conn,
        CrearCategoriaInput {
            icono: "laptop".into(),
            nombre: "Laptops".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![marca],
        },
    )
    .unwrap();

    let reg_id = insertar_registro_raw(&conn, cat_id, r#"{"Marca": "Lenvo"}"#);
    let campo_id = obtener_campos_tx(&conn, cat_id).unwrap()[0].id;

    // Renombrar campo "Marca" -> "Fabricante" y opción id 1 ("Lenvo" -> "Lenovo")
    let mut fabricante = campo_actualizar(Some(campo_id), "Fabricante", TipoInput::Select);
    fabricante.opciones = Some(vec![OpcionInput {
        id: Some(1),
        label: "Lenovo".into(),
    }]);

    actualizar_categoria_core(
        &mut conn,
        ActualizarCategoriaInput {
            id: cat_id,
            icono: "laptop".into(),
            nombre: "Laptops".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![fabricante],
        },
    )
    .unwrap();

    // 1. La llave vieja desapareció y la nueva tiene el texto corregido
    let json_raw: String = conn
        .query_row(
            "SELECT json_values FROM Registros WHERE id = ?1",
            params![reg_id],
            |r| r.get(0),
        )
        .unwrap();
    let val: serde_json::Value = serde_json::from_str(&json_raw).unwrap();
    assert!(val.get("Marca").is_none());
    assert_eq!(val["Fabricante"], "Lenovo");

    // 2. La vista ya expone la columna nueva
    let fab_vista: String = conn
        .query_row(
            "SELECT fabricante FROM v_laptops WHERE id = ?1",
            params![reg_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(fab_vista, "Lenovo");
}

#[test]
fn actualizar_renombra_opcion_multiselect_sin_perder_otras_selecciones() {
    let mut conn = abrir_conexion_memoria();

    let mut puertos = campo_crear("Puertos", TipoInput::MultiSelect);
    puertos.opciones = Some(vec![
        OpcionInput {
            id: None,
            label: "USBC".into(),
        },
        OpcionInput {
            id: None,
            label: "HDMI".into(),
        },
    ]);

    let cat_id = crear_categoria_core(
        &mut conn,
        CrearCategoriaInput {
            icono: "laptop".into(),
            nombre: "Laptops".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![puertos],
        },
    )
    .unwrap();

    let reg_id = insertar_registro_raw(&conn, cat_id, r#"{"Puertos": ["USBC", "HDMI"]}"#);
    let campo_id = obtener_campos_tx(&conn, cat_id).unwrap()[0].id;

    let mut puertos_edit = campo_actualizar(Some(campo_id), "Puertos", TipoInput::MultiSelect);
    puertos_edit.opciones = Some(vec![
        OpcionInput {
            id: Some(1),
            label: "USB-C".into(),
        },
        OpcionInput {
            id: Some(2),
            label: "HDMI".into(),
        },
    ]);

    actualizar_categoria_core(
        &mut conn,
        ActualizarCategoriaInput {
            id: cat_id,
            icono: "laptop".into(),
            nombre: "Laptops".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![puertos_edit],
        },
    )
    .unwrap();

    let json_raw: String = conn
        .query_row(
            "SELECT json_values FROM Registros WHERE id = ?1",
            params![reg_id],
            |r| r.get(0),
        )
        .unwrap();
    let val: serde_json::Value = serde_json::from_str(&json_raw).unwrap();
    assert_eq!(val["Puertos"], serde_json::json!(["USB-C", "HDMI"]));
}

#[test]
fn actualizar_bloquea_eliminar_opcion_en_uso_en_select_y_multiselect() {
    let mut conn = abrir_conexion_memoria();

    let mut estado = campo_crear("Estado", TipoInput::Select);
    estado.opciones = Some(vec![
        OpcionInput {
            id: None,
            label: "Activa".into(),
        },
        OpcionInput {
            id: None,
            label: "Baja".into(),
        },
    ]);
    let mut tags = campo_crear("Tags", TipoInput::MultiSelect);
    tags.opciones = Some(vec![
        OpcionInput {
            id: None,
            label: "VIP".into(),
        },
        OpcionInput {
            id: None,
            label: "Stock".into(),
        },
    ]);

    let cat_id = crear_categoria_core(
        &mut conn,
        CrearCategoriaInput {
            icono: "box".into(),
            nombre: "Equipos".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![estado, tags],
        },
    )
    .unwrap();

    insertar_registro_raw(&conn, cat_id, r#"{"Estado": "Activa", "Tags": ["VIP"]}"#);
    let campos_bd = obtener_campos_tx(&conn, cat_id).unwrap();

    // Intentar borrar "Activa" (en uso en Select)
    let mut estado_sin_activa =
        campo_actualizar(Some(campos_bd[0].id), "Estado", TipoInput::Select);
    estado_sin_activa.opciones = Some(vec![OpcionInput {
        id: Some(2),
        label: "Baja".into(),
    }]);
    let mut tags_igual = campo_actualizar(Some(campos_bd[1].id), "Tags", TipoInput::MultiSelect);
    tags_igual.opciones = Some(vec![
        OpcionInput {
            id: Some(1),
            label: "VIP".into(),
        },
        OpcionInput {
            id: Some(2),
            label: "Stock".into(),
        },
    ]);

    let err_select = actualizar_categoria_core(
        &mut conn,
        ActualizarCategoriaInput {
            id: cat_id,
            icono: "box".into(),
            nombre: "Equipos".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![estado_sin_activa, tags_igual],
        },
    );
    assert!(matches!(err_select, Err(AppError::Validation(_))));

    // Intentar borrar "VIP" (en uso en MultiSelect)
    let mut estado_igual = campo_actualizar(Some(campos_bd[0].id), "Estado", TipoInput::Select);
    estado_igual.opciones = Some(vec![
        OpcionInput {
            id: Some(1),
            label: "Activa".into(),
        },
        OpcionInput {
            id: Some(2),
            label: "Baja".into(),
        },
    ]);
    let mut tags_sin_vip = campo_actualizar(Some(campos_bd[1].id), "Tags", TipoInput::MultiSelect);
    tags_sin_vip.opciones = Some(vec![OpcionInput {
        id: Some(2),
        label: "Stock".into(),
    }]);

    let err_multi = actualizar_categoria_core(
        &mut conn,
        ActualizarCategoriaInput {
            id: cat_id,
            icono: "box".into(),
            nombre: "Equipos".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![estado_igual, tags_sin_vip],
        },
    );
    assert!(matches!(err_multi, Err(AppError::Validation(_))));
}

#[test]
fn actualizar_bloquea_pasar_a_obligatorio_si_hay_registros_vacios() {
    let mut conn = abrir_conexion_memoria();

    let cat_id = crear_categoria_core(
        &mut conn,
        CrearCategoriaInput {
            icono: "box".into(),
            nombre: "Equipos".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![campo_crear("Notas", TipoInput::Texto)],
        },
    )
    .unwrap();

    // Registro con el campo vacío
    insertar_registro_raw(&conn, cat_id, r#"{"Notas": "   "}"#);
    let campo_id = obtener_campos_tx(&conn, cat_id).unwrap()[0].id;

    let mut notas_req = campo_actualizar(Some(campo_id), "Notas", TipoInput::Texto);
    notas_req.es_obligatorio = true;

    let res = actualizar_categoria_core(
        &mut conn,
        ActualizarCategoriaInput {
            id: cat_id,
            icono: "box".into(),
            nombre: "Equipos".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![notas_req],
        },
    );
    assert!(matches!(res, Err(AppError::Validation(_))));
}

#[test]
fn actualizar_elimina_campo_limpia_json_y_renombra_vista() {
    let mut conn = abrir_conexion_memoria();

    let cat_id = crear_categoria_core(
        &mut conn,
        CrearCategoriaInput {
            icono: "laptop".into(),
            nombre: "Laptops".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![
                campo_crear("Serie", TipoInput::Texto),
                campo_crear("Obsoleto", TipoInput::Texto),
            ],
        },
    )
    .unwrap();

    let reg_id = insertar_registro_raw(&conn, cat_id, r#"{"Serie": "S1", "Obsoleto": "viejo"}"#);
    let serie_id = obtener_campos_tx(&conn, cat_id).unwrap()[0].id;

    // Quitamos "Obsoleto" y renombramos categoría "Laptops" -> "Portátiles"
    actualizar_categoria_core(
        &mut conn,
        ActualizarCategoriaInput {
            id: cat_id,
            icono: "laptop".into(),
            nombre: "Portátiles".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![campo_actualizar(Some(serie_id), "Serie", TipoInput::Texto)],
        },
    )
    .unwrap();

    // La llave "Obsoleto" se limpió del JSON
    let json_raw: String = conn
        .query_row(
            "SELECT json_values FROM Registros WHERE id = ?1",
            params![reg_id],
            |r| r.get(0),
        )
        .unwrap();
    let val: serde_json::Value = serde_json::from_str(&json_raw).unwrap();
    assert!(val.get("Obsoleto").is_none());
    assert_eq!(val["Serie"], "S1");

    // La vista vieja desapareció y existe la nueva
    assert!(!vista_existe(&conn, "v_laptops"));
    assert!(vista_existe(&conn, "v_portatiles"));
}

#[test]
fn test_eliminar_categoria_respeta_fk_y_borra_vista_cuando_esta_vacia() {
    let mut conn = abrir_conexion_memoria();

    let cat_id = crear_categoria_core(
        &mut conn,
        CrearCategoriaInput {
            icono: "box".into(),
            nombre: "Monitores".into(),
            tipo: TipoCategoria::Componente,
            registrar_fechas: false,
            campos: vec![campo_crear("Pulgadas", TipoInput::Entero)],
        },
    )
    .unwrap();

    let reg_id = insertar_registro_raw(&conn, cat_id, r#"{"Pulgadas": 27}"#);

    // Con registro asociado -> ON DELETE RESTRICT bloquea
    let res_bloqueado = eliminar_categoria_core(&mut conn, cat_id);
    assert!(matches!(res_bloqueado, Err(AppError::Validation(_))));
    assert!(vista_existe(&conn, "v_monitores"));

    // Al borrar el registro, ahora sí permite eliminar categoría y su vista
    conn.execute("DELETE FROM Registros WHERE id = ?1", params![reg_id])
        .unwrap();
    eliminar_categoria_core(&mut conn, cat_id).unwrap();
    assert!(!vista_existe(&conn, "v_monitores"));
}
