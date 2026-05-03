//! # Módulo de autenticación (`auth`)
//!
//! Maneja sesiones, login/logout y gestión de usuarios.
//!
//! ## Seguridad
//! - Las contraseñas siempre se hashean con bcrypt antes de guardar.
//! - La sesión vive únicamente en memoria (`AppState`), no se persiste en disco.
//! - Cada comando que requiere autenticación verifica el estado de sesión.
//! - Doble verificación: guards en Vue Router (frontend) + validación en Rust (backend).

use tauri::State;
use chrono::Local;
use std::sync::Mutex;

use crate::db;
use crate::types::{ApiResponse, SessionUser, Usuario};

// ─────────────────────────────────────────────────────────────────────────────
// Estado global de la aplicación
// ─────────────────────────────────────────────────────────────────────────────

/// Estado compartido entre todos los comandos Tauri.
///
/// Envuelto en `Mutex` para acceso thread-safe
/// (Tauri puede ejecutar comandos en threads distintos).
pub struct AppState {
    pub session: Mutex<Option<SessionUser>>,
}

impl AppState {
    pub fn new() -> Self {
        AppState { session: Mutex::new(None) }
    }

    /// Devuelve el usuario de sesión actual, o `None` si no hay sesión.
    pub fn get_user(&self) -> Option<SessionUser> {
        self.session.lock().unwrap().clone()
    }

    /// Verifica si hay sesión activa con el rol requerido.
    /// Devuelve `Err` con mensaje listo para devolver al frontend.
    pub fn require_role(&self, rol: &str) -> Result<SessionUser, String> {
        match self.get_user() {
            None    => Err("No hay sesión activa. Iniciá sesión primero.".to_string()),
            Some(u) if u.rol != rol && u.rol != "admin" => {
                Err(format!("Acceso denegado. Se requiere rol '{rol}'."))
            }
            Some(u) => Ok(u),
        }
    }

    /// Verifica que haya cualquier sesión activa (cualquier rol).
    pub fn require_auth(&self) -> Result<SessionUser, String> {
        self.get_user()
            .ok_or_else(|| "No hay sesión activa.".to_string())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Comandos Tauri — Sesión
// ─────────────────────────────────────────────────────────────────────────────

/// Valida credenciales y crea la sesión en memoria.
///
/// # Argumentos (desde JS)
/// ```js
/// invoke('login', { nombreUsuario: 'admin', contrasena: 'admin123' })
/// ```
///
/// # Retorna
/// `ApiResponse<SessionUser>` — el usuario sin contraseña.
#[tauri::command]
pub fn login(
    nombre_usuario: String,
    contrasena:     String,
    state:          State<AppState>,
) -> ApiResponse<SessionUser> {
    // Validación mínima de entrada
    if nombre_usuario.trim().is_empty() || contrasena.is_empty() {
        return ApiResponse::err("Usuario y contraseña son requeridos.");
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de base de datos: {e}")),
    };

    // Buscar usuario activo por nombre de usuario
    let resultado = conn.query_row(
        "SELECT id, nombre_usuario, contrasena, rol, nombre_completo
         FROM usuarios
         WHERE nombre_usuario = ?1 AND activo = 1",
        rusqlite::params![nombre_usuario.trim()],
        |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        },
    );

    let (id, uname, hash, rol, nombre_completo) = match resultado {
        Ok(u)  => u,
        Err(_) => return ApiResponse::err("Usuario o contraseña incorrectos."),
    };

    // Verificar contraseña contra el hash bcrypt almacenado
    let valido = bcrypt::verify(&contrasena, &hash).unwrap_or(false);
    if !valido {
        return ApiResponse::err("Usuario o contraseña incorrectos.");
    }

    // Crear sesión en memoria
    let user = SessionUser { id, nombre_usuario: uname, rol, nombre_completo };
    *state.session.lock().unwrap() = Some(user.clone());

    println!("[Auth] Login: {} ({})", user.nombre_usuario, user.rol);
    ApiResponse::ok_msg(user, "Login exitoso.")
}

/// Cierra la sesión actual eliminando el estado en memoria.
#[tauri::command]
pub fn logout(state: State<AppState>) -> ApiResponse<()> {
    if let Some(u) = state.get_user() {
        println!("[Auth] Logout: {}", u.nombre_usuario);
    }
    *state.session.lock().unwrap() = None;
    ApiResponse::ok(())
}

/// Devuelve el usuario de sesión actual, o `null` si no hay sesión.
/// Útil para restaurar el estado al reabrir la app.
#[tauri::command]
pub fn get_session(state: State<AppState>) -> Option<SessionUser> {
    state.get_user()
}

// ─────────────────────────────────────────────────────────────────────────────
// Comandos Tauri — Gestión de usuarios (solo admin)
// ─────────────────────────────────────────────────────────────────────────────

/// Lista todos los usuarios del sistema.
/// Solo accesible para el rol `admin`.
#[tauri::command]
pub fn get_usuarios(state: State<AppState>) -> ApiResponse<Vec<Usuario>> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut stmt = match conn.prepare(
        "SELECT id, nombre_usuario, rol, nombre_completo, activo, fecha_creacion
         FROM usuarios ORDER BY id"
    ) {
        Ok(s)  => s,
        Err(e) => return ApiResponse::err(&format!("Error de consulta: {e}")),
    };

