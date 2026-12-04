use super::*;

// ==========================================
// HELPERS DE TEST
// ==========================================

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

fn campo_validado(id: Option<i32>, nombre: &str, tipo: TipoInput) -> CampoValidado {
    let mut c = CampoValidado::try_from(campo_crear(nombre, tipo)).unwrap();
    c.id = id;
    c
}

fn campo_select(
    id: Option<i32>,
    nombre: &str,
    opciones: Vec<(Option<i32>, &str)>,
    auto_opciones: bool,
    multi: bool,
) -> CampoValidado {
    let mut raw = campo_crear(
        nombre,
        if multi {
            TipoInput::MultiSelect
        } else {
            TipoInput::Select
        },
    );
    raw.auto_opciones = auto_opciones;
    raw.opciones = Some(
        opciones
            .into_iter()
            .map(|(oid, label)| OpcionInput {
                id: oid,
                label: label.into(),
            })
            .collect(),
    );
    let mut c = CampoValidado::try_from(raw).unwrap();
    c.id = id;
    c
}

// ==========================================
// TESTS DE HELPERS Y CONFIG_CAMPO
// ==========================================

#[test]
fn limpiar_opciones_asigna_ids_y_deduplica_sin_importar_mayusculas() {
    let limpias = limpiar_opciones(Some(vec![
        OpcionInput {
            id: Some(2),
            label: "  Lenovo ".into(),
        },
        OpcionInput {
            id: None,
            label: "lenovo".into(),
        }, // duplicado
        OpcionInput {
            id: None,
            label: "   ".into(),
        }, // vacío
        OpcionInput {
            id: None,
            label: "Dell".into(),
        }, // debe recibir max_id + 1 = 3
    ]));

    assert_eq!(limpias.len(), 2);
    assert_eq!(
        limpias[0],
        Opciones {
            id: 2,
            label: "Lenovo".into()
        }
    );
    assert_eq!(
        limpias[1],
        Opciones {
            id: 3,
            label: "Dell".into()
        }
    );
}

#[test]
fn evaluar_opcion_respeta_lista_existente_con_auto_opciones() {
    let opts = vec![Opciones {
        id: 1,
        label: "Lenovo".into(),
    }];

    // Aunque auto_opciones = true, si ya existe en otra capitalización devuelve la canónica
    assert_eq!(
        ConfigCampo::evaluar_opcion(&opts, true, "  lenovo "),
        Ok(EvaluacionOpcion::Existente("Lenovo".into()))
    );

    // Si no existe y auto_opciones = true -> Nueva
    assert_eq!(
        ConfigCampo::evaluar_opcion(&opts, true, "Asus"),
        Ok(EvaluacionOpcion::Nueva("Asus".into()))
    );

    // Si no existe y auto_opciones = false -> Error
    assert!(ConfigCampo::evaluar_opcion(&opts, false, "Asus").is_err());
}

// ==========================================
// TESTS DE TRY_FROM (CAMPO Y CATEGORÍA)
// ==========================================

