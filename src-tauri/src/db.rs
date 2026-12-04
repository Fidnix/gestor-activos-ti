use rusqlite::Connection;
use std::fs;
use tauri::Manager; // Necesario para acceder a .path()

pub fn init_db(app_handle: &tauri::AppHandle) -> Connection {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .expect("Error al obtener la ruta de App Data");

    fs::create_dir_all(&app_data_dir).expect("Error al crear la carpeta de datos de la app");

    let db_path = app_data_dir.join("inventario.db");

    let conn = Connection::open(db_path).expect("Error al abrir SQLite");

    // Inyecta el contenido del .sql en tiempo de compilación (no requiere llevar el archivo aparte al compilar el .exe)
    let schema = include_str!("schema.sql");

    // execute_batch permite correr múltiples sentencias separadas por ';' de una sola vez
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )
    .expect("Error al inicializar los flags de la base de datos");
    conn.execute_batch(schema)
        .expect("Error al inicializar el esquema de la base de datos");

    conn
}

#[cfg(test)]
pub fn abrir_conexion_memoria() -> Connection {
    let conn = Connection::open_in_memory().expect("Error abriendo SQLite en memoria");
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )
    .expect("Error inicializando los flags de la base de datos");
    conn.execute_batch(include_str!("schema.sql"))
        .expect("Error inicializando esquema en memoria");
    conn
}
