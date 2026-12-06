use super::*;
use crate::models::categoria::{CrearCampoFormularioInput, OpcionInput, TipoInput};

// ==========================================
// HELPERS DE TEST
// ==========================================

fn tiempo_fijo() -> ContextoTiempo {
    ContextoTiempo {
        fecha: "2026-12-03".into(),
        hora: "09:30".into(),
    }
}

fn campo_base(id: i32, nombre: &str, tipo: TipoInput) -> CampoValidado {
    let raw = CrearCampoFormularioInput {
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
    };
    let mut c = CampoValidado::try_from(raw).unwrap();
    c.id = Some(id);
    c
}

fn campo_select(
    id: i32,
    nombre: &str,
    opciones: Vec<(Option<i32>, &str)>,
    auto_opciones: bool,
    multi: bool,
) -> CampoValidado {
    let raw = CrearCampoFormularioInput {
        nombre_campo: nombre.into(),
        tipo_input: if multi {
            TipoInput::MultiSelect
        } else {
            TipoInput::Select
        },
        es_obligatorio: false,
        valor_defecto: None,
        help_tool: None,
        descripcion: None,
        regexp_formato: None,
        opciones: Some(
            opciones
                .into_iter()
                .map(|(oid, label)| OpcionInput {
                    id: oid,
                    label: label.into(),
                })
                .collect(),
        ),
        auto_opciones,
        unidades: None,
        currency: None,
        auto_date: false,
        auto_time: false,
        orden_tabla: 1,
    };
    let mut c = CampoValidado::try_from(raw).unwrap();
    c.id = Some(id);
    c
}

// ==========================================
// TESTS DE VALIDACIÓN GENERAL
// ==========================================

#[test]
fn rechaza_llaves_que_no_existen_en_el_esquema() {
    let campos = vec![campo_base(1, "Serie", TipoInput::Texto)];
    let mut raw = HashMap::new();
    raw.insert("Serie".into(), ValorSql::Texto("SN-01".into()));
    raw.insert("CampoFantasma".into(), ValorSql::Texto("valor".into()));

    let res = validar_registro(&campos, raw, ModoRegistro::Crear, &tiempo_fijo());
    assert!(matches!(res, Err(AppError::Validation(_))));
}

#[test]
fn rechaza_campo_obligatorio_faltante_o_vacio() {
    let mut serie = campo_base(1, "Serie", TipoInput::Texto);
    serie.es_obligatorio = true;
    let campos = vec![serie];

    // Ausente
    let err_ausente =
        validar_registro(&campos, HashMap::new(), ModoRegistro::Crear, &tiempo_fijo());
    assert!(matches!(err_ausente, Err(AppError::Validation(_))));

    // Texto con solo espacios
    let mut espacios = HashMap::new();
    espacios.insert("Serie".into(), ValorSql::Texto("   ".into()));
    let err_espacios = validar_registro(&campos, espacios, ModoRegistro::Crear, &tiempo_fijo());
    assert!(matches!(err_espacios, Err(AppError::Validation(_))));

    // Null explícito
    let mut nulo = HashMap::new();
    nulo.insert("Serie".into(), ValorSql::Null);
    let err_nulo = validar_registro(&campos, nulo, ModoRegistro::Actualizar, &tiempo_fijo());
    assert!(matches!(err_nulo, Err(AppError::Validation(_))));
}

#[test]
fn campo_opcional_vacio_se_omite_del_json_resultante() {
    let campos = vec![
        campo_base(1, "Serie", TipoInput::Texto),
        campo_base(2, "Notas", TipoInput::AreaTexto),
    ];
    let mut raw = HashMap::new();
    raw.insert("Serie".into(), ValorSql::Texto("  SN-100  ".into()));
    raw.insert("Notas".into(), ValorSql::Texto("   ".into()));

    let ok = validar_registro(&campos, raw, ModoRegistro::Crear, &tiempo_fijo()).unwrap();
    assert_eq!(
        ok.json_values.get("Serie"),
        Some(&ValorSql::Texto("SN-100".into()))
    );
    assert!(!ok.json_values.contains_key("Notas"));
}

// ==========================================
// TESTS DE TIPOS, REGEX Y PROMOCIÓN NUMÉRICA
// ==========================================