#[test]
fn rechaza_nombre_campo_vacio_y_regex_invalida() {
    let vacio = campo_crear("   ", TipoInput::Texto);
    assert!(matches!(
        CampoValidado::try_from(vacio),
        Err(AppError::Validation(_))
    ));

    let mut mala_regex = campo_crear("Serie", TipoInput::Texto);
    mala_regex.regexp_formato = Some("[unclosed".into());
    assert!(matches!(
        CampoValidado::try_from(mala_regex),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn rechaza_moneda_invalida_y_normaliza_mayusculas() {
    let mut corta = campo_crear("Precio", TipoInput::Moneda);
    corta.currency = Some("US".into());
    assert!(matches!(
        CampoValidado::try_from(corta),
        Err(AppError::Validation(_))
    ));

    let mut numerica = campo_crear("Precio", TipoInput::Moneda);
    numerica.currency = Some("123".into());
    assert!(matches!(
        CampoValidado::try_from(numerica),
        Err(AppError::Validation(_))
    ));

    let mut valida = campo_crear("Precio", TipoInput::Moneda);
    valida.currency = Some("pen".into());
    let ok = CampoValidado::try_from(valida).unwrap();
    assert!(matches!(ok.config, ConfigCampo::Moneda { currency: Some(ref c) } if c == "PEN"));
}

#[test]
fn rechaza_valor_defecto_en_fecha_y_hora() {
    let mut fecha = campo_crear("Compra", TipoInput::Fecha);
    fecha.valor_defecto = Some("2026-12-01".into());
    assert!(matches!(
        CampoValidado::try_from(fecha),
        Err(AppError::Validation(_))
    ));

    let mut hora = campo_crear("Ingreso", TipoInput::Hora);
    hora.valor_defecto = Some("14:30".into());
    assert!(matches!(
        CampoValidado::try_from(hora),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn rechaza_select_vacio_sin_auto_opciones_pero_permite_con_auto_opciones() {
    let sin_auto = campo_crear("Marca", TipoInput::Select);
    assert!(matches!(
        CampoValidado::try_from(sin_auto),
        Err(AppError::Validation(_))
    ));

    let mut con_auto = campo_crear("Marca", TipoInput::Select);
    con_auto.auto_opciones = true;
    assert!(CampoValidado::try_from(con_auto).is_ok());
}

#[test]
fn rechaza_valor_defecto_incompatible_con_tipo() {
    let mut entero = campo_crear("RAM", TipoInput::Entero);
    entero.valor_defecto = Some("dieciseis".into());
    assert!(matches!(
        CampoValidado::try_from(entero),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn categoria_rechaza_slugs_duplicados_y_columnas_reservadas() {
    // "Año" y "Ano" colisionan en slug "ano"
    let duplicados = CrearCategoriaInput {
        icono: "laptop".into(),
        nombre: "Laptops".into(),
        tipo: TipoCategoria::Componente,
        registrar_fechas: false,
        campos: vec![
            campo_crear("Año", TipoInput::Entero),
            campo_crear("Ano", TipoInput::Entero),
        ],
    };
    assert!(matches!(
        CategoriaValidada::try_from(duplicados),
        Err(AppError::Validation(_))
    ));

    // Choca con columna reservada "fecha_hora_creacion" cuando registrar_fechas = true
    let reservada = CrearCategoriaInput {
        icono: "laptop".into(),
        nombre: "Laptops".into(),
        tipo: TipoCategoria::Componente,
        registrar_fechas: true,
        campos: vec![campo_crear("Fecha Hora Creación", TipoInput::Texto)],
    };
    assert!(matches!(
        CategoriaValidada::try_from(reservada),
        Err(AppError::Validation(_))
    ));
}

// ==========================================
// TESTS DE PLANIFICAR_ACTUALIZACION
// ==========================================

#[test]
fn plan_rechaza_ids_duplicados_o_inexistentes() {
    let actuales = vec![campo_validado(Some(1), "Serie", TipoInput::Texto)];

    // ID duplicado
    let dup = vec![
        campo_validado(Some(1), "Serie", TipoInput::Texto),
        campo_validado(Some(1), "Otro", TipoInput::Texto),
    ];
    assert!(matches!(
        planificar_actualizacion(&actuales, &dup, false),
        Err(AppError::Validation(_))
    ));

    // ID inexistente en la categoría
    let fantasma = vec![campo_validado(Some(999), "Serie", TipoInput::Texto)];
    assert!(matches!(
        planificar_actualizacion(&actuales, &fantasma, false),
        Err(AppError::Validation(_))
    ));
}

#[test]
fn plan_bloquea_campo_nuevo_obligatorio_sin_valor_automatico_si_hay_registros() {
    let actuales = vec![campo_validado(Some(1), "Serie", TipoInput::Texto)];

    // Sin valor_defecto -> debe fallar si tiene_registros = true
    let mut nuevo_sin_def = campo_validado(None, "Codigo", TipoInput::Texto);
    nuevo_sin_def.es_obligatorio = true;
    assert!(matches!(
        planificar_actualizacion(
            &actuales,
            &[actuales[0].clone(), nuevo_sin_def.clone()],
            true
        ),
        Err(AppError::Validation(_))
    ));

    // Si tiene_registros = false -> permitido
    assert!(
        planificar_actualizacion(&actuales, &[actuales[0].clone(), nuevo_sin_def], false).is_ok()
    );

    // Con auto_date = true -> permitido incluso con registros
    let mut fecha_auto = campo_crear("Fecha Alta", TipoInput::Fecha);
    fecha_auto.es_obligatorio = true;
    fecha_auto.auto_date = true;
    let fecha_val = CampoValidado::try_from(fecha_auto).unwrap();
    assert!(planificar_actualizacion(&actuales, &[actuales[0].clone(), fecha_val], true).is_ok());
}

#[test]
fn plan_detecta_cambio_opcional_a_obligatorio_sin_valor_defecto() {
    let viejo = campo_validado(Some(1), "Serie", TipoInput::Texto);
    let mut nuevo = viejo.clone();
    nuevo.es_obligatorio = true;

    let plan = planificar_actualizacion(&[viejo], &[nuevo], true).unwrap();
    assert_eq!(plan.campos_a_verificar_no_nulos, vec!["Serie"]);
}

#[test]
fn plan_valida_compatibilidad_de_tipos_solo_si_hay_registros() {
    let viejo = campo_validado(Some(1), "RAM", TipoInput::Entero);
    let incompatible = campo_validado(Some(1), "RAM", TipoInput::Fecha);
    let compatible = campo_validado(Some(1), "RAM", TipoInput::Decimal);

    // Incompatible con registros -> error
    assert!(matches!(
        planificar_actualizacion(&[viejo.clone()], &[incompatible.clone()], true),
        Err(AppError::Validation(_))
    ));

    // Incompatible sin registros -> permitido
    assert!(planificar_actualizacion(&[viejo.clone()], &[incompatible], false).is_ok());

    // Compatible (Entero -> Decimal) con registros -> permitido
    assert!(planificar_actualizacion(&[viejo], &[compatible], true).is_ok());
}

#[test]
fn plan_bloquea_cruce_de_renombres_en_campos_y_en_opciones() {
    // Cruce de campos: A -> B y B -> A
    let actuales = vec![
        campo_validado(Some(1), "A", TipoInput::Texto),
        campo_validado(Some(2), "B", TipoInput::Texto),
    ];
    let cruzados = vec![
        campo_validado(Some(1), "B", TipoInput::Texto),
        campo_validado(Some(2), "A", TipoInput::Texto),
    ];
    assert!(matches!(
        planificar_actualizacion(&actuales, &cruzados, true),
        Err(AppError::Validation(_))
    ));

    // Cruce de opciones: id 1 ("A" -> "B") e id 2 ("B" -> "A")
    let sel_viejo = campo_select(
        Some(1),
        "Estado",
        vec![(Some(1), "A"), (Some(2), "B")],
        false,
        false,
    );
    let sel_cruzado = campo_select(
        Some(1),
        "Estado",
        vec![(Some(1), "B"), (Some(2), "A")],
        false,
        false,
    );
    assert!(matches!(
        planificar_actualizacion(&[sel_viejo], &[sel_cruzado], true),
        Err(AppError::Validation(_))
    ));

    // Renombre de mayúsculas sobre la MISMA opción ("lenovo" -> "Lenovo") SÍ debe permitirse
    let opt_min = campo_select(Some(1), "Marca", vec![(Some(1), "lenovo")], false, false);
    let opt_may = campo_select(Some(1), "Marca", vec![(Some(1), "Lenovo")], false, false);
    let plan = planificar_actualizacion(&[opt_min], &[opt_may], true).unwrap();
    assert_eq!(plan.opciones_a_renombrar.len(), 1);
    assert_eq!(plan.opciones_a_renombrar[0].de, "lenovo");
    assert_eq!(plan.opciones_a_renombrar[0].a, "Lenovo");
}

#[test]
fn plan_usa_nombre_viejo_para_eliminar_opcion_y_nombre_nuevo_para_renombrar() {
    let viejo = campo_select(
        Some(10),
        "Marca",
        vec![(Some(1), "Lenvo"), (Some(2), "Obsoleta")],
        false,
        false,
    );
    let nuevo = campo_select(
        Some(10),
        "Fabricante",
        vec![(Some(1), "Lenovo")],
        false,
        false,
    );

    let plan = planificar_actualizacion(&[viejo], &[nuevo], true).unwrap();

    // Se renombra el campo
    assert_eq!(plan.campos_a_renombrar.len(), 1);
    assert_eq!(plan.campos_a_renombrar[0].de, "Marca");
    assert_eq!(plan.campos_a_renombrar[0].a, "Fabricante");

    // Eliminación de opción usa el nombre VIEJO (se verifica antes de mutar)
    assert_eq!(plan.opciones_a_eliminar.len(), 1);
    assert_eq!(plan.opciones_a_eliminar[0].nombre_campo, "Marca");
    assert_eq!(plan.opciones_a_eliminar[0].valor, "Obsoleta");

    // Renombre de opción usa el nombre NUEVO (se ejecuta después de renombrar el campo)
    assert_eq!(plan.opciones_a_renombrar.len(), 1);
    assert_eq!(plan.opciones_a_renombrar[0].nombre_campo, "Fabricante");
    assert_eq!(plan.opciones_a_renombrar[0].de, "Lenvo");
    assert_eq!(plan.opciones_a_renombrar[0].a, "Lenovo");
}