    let usuarios: Vec<Usuario> = stmt
        .query_map([], |row| {
            Ok(Usuario {
                id:              row.get(0)?,
                nombre_usuario:  row.get(1)?,
                rol:             row.get(2)?,
                nombre_completo: row.get(3)?,
                activo:          row.get::<_, i64>(4)? == 1,
                fecha_creacion:  row.get(5)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(usuarios)
}

/// Crea un nuevo usuario con contraseña hasheada.
#[tauri::command]
pub fn crear_usuario(
    nombre_usuario:  String,
    contrasena:      String,
    rol:             String,
    nombre_completo: Option<String>,
    state:           State<AppState>,
) -> ApiResponse<()> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    // Validaciones
    let nombre_usuario = nombre_usuario.trim().to_string();
    if nombre_usuario.is_empty() {
        return ApiResponse::err("El nombre de usuario no puede estar vacío.");
    }
    if contrasena.len() < 6 {
        return ApiResponse::err("La contraseña debe tener al menos 6 caracteres.");
    }
    if rol != "admin" && rol != "vendedor" {
        return ApiResponse::err("Rol inválido. Usá 'admin' o 'vendedor'.");
    }

    let hash = match bcrypt::hash(&contrasena, bcrypt::DEFAULT_COST) {
        Ok(h)  => h,
        Err(e) => return ApiResponse::err(&format!("Error de seguridad: {e}")),
    };

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    match conn.execute(
        "INSERT INTO usuarios
         (nombre_usuario, contrasena, rol, nombre_completo, fecha_creacion)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![
            nombre_usuario,
            hash,
            rol,
            nombre_completo,
            Local::now().to_rfc3339(),
        ],
    ) {
        Ok(_)  => ApiResponse::ok(()),
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                ApiResponse::err("Ese nombre de usuario ya existe.")
            } else {
                ApiResponse::err(&format!("Error al crear usuario: {e}"))
            }
        }
    }
}

/// Actualiza datos de un usuario existente (nombre completo, rol).
/// La contraseña se cambia con un comando separado.
#[tauri::command]
pub fn actualizar_usuario(
    id:              i64,
    rol:             String,
    nombre_completo: Option<String>,
    activo:          bool,
    state:           State<AppState>,
) -> ApiResponse<()> {
    let current = match state.require_role("admin") {
        Ok(u)  => u,
        Err(e) => return ApiResponse::err(&e),
    };

    // El admin no puede desactivarse a sí mismo
    if id == current.id && !activo {
        return ApiResponse::err("No podés desactivar tu propia cuenta.");
    }

    if rol != "admin" && rol != "vendedor" {
        return ApiResponse::err("Rol inválido.");
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    conn.execute(
        "UPDATE usuarios SET rol = ?1, nombre_completo = ?2, activo = ?3 WHERE id = ?4",
        rusqlite::params![rol, nombre_completo, activo as i64, id],
    ).unwrap();

    ApiResponse::ok(())
}

/// Cambia la contraseña. El usuario puede cambiar la suya propia;
/// el admin puede cambiar la de cualquiera.
#[tauri::command]
pub fn cambiar_contrasena(
    usuario_id:       i64,
    contrasena_actual: String,  // Solo requerida si cambia la propia
    contrasena_nueva:  String,
    state:             State<AppState>,
) -> ApiResponse<()> {
    let current = match state.require_auth() {
        Ok(u)  => u,
        Err(e) => return ApiResponse::err(&e),
    };

    // Un vendedor solo puede cambiar su propia contraseña
    if current.rol != "admin" && current.id != usuario_id {
        return ApiResponse::err("Solo podés cambiar tu propia contraseña.");
    }

    if contrasena_nueva.len() < 6 {
        return ApiResponse::err("La nueva contraseña debe tener al menos 6 caracteres.");
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Si cambia la suya propia, verificar contraseña actual
    if current.id == usuario_id {
        let hash: String = match conn.query_row(
            "SELECT contrasena FROM usuarios WHERE id = ?1",
            rusqlite::params![usuario_id],
            |r| r.get(0),
        ) {
            Ok(h)  => h,
            Err(_) => return ApiResponse::err("Usuario no encontrado."),
        };

        if !bcrypt::verify(&contrasena_actual, &hash).unwrap_or(false) {
            return ApiResponse::err("La contraseña actual es incorrecta.");
        }
    }

    let nuevo_hash = bcrypt::hash(&contrasena_nueva, bcrypt::DEFAULT_COST).unwrap();
    conn.execute(
        "UPDATE usuarios SET contrasena = ?1 WHERE id = ?2",
        rusqlite::params![nuevo_hash, usuario_id],
    ).unwrap();

    ApiResponse::ok(())
}

/// Elimina un usuario permanentemente. Solo admin.
/// El admin no puede eliminarse a sí mismo.
#[tauri::command]
pub fn eliminar_usuario(id: i64, state: State<AppState>) -> ApiResponse<()> {
    let current = match state.require_role("admin") {
        Ok(u)  => u,
        Err(e) => return ApiResponse::err(&e),
    };

    if id == current.id {
        return ApiResponse::err("No podés eliminar tu propia cuenta.");
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    conn.execute("DELETE FROM usuarios WHERE id = ?1", rusqlite::params![id]).unwrap();
    ApiResponse::ok(())
}
