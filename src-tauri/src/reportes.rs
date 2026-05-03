//! # Módulo de reportes (`reportes`)
//!
//! Consultas agregadas para el dashboard y reportes de ventas.
//! Todas las consultas son de solo lectura — no modifican datos.

use tauri::State;

use crate::auth::AppState;
use crate::db;
use crate::types::{ApiResponse, ResumenDia, Venta};

/// Resumen del día actual para el dashboard.
/// Muestra ventas, métodos de pago, mesas ocupadas y producto estrella.
#[tauri::command]
pub fn get_resumen_dia(state: State<AppState>) -> ApiResponse<ResumenDia> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Ventas del día (fecha local)
    let (total_ventas, cantidad_ventas, total_efectivo, total_tarjeta): (f64, i64, f64, f64) =
        conn.query_row(
            "SELECT COALESCE(SUM(total), 0),
                    COUNT(*),
                    COALESCE(SUM(pago_efectivo), 0),
                    COALESCE(SUM(pago_tarjeta), 0)
             FROM ventas
             WHERE DATE(fecha) = DATE('now', 'localtime')",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        ).unwrap_or((0.0, 0, 0.0, 0.0));

    // Tickets abiertos ahora mismo
    let tickets_abiertos: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tickets WHERE estado = 'abierto'",
        [],
        |r| r.get(0),
    ).unwrap_or(0);

    // Mesas ocupadas ahora mismo
    let mesas_ocupadas: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mesas WHERE disponible = 0",
        [],
        |r| r.get(0),
    ).unwrap_or(0);

    // Producto más vendido hoy (por cantidad)
    let producto_mas_vendido: Option<String> = conn.query_row(
        "SELECT p.nombre
         FROM detalles_ticket dt
         JOIN tickets t  ON dt.ticket_id  = t.id
         JOIN productos p ON dt.producto_id = p.id
         WHERE t.estado = 'cerrado' AND DATE(t.fecha_cierre) = DATE('now', 'localtime')
         GROUP BY dt.producto_id
         ORDER BY SUM(dt.cantidad) DESC
         LIMIT 1",
        [],
        |r| r.get(0),
    ).ok();

    ApiResponse::ok(ResumenDia {
        total_ventas,
        cantidad_ventas,
        total_efectivo,
        total_tarjeta,
        tickets_abiertos,
        mesas_ocupadas,
        producto_mas_vendido,
    })
}

/// Lista ventas del período indicado.
///
/// # Parámetros
/// - `desde`: fecha inicial "YYYY-MM-DD" (requerido)
/// - `hasta`: fecha final "YYYY-MM-DD" (requerido)
#[tauri::command]
pub fn get_ventas(
    desde: String,
    hasta: String,
    state: State<AppState>,
) -> ApiResponse<Vec<Venta>> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut stmt = conn.prepare(
        "SELECT v.id, v.ticket_id, v.total, v.pago_efectivo, v.pago_tarjeta,
                v.fecha, v.usuario_id, u.nombre_usuario
         FROM ventas v
         LEFT JOIN usuarios u ON v.usuario_id = u.id
         WHERE DATE(v.fecha) BETWEEN ?1 AND ?2
         ORDER BY v.fecha DESC"
    ).unwrap();

    let ventas: Vec<Venta> = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok(Venta {
                id:             r.get(0)?,
                ticket_id:      r.get(1)?,
                total:          r.get(2)?,
                pago_efectivo:  r.get(3)?,
                pago_tarjeta:   r.get(4)?,
                fecha:          r.get(5)?,
                usuario_id:     r.get(6)?,
                usuario_nombre: r.get(7)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(ventas)
}

/// Ventas agrupadas por día en el período indicado.
/// Devuelve pares (fecha, total) para graficar en el frontend.
#[tauri::command]
pub fn get_ventas_por_dia(
    desde: String,
    hasta: String,
    state: State<AppState>,
) -> ApiResponse<Vec<serde_json::Value>> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut stmt = conn.prepare(
        "SELECT DATE(fecha) as dia, SUM(total) as total, COUNT(*) as cantidad
         FROM ventas
         WHERE DATE(fecha) BETWEEN ?1 AND ?2
         GROUP BY dia
         ORDER BY dia"
    ).unwrap();

    let datos: Vec<serde_json::Value> = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok(serde_json::json!({
                "fecha":    r.get::<_, String>(0)?,
                "total":    r.get::<_, f64>(1)?,
                "cantidad": r.get::<_, i64>(2)?,
            }))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(datos)
}

/// Productos más vendidos en el período, con cantidad total y monto.
#[tauri::command]
pub fn get_productos_top(
    desde:  String,
    hasta:  String,
    limite: Option<i64>,   // Default 10
    state:  State<AppState>,
) -> ApiResponse<Vec<serde_json::Value>> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let lim = limite.unwrap_or(10).min(50);

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut stmt = conn.prepare(&format!(
        "SELECT p.nombre,
                SUM(dt.cantidad) as total_cantidad,
                SUM(dt.subtotal) as total_monto
         FROM detalles_ticket dt
         JOIN tickets t   ON dt.ticket_id  = t.id
         JOIN productos p ON dt.producto_id = p.id
         WHERE t.estado = 'cerrado'
           AND DATE(t.fecha_cierre) BETWEEN ?1 AND ?2
         GROUP BY dt.producto_id
         ORDER BY total_cantidad DESC
         LIMIT {lim}"
    )).unwrap();

    let datos: Vec<serde_json::Value> = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok(serde_json::json!({
                "nombre":   r.get::<_, String>(0)?,
                "cantidad": r.get::<_, i64>(1)?,
                "monto":    r.get::<_, f64>(2)?,
            }))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(datos)
}