#[test]
fn valida_regex_fechas_horas_y_rechaza_tipos_cruzados() {
    let mut raw_serie = CrearCampoFormularioInput {
        nombre_campo: "Serie".into(),
        tipo_input: TipoInput::Texto,
        es_obligatorio: true,
        valor_defecto: None,
        help_tool: None,
        descripcion: None,
        regexp_formato: Some(r"^SN-\d{3}$".into()),
        opciones: None,
        auto_opciones: false,
        unidades: None,
        currency: None,
        auto_date: false,
        auto_time: false,
        orden_tabla: 1,
    };
    let mut serie = CampoValidado::try_from(raw_serie.clone()).unwrap();
    serie.id = Some(1);

    let fecha = campo_base(2, "Compra", TipoInput::Fecha);
    let hora = campo_base(3, "Ingreso", TipoInput::Hora);
    let ram = campo_base(4, "RAM", TipoInput::Entero);
    let campos = vec![serie, fecha, hora, ram];

    // Caso válido
    let mut ok_map = HashMap::new();
    ok_map.insert("Serie".into(), ValorSql::Texto(" SN-042 ".into()));
    ok_map.insert("Compra".into(), ValorSql::Texto("2026-11-30".into()));
    ok_map.insert("Ingreso".into(), ValorSql::Texto("14:05".into()));
    ok_map.insert("RAM".into(), ValorSql::Entero(16));
    let ok = validar_registro(&campos, ok_map, ModoRegistro::Crear, &tiempo_fijo()).unwrap();
    assert_eq!(ok.json_values["Serie"], ValorSql::Texto("SN-042".into()));
    assert_eq!(ok.json_values["RAM"], ValorSql::Entero(16));

    // Regex incumplida
    let mut bad_regex = HashMap::new();
    bad_regex.insert("Serie".into(), ValorSql::Texto("ABC-999".into()));
    assert!(matches!(
        validar_registro(&campos, bad_regex, ModoRegistro::Crear, &tiempo_fijo()),
        Err(AppError::Validation(_))
    ));

    // Fecha inválida (30 de febrero)
    let mut bad_fecha = HashMap::new();
    bad_fecha.insert("Serie".into(), ValorSql::Texto("SN-001".into()));
    bad_fecha.insert("Compra".into(), ValorSql::Texto("2026-02-30".into()));
    assert!(matches!(
        validar_registro(&campos, bad_fecha, ModoRegistro::Crear, &tiempo_fijo()),
        Err(AppError::Validation(_))
    ));

    // Hora inválida
    let mut bad_hora = HashMap::new();
    bad_hora.insert("Serie".into(), ValorSql::Texto("SN-001".into()));
    bad_hora.insert("Ingreso".into(), ValorSql::Texto("25:99".into()));
    assert!(matches!(
        validar_registro(&campos, bad_hora, ModoRegistro::Crear, &tiempo_fijo()),
        Err(AppError::Validation(_))
    ));

    // Tipo cruzado: texto en campo Entero
    let mut bad_tipo = HashMap::new();
    bad_tipo.insert("Serie".into(), ValorSql::Texto("SN-001".into()));
    bad_tipo.insert("RAM".into(), ValorSql::Texto("16".into()));
    assert!(matches!(
        validar_registro(&campos, bad_tipo, ModoRegistro::Crear, &tiempo_fijo()),
        Err(AppError::Validation(_))
    ));

    // Evita warning de mut innecesario si se edita el test
    raw_serie.orden_tabla = 2;
}

#[test]
fn promociona_entero_a_decimal_en_campos_decimal_y_moneda_y_rechaza_nan() {
    let peso = campo_base(1, "Peso", TipoInput::Decimal);
    let precio = campo_base(2, "Precio", TipoInput::Moneda);
    let campos = vec![peso, precio];

    let mut raw = HashMap::new();
    raw.insert("Peso".into(), ValorSql::Entero(2));
    raw.insert("Precio".into(), ValorSql::Entero(1500));

    let ok = validar_registro(&campos, raw, ModoRegistro::Crear, &tiempo_fijo()).unwrap();
    assert_eq!(ok.json_values["Peso"], ValorSql::Decimal(2.0));
    assert_eq!(ok.json_values["Precio"], ValorSql::Decimal(1500.0));

    // NaN / Infinity deben ser rechazados
    let mut nan_map = HashMap::new();
    nan_map.insert("Peso".into(), ValorSql::Decimal(f64::NAN));
    assert!(matches!(
        validar_registro(&campos, nan_map, ModoRegistro::Crear, &tiempo_fijo()),
        Err(AppError::Validation(_))
    ));
}

// ==========================================
// TESTS DE AUTOCOMPLETADO (CREAR VS ACTUALIZAR)
// ==========================================

#[test]
fn autocompleta_defecto_auto_date_y_auto_time_solo_en_modo_crear() {
    let mut estado_raw = CrearCampoFormularioInput {
        nombre_campo: "Estado".into(),
        tipo_input: TipoInput::Texto,
        es_obligatorio: false,
        valor_defecto: Some("Activo".into()),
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
    };
    let mut estado = CampoValidado::try_from(estado_raw.clone()).unwrap();
    estado.id = Some(1);

    estado_raw.nombre_campo = "Fecha Alta".into();
    estado_raw.tipo_input = TipoInput::Fecha;
    estado_raw.valor_defecto = None;
    estado_raw.auto_date = true;
    let mut fecha = CampoValidado::try_from(estado_raw.clone()).unwrap();
    fecha.id = Some(2);

    estado_raw.nombre_campo = "Hora Alta".into();
    estado_raw.tipo_input = TipoInput::Hora;
    estado_raw.auto_date = false;
    estado_raw.auto_time = true;
    let mut hora = CampoValidado::try_from(estado_raw).unwrap();
    hora.id = Some(3);

    let campos = vec![estado, fecha, hora];

    // En Crear: rellena los tres automáticamente
    let creado =
        validar_registro(&campos, HashMap::new(), ModoRegistro::Crear, &tiempo_fijo()).unwrap();
    assert_eq!(
        creado.json_values["Estado"],
        ValorSql::Texto("Activo".into())
    );
    assert_eq!(
        creado.json_values["Fecha Alta"],
        ValorSql::Texto("2026-12-03".into())
    );
    assert_eq!(
        creado.json_values["Hora Alta"],
        ValorSql::Texto("09:30".into())
    );

    // En Actualizar: si el usuario limpia los campos opcionales, no los vuelve a rellenar
    let actualizado = validar_registro(
        &campos,
        HashMap::new(),
        ModoRegistro::Actualizar,
        &tiempo_fijo(),
    )
    .unwrap();
    assert!(actualizado.json_values.is_empty());
}

