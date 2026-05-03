//! # Punto de entrada (`lib.rs`)
//!
//! Orden de arranque:
//! 1. Inicializa la base de datos
//! 2. Lanza el servidor HTTP para acceso móvil
//! 3. Arranca la ventana de escritorio Tauri

mod auth;
mod configuracion;
mod db;
mod mobile_server;
mod productos;
mod reportes;
mod tickets;
mod types;

use auth::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // ── 1. Base de datos ──────────────────────────────────────────────────────
    if let Err(e) = db::init() {
        eprintln!("[FATAL] No se pudo inicializar la base de datos: {e}");
        std::process::exit(1);
    }

    // ── 2. Servidor HTTP para acceso móvil ────────────────────────────────────
    //
    // Busca el directorio `dist` (build de Vue) en este orden:
    //   a) Junto al ejecutable (producción)
    //   b) ../dist relativo al CWD (desarrollo con `cargo run` o `tauri dev`)
    //
    // Si no encuentra ninguno, el servidor HTTP arranca igual pero
    // solo sirve la API REST (sin interfaz visual desde el celular).
    let dist_path = {
        // a) Producción: el dist queda junto al .exe/.AppImage
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));

        let prod_dist = exe_dir.as_ref().map(|d| d.join("dist"));

        if prod_dist.as_ref().map(|p| p.exists()).unwrap_or(false) {
            prod_dist.unwrap()
        } else {
            // b) Desarrollo
            std::path::PathBuf::from("../dist")
        }
    };

    if dist_path.exists() {
        println!("[MobileServer] Sirviendo dist desde: {}", dist_path.display());
    } else {
        println!("[MobileServer] Sin carpeta dist — solo API REST disponible en el celular.");
        println!("[MobileServer] Ejecutá `npm run build` para activar la interfaz web.");
    }

    mobile_server::start(dist_path);

    // ── 3. App Tauri ──────────────────────────────────────────────────────────
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            // Auth
            auth::login,
            auth::logout,
            auth::get_session,
            auth::get_usuarios,
            auth::crear_usuario,
            auth::actualizar_usuario,
            auth::cambiar_contrasena,
            auth::eliminar_usuario,
            // Productos
            productos::get_categorias,
            productos::crear_categoria,
            productos::eliminar_categoria,
            productos::get_productos,
            productos::buscar_producto_codigo,
            productos::crear_producto,
            productos::actualizar_producto,
            productos::ajustar_stock,
            productos::desactivar_producto,
            // Mesas y tickets
            tickets::get_mesas,
            tickets::crear_mesa,
            tickets::eliminar_mesa,
            tickets::get_ticket,
            tickets::get_tickets,
            tickets::abrir_ticket,
            tickets::agregar_detalle,
            tickets::actualizar_detalle,
            tickets::cerrar_ticket,
            tickets::cancelar_ticket,
            // Reportes
            reportes::get_resumen_dia,
            reportes::get_ventas,
            reportes::get_ventas_por_dia,
            reportes::get_productos_top,
            // Configuración
            configuracion::get_configuracion,
            configuracion::set_configuracion,
            // Utilidades
            util_get_local_ip,
            util_get_db_path,
        ])
        .run(tauri::generate_context!())
        .expect("Error al iniciar la aplicación Tauri");
}

/// IP local para mostrar en el panel de acceso móvil.
#[tauri::command]
fn util_get_local_ip() -> String {
    use std::net::UdpSocket;
    UdpSocket::bind("0.0.0.0:0")
        .ok()
        .and_then(|s| { s.connect("8.8.8.8:80").ok()?; s.local_addr().ok() })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|| "127.0.0.1".to_string())
}

/// Ruta del archivo .db para mostrar en configuración (backups).
#[tauri::command]
fn util_get_db_path() -> String {
    db::db_path().to_string_lossy().to_string()
}
