//! # Módulo de tickets (`tickets`)
//!
//! Gestión completa del flujo de atención:
//! Mesa → Ticket → Detalles → Cierre → Venta registrada
//!
//! ## Flujo principal
//! 1. Operador abre un ticket para una mesa (`abrir_ticket`)
//! 2. Agrega productos al ticket (`agregar_detalle`)
//! 3. Puede modificar cantidades o eliminar ítems
//! 4. Cierra el ticket con método de pago (`cerrar_ticket`)
//!    → Se registra la venta, se actualiza el stock, se libera la mesa

use tauri::State;
use chrono::Local;

use crate::auth::AppState;
use crate::db;
use crate::types::{ApiResponse, DetalleInput, DetalleTicket, Mesa, Ticket};

// ─────────────────────────────────────────────────────────────────────────────
// Mesas
// ─────────────────────────────────────────────────────────────────────────────

/// Lista todas las mesas con su estado actual.
/// Si una mesa tiene ticket abierto, incluye el ID del ticket.
#[tauri::command]
pub fn get_mesas(state: State<AppState>) -> ApiResponse<Vec<Mesa>> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut stmt = conn.prepare(
        "SELECT m.id, m.nombre, m.disponible, m.capacidad,
                (SELECT t.id FROM tickets t
                 WHERE t.mesa_id = m.id AND t.estado = 'abierto'
                 LIMIT 1) as ticket_id
         FROM mesas m
         ORDER BY m.nombre"
    ).unwrap();

    let mesas: Vec<Mesa> = stmt
        .query_map([], |r| {
            Ok(Mesa {
                id:        r.get(0)?,
                nombre:    r.get(1)?,
                disponible: r.get::<_, i64>(2)? == 1,
                capacidad: r.get(3)?,
                ticket_id: r.get(4)?,
            })
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    ApiResponse::ok(mesas)
}

/// Crea una nueva mesa. Solo admin.
#[tauri::command]
pub fn crear_mesa(
    nombre:    String,
    capacidad: Option<i64>,
    state:     State<AppState>,
) -> ApiResponse<Mesa> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let nombre = nombre.trim().to_string();
    if nombre.is_empty() {
        return ApiResponse::err("El nombre de la mesa es requerido.");
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    match conn.execute(
        "INSERT INTO mesas (nombre, disponible, capacidad) VALUES (?1, 1, ?2)",
        rusqlite::params![nombre, capacidad],
    ) {
        Ok(_) => {
            let id = conn.last_insert_rowid();
            ApiResponse::ok(Mesa { id, nombre, disponible: true, capacidad, ticket_id: None })
        }
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                ApiResponse::err("Ya existe una mesa con ese nombre.")
            } else {
                ApiResponse::err(&format!("Error al crear mesa: {e}"))
            }
        }
    }
}

/// Elimina una mesa. No se puede eliminar si tiene un ticket abierto.
#[tauri::command]
pub fn eliminar_mesa(id: i64, state: State<AppState>) -> ApiResponse<()> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Verificar que no haya tickets abiertos en esta mesa
    let tickets_abiertos: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tickets WHERE mesa_id = ?1 AND estado = 'abierto'",
        rusqlite::params![id],
        |r| r.get(0),
    ).unwrap_or(0);

    if tickets_abiertos > 0 {
        return ApiResponse::err("No se puede eliminar una mesa con tickets abiertos.");
    }

    conn.execute("DELETE FROM mesas WHERE id = ?1", rusqlite::params![id]).unwrap();
    ApiResponse::ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// Tickets
// ─────────────────────────────────────────────────────────────────────────────

/// Obtiene un ticket específico con todos sus detalles.
#[tauri::command]
pub fn get_ticket(id: i64, state: State<AppState>) -> ApiResponse<Ticket> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Datos del ticket
    let ticket = conn.query_row(
        "SELECT t.id, t.mesa_id, m.nombre, t.fecha_creacion, t.fecha_cierre,
                t.total, t.estado, t.usuario_id, u.nombre_usuario, t.notas
         FROM tickets t
         LEFT JOIN mesas m    ON t.mesa_id   = m.id
         LEFT JOIN usuarios u ON t.usuario_id = u.id
         WHERE t.id = ?1",
        rusqlite::params![id],
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, f64>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, Option<i64>>(7)?,
                r.get::<_, Option<String>>(8)?,
                r.get::<_, Option<String>>(9)?,
            ))
        },
    );

    let (tid, mesa_id, mesa_nombre, fecha_creacion, fecha_cierre,
         total, estado, usuario_id, usuario_nombre, notas) = match ticket {
        Ok(t)  => t,
        Err(_) => return ApiResponse::err("Ticket no encontrado."),
    };

    // Detalles del ticket
    let detalles = cargar_detalles(&conn, tid);

    ApiResponse::ok(Ticket {
        id: tid, mesa_id, mesa_nombre, fecha_creacion, fecha_cierre,
        total, estado, usuario_id, usuario_nombre, notas, detalles,
    })
}

