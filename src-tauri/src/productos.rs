//! # Módulo de productos (`productos`)
//!
//! CRUD completo de productos y gestión de categorías.
//! Incluye control de stock básico (se descuenta al cerrar ticket).

use tauri::State;
use chrono::Local;

use crate::auth::AppState;
use crate::db;
use crate::types::{ApiResponse, Categoria, Producto, ProductoInput};

// ─────────────────────────────────────────────────────────────────────────────
// Categorías
// ─────────────────────────────────────────────────────────────────────────────

/// Lista todas las categorías disponibles.
#[tauri::command]
pub fn get_categorias(state: State<AppState>) -> ApiResponse<Vec<Categoria>> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut stmt = conn.prepare("SELECT id, nombre FROM categorias ORDER BY nombre").unwrap();
    let cats: Vec<Categoria> = stmt
        .query_map([], |r| Ok(Categoria { id: r.get(0)?, nombre: r.get(1)? }))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(cats)
}

/// Crea una nueva categoría. Solo admin.
#[tauri::command]
pub fn crear_categoria(nombre: String, state: State<AppState>) -> ApiResponse<Categoria> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let nombre = nombre.trim().to_string();
    if nombre.is_empty() {
        return ApiResponse::err("El nombre de la categoría no puede estar vacío.");
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    match conn.execute(
        "INSERT INTO categorias (nombre) VALUES (?1)",
        rusqlite::params![nombre],
    ) {
        Ok(_) => {
            let id = conn.last_insert_rowid();
            ApiResponse::ok(Categoria { id, nombre })
        }
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                ApiResponse::err("Ya existe una categoría con ese nombre.")
            } else {
                ApiResponse::err(&format!("Error al crear categoría: {e}"))
            }
        }
    }
}

/// Elimina una categoría. Los productos quedan con `categoria_id = NULL`.
#[tauri::command]
pub fn eliminar_categoria(id: i64, state: State<AppState>) -> ApiResponse<()> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    conn.execute("DELETE FROM categorias WHERE id = ?1", rusqlite::params![id]).unwrap();
    ApiResponse::ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// Productos
// ─────────────────────────────────────────────────────────────────────────────

