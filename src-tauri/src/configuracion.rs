//! # Módulo de configuración (`configuracion`)
//!
//! Lee y escribe la tabla `configuracion` (pares clave-valor).
//! Permite ajustar parámetros del negocio sin recompilar la app.

use tauri::State;
use crate::auth::AppState;
use crate::db;
use crate::types::{ApiResponse, ConfigItem};

/// Devuelve todos los valores de configuración.
#[tauri::command]
pub fn get_configuracion(state: State<AppState>) -> ApiResponse<Vec<ConfigItem>> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut stmt = conn.prepare(
        "SELECT clave, valor FROM configuracion ORDER BY clave"
    ).unwrap();

    let items: Vec<ConfigItem> = stmt
        .query_map([], |r| Ok(ConfigItem { clave: r.get(0)?, valor: r.get(1)? }))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(items)
}

/// Actualiza o inserta un valor de configuración.
#[tauri::command]
pub fn set_configuracion(
    clave: String,
    valor: String,
    state: State<AppState>,
) -> ApiResponse<()> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    conn.execute(
        "INSERT INTO configuracion (clave, valor) VALUES (?1, ?2)
         ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
        rusqlite::params![clave, valor],
    ).unwrap();

    ApiResponse::ok(())
}