// ==========================================
// TESTS DE SELECT, MULTISELECT Y AUTO_OPCIONES
// ==========================================

#[test]
fn select_normaliza_mayusculas_y_detecta_auto_opciones() {
    let marca = campo_select(10, "Marca", vec![(Some(1), "Lenovo")], true, false);
    let estado = campo_select(11, "Estado", vec![(Some(1), "Bueno")], false, false);
    let campos = vec![marca, estado];

    // 1. Coincidencia en minúsculas -> usa label canónico y NO genera nueva opción
    let mut existente = HashMap::new();
    existente.insert("Marca".into(), ValorSql::Texto("  lenovo ".into()));
    existente.insert("Estado".into(), ValorSql::Texto("bueno".into()));
    let res1 = validar_registro(&campos, existente, ModoRegistro::Crear, &tiempo_fijo()).unwrap();
    assert_eq!(res1.json_values["Marca"], ValorSql::Texto("Lenovo".into()));
    assert_eq!(res1.json_values["Estado"], ValorSql::Texto("Bueno".into()));
    assert!(res1.nuevas_opciones.is_empty());

    // 2. Valor nuevo con auto_opciones = true -> se acepta y se reporta en `nuevas_opciones`
    let mut nueva = HashMap::new();
    nueva.insert("Marca".into(), ValorSql::Texto("Asus".into()));
    let res2 = validar_registro(&campos, nueva, ModoRegistro::Crear, &tiempo_fijo()).unwrap();
    assert_eq!(res2.json_values["Marca"], ValorSql::Texto("Asus".into()));
    assert_eq!(
        res2.nuevas_opciones,
        vec![NuevasOpcionesCampo {
            campo_id: 10,
            labels: vec!["Asus".into()],
        }]
    );

    // 3. Valor nuevo con auto_opciones = false -> error
    let mut prohibida = HashMap::new();
    prohibida.insert("Estado".into(), ValorSql::Texto("Malo".into()));
    assert!(matches!(
        validar_registro(&campos, prohibida, ModoRegistro::Crear, &tiempo_fijo()),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn multiselect_deduplica_normaliza_y_acumula_nuevas_opciones_sin_repetir() {
    let puertos = campo_select(
        20,
        "Puertos",
        vec![(Some(1), "HDMI"), (Some(2), "USB-C")],
        true,
        true,
    );
    let campos = vec![puertos];

    let mut raw = HashMap::new();
    raw.insert(
        "Puertos".into(),
        ValorSql::Lista(vec![
            " hdmi ".into(),
            "HDMI".into(),        // duplicado de existente
            "DisplayPort".into(), // nueva
            "displayport".into(), // duplicado de la nueva
            "   ".into(),         // vacío ignorado
        ]),
    );

    let res = validar_registro(&campos, raw, ModoRegistro::Crear, &tiempo_fijo()).unwrap();
    assert_eq!(
        res.json_values["Puertos"],
        ValorSql::Lista(vec!["HDMI".into(), "DisplayPort".into()])
    );
    assert_eq!(
        res.nuevas_opciones,
        vec![NuevasOpcionesCampo {
            campo_id: 20,
            labels: vec!["DisplayPort".into()],
        }]
    );
}

#[test]
fn anexar_nuevas_opciones_asigna_ids_secuenciales_y_evita_duplicados() {
    let actuales = vec![
        Opciones {
            id: 1,
            label: "Lenovo".into(),
        },
        Opciones {
            id: 4,
            label: "Dell".into(),
        },
    ];

    // Solo duplicados -> None (evita UPDATE innecesario en BD)
    assert_eq!(
        anexar_nuevas_opciones(&actuales, &["lenovo".into(), "  ".into()]),
        None
    );

    // Nuevas -> continúa desde max_id + 1 = 5
    let actualizadas =
        anexar_nuevas_opciones(&actuales, &["HP".into(), "hp".into(), "Asus".into()]).unwrap();

    assert_eq!(actualizadas.len(), 4);
    assert_eq!(
        actualizadas[2],
        Opciones {
            id: 5,
            label: "HP".into()
        }
    );
    assert_eq!(
        actualizadas[3],
        Opciones {
            id: 6,
            label: "Asus".into()
        }
    );
}