/// Lista tickets filtrados por estado y/o fecha.
#[tauri::command]
pub fn get_tickets(
    estado: Option<String>,   // "abierto" | "cerrado" | "cancelado" | None (todos)
    fecha:  Option<String>,   // "YYYY-MM-DD" — filtra por fecha de creación
    state:  State<AppState>,
) -> ApiResponse<Vec<Ticket>> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let mut conditions = vec!["1=1".to_string()];
    if let Some(ref e) = estado {
        conditions.push(format!("t.estado = '{e}'"));
    }
    if let Some(ref f) = fecha {
        conditions.push(format!("DATE(t.fecha_creacion) = '{f}'"));
    }
    let where_clause = conditions.join(" AND ");

    let query = format!(
        "SELECT t.id, t.mesa_id, m.nombre, t.fecha_creacion, t.fecha_cierre,
                t.total, t.estado, t.usuario_id, u.nombre_usuario, t.notas
         FROM tickets t
         LEFT JOIN mesas m    ON t.mesa_id   = m.id
         LEFT JOIN usuarios u ON t.usuario_id = u.id
         WHERE {where_clause}
         ORDER BY t.fecha_creacion DESC
         LIMIT 200"
    );

    let mut stmt = conn.prepare(&query).unwrap();
    let tickets: Vec<Ticket> = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, f64>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, Option<i64>>(7)?,
                r.get::<_, Option<String>>(8)?,
                r.get::<_, Option<String>>(9)?,
            ))
        })
        .unwrap()
        .filter_map(|r| r.ok())
        .map(|(tid, mesa_id, mesa_nombre, fecha_creacion, fecha_cierre,
               total, estado, usuario_id, usuario_nombre, notas)| {
            let detalles = cargar_detalles(&conn, tid);
            Ticket { id: tid, mesa_id, mesa_nombre, fecha_creacion, fecha_cierre,
                     total, estado, usuario_id, usuario_nombre, notas, detalles }
        })
        .collect();

    ApiResponse::ok(tickets)
}

/// Abre un nuevo ticket para una mesa.
/// Si la mesa ya tiene un ticket abierto, devuelve error.
#[tauri::command]
pub fn abrir_ticket(
    mesa_id: Option<i64>,
    notas:   Option<String>,
    state:   State<AppState>,
) -> ApiResponse<i64> {
    let user = match state.require_auth() {
        Ok(u)  => u,
        Err(e) => return ApiResponse::err(&e),
    };

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Verificar que la mesa no tenga ya un ticket abierto
    if let Some(mid) = mesa_id {
        let ocupada: i64 = conn.query_row(
            "SELECT COUNT(*) FROM tickets WHERE mesa_id = ?1 AND estado = 'abierto'",
            rusqlite::params![mid],
            |r| r.get(0),
        ).unwrap_or(0);

        if ocupada > 0 {
            return ApiResponse::err("Esa mesa ya tiene un ticket abierto.");
        }

        // Marcar la mesa como ocupada
        conn.execute(
            "UPDATE mesas SET disponible = 0 WHERE id = ?1",
            rusqlite::params![mid],
        ).unwrap();
    }

    conn.execute(
        "INSERT INTO tickets (mesa_id, fecha_creacion, total, estado, usuario_id, notas)
         VALUES (?1, ?2, 0, 'abierto', ?3, ?4)",
        rusqlite::params![
            mesa_id,
            Local::now().to_rfc3339(),
            user.id,
            notas,
        ],
    ).unwrap();

    ApiResponse::ok(conn.last_insert_rowid())
}

