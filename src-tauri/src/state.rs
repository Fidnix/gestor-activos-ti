use rusqlite::Connection;
use std::sync::{Mutex, MutexGuard};

use crate::error::{AppError, CmdResult};

pub struct AppState {
    pub db: Mutex<Connection>,
}

impl AppState {
    pub fn conn(&self) -> CmdResult<MutexGuard<'_, Connection>> {
        self.db
            .lock()
            .map_err(|_| AppError::Database("Error al obtener lock de la base de datos.".into()))
    }
}
