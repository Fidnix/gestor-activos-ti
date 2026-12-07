// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod commands;
mod db;
mod domain;
mod error;
mod exportacion;
mod models;
mod state;
mod utils;

use specta_typescript::Typescript;
use state::AppState;
use std::sync::Mutex;
use tauri::Manager;
use tauri_specta::{Builder, collect_commands};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = Builder::<tauri::Wry>::new().commands(collect_commands![
        // Categorías y Campos de Formulario
        commands::categoria::obtener_categorias,
        commands::categoria::obtener_categoria_por_id,
        commands::categoria::obtener_campos_por_categoria,
        commands::categoria::crear_categoria_con_formulario,
        commands::categoria::actualizar_categoria_con_formulario,
        commands::categoria::eliminar_categoria,
        // Registros (unifica Participantes y Componentes)
        commands::registro::obtener_registros,
        commands::registro::crear_registro,
        commands::registro::actualizar_registro,
        commands::registro::eliminar_registro,
        commands::registro::eliminar_registros_lote,
        commands::registro::importar_registros_lote,
        commands::registro::exportar_registros_csv,
        // Relaciones y Tipos de Relación
        commands::relacion::obtener_tipos_relacion,
        commands::relacion::crear_tipo_relacion,
        commands::relacion::actualizar_tipo_relacion,
        commands::relacion::eliminar_tipo_relacion,
        commands::relacion::obtener_relaciones,
        commands::relacion::crear_relacion,
        commands::relacion::eliminar_relacion,
        // Historial de Relaciones
        commands::historial::obtener_historial_relaciones,
        commands::historial::exportar_corte_inventario,
        // Formatos de Exportación
        commands::formato_exportacion::obtener_formatos,
        commands::formato_exportacion::obtener_formato_por_id,
        commands::formato_exportacion::crear_formato_exportacion,
        commands::formato_exportacion::actualizar_formato_exportacion,
        commands::formato_exportacion::eliminar_formato_exportacion,
        commands::formato_exportacion::inspeccionar_sql,
        commands::formato_exportacion::ejecutar_consulta_readonly,
        commands::formato_exportacion::generar_documento,
    ]);

    #[cfg(debug_assertions)]
    builder
        .export(Typescript::default(), "../src/bindings.ts")
        .expect("Error al exportar bindings de TypeScript");

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let db_conn = db::init_db(app.handle());

            app.manage(AppState {
                db: Mutex::new(db_conn),
            });

            Ok(())
        })
        .invoke_handler(builder.invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