/// Agrega un ítem al ticket o incrementa su cantidad si ya existe.
#[tauri::command]
pub fn agregar_detalle(
    ticket_id: i64,
    detalle:   DetalleInput,
    state:     State<AppState>,
) -> ApiResponse<()> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Verificar que el ticket esté abierto
    let estado: String = match conn.query_row(
        "SELECT estado FROM tickets WHERE id = ?1",
        rusqlite::params![ticket_id],
        |r| r.get(0),
    ) {
        Ok(e)  => e,
        Err(_) => return ApiResponse::err("Ticket no encontrado."),
    };

    if estado != "abierto" {
        return ApiResponse::err("Solo se pueden modificar tickets abiertos.");
    }

    // Obtener precio actual del producto
    let (precio, stock): (f64, i64) = match conn.query_row(
        "SELECT precio, cantidad FROM productos WHERE id = ?1 AND activo = 1",
        rusqlite::params![detalle.producto_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ) {
        Ok(p)  => p,
        Err(_) => return ApiResponse::err("Producto no encontrado o inactivo."),
    };

    if detalle.cantidad < 1 {
        return ApiResponse::err("La cantidad debe ser mayor a cero.");
    }

    // Verificar stock (si el producto lo maneja)
    if stock > 0 && detalle.cantidad > stock {
        return ApiResponse::err(&format!(
            "Stock insuficiente. Disponible: {stock}, solicitado: {}.", detalle.cantidad
        ));
    }

    let subtotal = precio * detalle.cantidad as f64;

    // Upsert: si el producto ya está en el ticket, sumar cantidad
    let existente: Option<i64> = conn.query_row(
        "SELECT id FROM detalles_ticket WHERE ticket_id = ?1 AND producto_id = ?2",
        rusqlite::params![ticket_id, detalle.producto_id],
        |r| r.get(0),
    ).ok();

    if let Some(detalle_id) = existente {
        conn.execute(
            "UPDATE detalles_ticket
             SET cantidad = cantidad + ?1, subtotal = subtotal + ?2
             WHERE id = ?3",
            rusqlite::params![detalle.cantidad, subtotal, detalle_id],
        ).unwrap();
    } else {
        conn.execute(
            "INSERT INTO detalles_ticket
             (ticket_id, producto_id, cantidad, precio_unitario, subtotal)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                ticket_id,
                detalle.producto_id,
                detalle.cantidad,
                precio,
                subtotal,
            ],
        ).unwrap();
    }

    // Recalcular total del ticket
    recalcular_total(&conn, ticket_id);

    ApiResponse::ok(())
}