/// Lista todos los productos activos con su categoría.
///
/// # Parámetros opcionales
/// - `categoria_id`: filtra por categoría
/// - `solo_con_stock`: si `true`, excluye productos con cantidad = 0
#[tauri::command]
pub fn get_productos(
    categoria_id:   Option<i64>,
    solo_con_stock: Option<bool>,
    state:          State<AppState>,
) -> ApiResponse<Vec<Producto>> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Construir query dinámicamente según filtros
    let mut conditions = vec!["p.activo = 1".to_string()];

    if let Some(cat) = categoria_id {
        conditions.push(format!("p.categoria_id = {cat}"));
    }
    if solo_con_stock.unwrap_or(false) {
        conditions.push("p.cantidad > 0".to_string());
    }

    let where_clause = conditions.join(" AND ");

    let query = format!(
        "SELECT p.id, p.nombre, p.descripcion, p.precio, p.cantidad,
                p.fecha_agregado, p.codigo_barras, p.codigo_manualmente,
                p.categoria_id, c.nombre as categoria_nombre, p.activo
         FROM productos p
         LEFT JOIN categorias c ON p.categoria_id = c.id
         WHERE {where_clause}
         ORDER BY p.nombre"
    );

    let mut stmt = conn.prepare(&query).unwrap();
    let productos: Vec<Producto> = stmt
        .query_map([], |r| {
            Ok(Producto {
                id:                 r.get(0)?,
                nombre:             r.get(1)?,
                descripcion:        r.get(2)?,
                precio:             r.get(3)?,
                cantidad:           r.get(4)?,
                fecha_agregado:     r.get(5)?,
                codigo_barras:      r.get(6)?,
                codigo_manualmente: r.get(7)?,
                categoria_id:       r.get(8)?,
                categoria_nombre:   r.get(9)?,
                activo:             r.get::<_, i64>(10)? == 1,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(productos)
}

/// Busca un producto por código de barras o código manual.
/// Usado por el punto de venta con lector de barras.
#[tauri::command]
pub fn buscar_producto_codigo(codigo: String, state: State<AppState>) -> ApiResponse<Option<Producto>> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let resultado = conn.query_row(
        "SELECT p.id, p.nombre, p.descripcion, p.precio, p.cantidad,
                p.fecha_agregado, p.codigo_barras, p.codigo_manualmente,
                p.categoria_id, c.nombre, p.activo
         FROM productos p
         LEFT JOIN categorias c ON p.categoria_id = c.id
         WHERE (p.codigo_barras = ?1 OR p.codigo_manualmente = ?1) AND p.activo = 1",
        rusqlite::params![codigo],
        |r| {
            Ok(Producto {
                id:                 r.get(0)?,
                nombre:             r.get(1)?,
                descripcion:        r.get(2)?,
                precio:             r.get(3)?,
                cantidad:           r.get(4)?,
                fecha_agregado:     r.get(5)?,
                codigo_barras:      r.get(6)?,
                codigo_manualmente: r.get(7)?,
                categoria_id:       r.get(8)?,
                categoria_nombre:   r.get(9)?,
                activo:             r.get::<_, i64>(10)? == 1,
            })
        },
    );

    match resultado {
        Ok(p)  => ApiResponse::ok(Some(p)),
        Err(_) => ApiResponse::ok(None),  // No encontrado no es un error
    }
}

/// Crea un nuevo producto en el catálogo.
#[tauri::command]
pub fn crear_producto(input: ProductoInput, state: State<AppState>) -> ApiResponse<i64> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    if input.nombre.trim().is_empty() {
        return ApiResponse::err("El nombre del producto es requerido.");
    }
    if input.precio < 0.0 {
        return ApiResponse::err("El precio no puede ser negativo.");
    }
    if input.codigo_barras.trim().is_empty() {
        return ApiResponse::err("El código de barras es requerido.");
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    match conn.execute(
        "INSERT INTO productos
         (nombre, descripcion, precio, cantidad, fecha_agregado,
          codigo_barras, codigo_manualmente, categoria_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            input.nombre.trim(),
            input.descripcion,
            input.precio,
            input.cantidad,
            Local::now().to_rfc3339(),
            input.codigo_barras.trim(),
            input.codigo_manualmente,
            input.categoria_id,
        ],
    ) {
        Ok(_) => ApiResponse::ok(conn.last_insert_rowid()),
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                ApiResponse::err("Ya existe un producto con ese código de barras.")
            } else {
                ApiResponse::err(&format!("Error al crear producto: {e}"))
            }
        }
    }
}

/// Actualiza un producto existente.
#[tauri::command]
pub fn actualizar_producto(
    id:    i64,
    input: ProductoInput,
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
        "UPDATE productos
         SET nombre = ?1, descripcion = ?2, precio = ?3, cantidad = ?4,
             codigo_barras = ?5, codigo_manualmente = ?6, categoria_id = ?7
         WHERE id = ?8",
        rusqlite::params![
            input.nombre.trim(),
            input.descripcion,
            input.precio,
            input.cantidad,
            input.codigo_barras.trim(),
            input.codigo_manualmente,
            input.categoria_id,
            id,
        ],
    ).unwrap();

    ApiResponse::ok(())
}

/// Ajusta el stock de un producto (puede ser negativo para reducir).
/// Útil para correcciones manuales de inventario.
#[tauri::command]
pub fn ajustar_stock(
    producto_id: i64,
    delta:       i64,   // +N para agregar, -N para reducir
    state:       State<AppState>,
) -> ApiResponse<i64> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Verificar que el stock no quede negativo
    let actual: i64 = conn.query_row(
        "SELECT cantidad FROM productos WHERE id = ?1",
        rusqlite::params![producto_id],
        |r| r.get(0),
    ).unwrap_or(0);

    let nuevo = actual + delta;
    if nuevo < 0 {
        return ApiResponse::err(&format!(
            "Stock insuficiente. Stock actual: {actual}, cambio solicitado: {delta}."
        ));
    }

    conn.execute(
        "UPDATE productos SET cantidad = ?1 WHERE id = ?2",
        rusqlite::params![nuevo, producto_id],
    ).unwrap();

    ApiResponse::ok(nuevo)
}

/// Desactiva un producto (soft delete). No borra el historial de ventas.
#[tauri::command]
pub fn desactivar_producto(id: i64, state: State<AppState>) -> ApiResponse<()> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    conn.execute(
        "UPDATE productos SET activo = 0 WHERE id = ?1",
        rusqlite::params![id],
    ).unwrap();

    ApiResponse::ok(())
}