/// Actualiza la cantidad de un ítem en el ticket.
/// Si la cantidad es 0, elimina el ítem.
#[tauri::command]
pub fn actualizar_detalle(
    detalle_id: i64,
    cantidad:   i64,
    state:      State<AppState>,
) -> ApiResponse<()> {
    if let Err(e) = state.require_auth() {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    if cantidad <= 0 {
        // Eliminar el ítem
        let ticket_id: i64 = conn.query_row(
            "SELECT ticket_id FROM detalles_ticket WHERE id = ?1",
            rusqlite::params![detalle_id],
            |r| r.get(0),
        ).unwrap();

        conn.execute(
            "DELETE FROM detalles_ticket WHERE id = ?1",
            rusqlite::params![detalle_id],
        ).unwrap();

        recalcular_total(&conn, ticket_id);
    } else {
        // Actualizar cantidad y subtotal
        let precio: f64 = conn.query_row(
            "SELECT precio_unitario FROM detalles_ticket WHERE id = ?1",
            rusqlite::params![detalle_id],
            |r| r.get(0),
        ).unwrap();

        let ticket_id: i64 = conn.query_row(
            "SELECT ticket_id FROM detalles_ticket WHERE id = ?1",
            rusqlite::params![detalle_id],
            |r| r.get(0),
        ).unwrap();

        conn.execute(
            "UPDATE detalles_ticket SET cantidad = ?1, subtotal = ?2 WHERE id = ?3",
            rusqlite::params![cantidad, precio * cantidad as f64, detalle_id],
        ).unwrap();

        recalcular_total(&conn, ticket_id);
    }

    ApiResponse::ok(())
}

/// Cierra un ticket y registra la venta.
///
/// # Proceso
/// 1. Verifica que el ticket esté abierto y tenga ítems
/// 2. Registra la venta en la tabla `ventas`
/// 3. Descuenta el stock de cada producto
/// 4. Libera la mesa
/// 5. Cierra el ticket
#[tauri::command]
pub fn cerrar_ticket(
    ticket_id:     i64,
    pago_efectivo: f64,
    pago_tarjeta:  f64,
    state:         State<AppState>,
) -> ApiResponse<()> {
    let user = match state.require_auth() {
        Ok(u)  => u,
        Err(e) => return ApiResponse::err(&e),
    };

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    // Verificar estado y total del ticket
    let (estado, total, mesa_id): (String, f64, Option<i64>) = match conn.query_row(
        "SELECT estado, total, mesa_id FROM tickets WHERE id = ?1",
        rusqlite::params![ticket_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    ) {
        Ok(t)  => t,
        Err(_) => return ApiResponse::err("Ticket no encontrado."),
    };

    if estado != "abierto" {
        return ApiResponse::err("Solo se pueden cerrar tickets abiertos.");
    }

    if total == 0.0 {
        return ApiResponse::err("El ticket está vacío. Agregá productos antes de cerrar.");
    }

    let pago_total = pago_efectivo + pago_tarjeta;
    if (pago_total - total).abs() > 0.01 && pago_total < total {
        return ApiResponse::err(&format!(
            "El pago (${pago_total:.2}) no cubre el total (${total:.2})."
        ));
    }

    // 1. Registrar la venta
    conn.execute(
        "INSERT INTO ventas (ticket_id, total, pago_efectivo, pago_tarjeta, fecha, usuario_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![
            ticket_id,
            total,
            pago_efectivo,
            pago_tarjeta,
            Local::now().to_rfc3339(),
            user.id,
        ],
    ).unwrap();

    // 2. Descontar stock de cada producto
    let detalles = cargar_detalles(&conn, ticket_id);
    for d in &detalles {
        conn.execute(
            "UPDATE productos SET cantidad = MAX(0, cantidad - ?1) WHERE id = ?2",
            rusqlite::params![d.cantidad, d.producto_id],
        ).unwrap();
    }

    // 3. Liberar la mesa
    if let Some(mid) = mesa_id {
        conn.execute(
            "UPDATE mesas SET disponible = 1 WHERE id = ?1",
            rusqlite::params![mid],
        ).unwrap();
    }

    // 4. Cerrar el ticket
    conn.execute(
        "UPDATE tickets SET estado = 'cerrado', fecha_cierre = ?1 WHERE id = ?2",
        rusqlite::params![Local::now().to_rfc3339(), ticket_id],
    ).unwrap();

    ApiResponse::ok(())
}

/// Cancela un ticket sin registrar venta. Solo admin.
#[tauri::command]
pub fn cancelar_ticket(ticket_id: i64, state: State<AppState>) -> ApiResponse<()> {
    if let Err(e) = state.require_role("admin") {
        return ApiResponse::err(&e);
    }

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return ApiResponse::err(&format!("Error de DB: {e}")),
    };

    let (estado, mesa_id): (String, Option<i64>) = match conn.query_row(
        "SELECT estado, mesa_id FROM tickets WHERE id = ?1",
        rusqlite::params![ticket_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ) {
        Ok(t)  => t,
        Err(_) => return ApiResponse::err("Ticket no encontrado."),
    };

    if estado != "abierto" {
        return ApiResponse::err("Solo se pueden cancelar tickets abiertos.");
    }

    // Liberar la mesa
    if let Some(mid) = mesa_id {
        conn.execute(
            "UPDATE mesas SET disponible = 1 WHERE id = ?1",
            rusqlite::params![mid],
        ).unwrap();
    }

    conn.execute(
        "UPDATE tickets SET estado = 'cancelado', fecha_cierre = ?1 WHERE id = ?2",
        rusqlite::params![Local::now().to_rfc3339(), ticket_id],
    ).unwrap();

    ApiResponse::ok(())
}

// ─────────────────────────────────────────────────────────────────────────────
// Helpers internos (no expuestos como comandos)
// ─────────────────────────────────────────────────────────────────────────────

/// Carga todos los detalles de un ticket con nombre de producto.
fn cargar_detalles(conn: &rusqlite::Connection, ticket_id: i64) -> Vec<DetalleTicket> {
    let mut stmt = conn.prepare(
        "SELECT dt.id, dt.ticket_id, dt.producto_id, p.nombre,
                dt.cantidad, dt.precio_unitario, dt.subtotal
         FROM detalles_ticket dt
         JOIN productos p ON dt.producto_id = p.id
         WHERE dt.ticket_id = ?1
         ORDER BY dt.id"
    ).unwrap();

    stmt.query_map(rusqlite::params![ticket_id], |r| {
        Ok(DetalleTicket {
            id:              r.get(0)?,
            ticket_id:       r.get(1)?,
            producto_id:     r.get(2)?,
            producto_nombre: r.get(3)?,
            cantidad:        r.get(4)?,
            precio_unitario: r.get(5)?,
            subtotal:        r.get(6)?,
        })
    })
    .unwrap()
    .filter_map(|r| r.ok())
    .collect()
}

/// Recalcula el total de un ticket sumando todos sus detalles.
/// Se llama después de cada modificación de detalles.
fn recalcular_total(conn: &rusqlite::Connection, ticket_id: i64) {
    conn.execute(
        "UPDATE tickets
         SET total = (SELECT COALESCE(SUM(subtotal), 0) FROM detalles_ticket WHERE ticket_id = ?1)
         WHERE id = ?1",
        rusqlite::params![ticket_id],
    ).unwrap();
}
