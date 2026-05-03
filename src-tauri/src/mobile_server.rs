//! # Servidor HTTP local (`mobile_server`)
//!
//! Permite acceder al sistema desde cualquier celular en la misma red WiFi.
//!
//! ## Arquitectura
//! - Sirve la SPA Vue compilada (carpeta `dist/`)
//! - Expone una API REST JSON en `/api/...` para que el navegador
//!   del celular pueda operar igual que la app de escritorio
//!
//! ## Autenticación HTTP
//! Tokens UUID en memoria con TTL de 8 horas.
//! El login devuelve un token que el cliente envía en `X-Token`.

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use tiny_http::{Header, Request, Response, Server};
use serde_json::{json, Value};

use crate::db;
use crate::types::SessionUser;

// ─────────────────────────────────────────────────────────────────────────────
// Constantes
// ─────────────────────────────────────────────────────────────────────────────

pub const PORT: u16 = 7878;
const TOKEN_TTL: Duration = Duration::from_secs(8 * 3600);

// ─────────────────────────────────────────────────────────────────────────────
// Gestión de tokens de sesión HTTP
// ─────────────────────────────────────────────────────────────────────────────

struct TokenEntry {
    user:        SessionUser,
    last_access: Instant,
}

type TokenMap = Arc<Mutex<HashMap<String, TokenEntry>>>;

fn new_token_map() -> TokenMap {
    Arc::new(Mutex::new(HashMap::new()))
}

/// Genera un token único basado en tiempo + multiplicador primo.
fn gen_token() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{:x}{:x}{:x}", secs, nanos, secs.wrapping_mul(0x9e3779b9))
}

/// Valida el token y actualiza su tiempo de acceso. Retorna el usuario si es válido.
fn auth_token(tokens: &TokenMap, token: &str) -> Option<SessionUser> {
    if token.is_empty() { return None; }
    let mut map = tokens.lock().unwrap();
    if let Some(entry) = map.get_mut(token) {
        if entry.last_access.elapsed() < TOKEN_TTL {
            entry.last_access = Instant::now();
            return Some(entry.user.clone());
        }
        map.remove(token);
    }
    None
}

// ─────────────────────────────────────────────────────────────────────────────
// Punto de entrada público
// ─────────────────────────────────────────────────────────────────────────────

/// Inicia el servidor HTTP en un thread de fondo.
pub fn start(dist_path: PathBuf) {
    let tokens: TokenMap = new_token_map();

    // Thread de limpieza de tokens expirados cada 30 minutos
    {
        let t = Arc::clone(&tokens);
        thread::spawn(move || loop {
            thread::sleep(Duration::from_secs(1800));
            t.lock().unwrap().retain(|_, v| v.last_access.elapsed() < TOKEN_TTL);
        });
    }

    thread::spawn(move || {
        let addr = format!("0.0.0.0:{PORT}");
        let server = match Server::http(&addr) {
            Ok(s)  => s,
            Err(e) => {
                eprintln!("[MobileServer] Error al iniciar en {addr}: {e}");
                return;
            }
        };
        println!("[MobileServer] ✓ Escuchando en http://{addr}");

        for request in server.incoming_requests() {
            let tokens_ref = Arc::clone(&tokens);
            let dist_ref   = dist_path.clone();
            thread::spawn(move || {
                handle_request(request, tokens_ref, dist_ref);
            });
        }
    });
}

// ─────────────────────────────────────────────────────────────────────────────
// Router principal
// ─────────────────────────────────────────────────────────────────────────────

fn handle_request(mut request: Request, tokens: TokenMap, dist: PathBuf) {
    let method = request.method().as_str().to_uppercase();
    let url    = request.url().to_string();
    let path   = url.split('?').next().unwrap_or("/").to_string();

    // ── API REST ──────────────────────────────────────────────────────────────
    if path.starts_with("/api/") {
        // Leer body si es POST
        let body: Value = if method == "POST" {
            let mut s = String::new();
            request.as_reader().read_to_string(&mut s).unwrap_or(0);
            serde_json::from_str(&s).unwrap_or(Value::Null)
        } else {
            Value::Null
        };

        // Token: primero en header X-Token, luego en el body JSON
        let token = request
            .headers()
            .iter()
            .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case("x-token"))
            .map(|h| h.value.as_str().to_string())
            .or_else(|| body.get("token").and_then(|v| v.as_str()).map(String::from))
            .unwrap_or_default();

        let resp = route_api(&path, &method, &body, &token, &tokens);
        respond_json(request, resp);
        return;
    }

    // ── Archivos estáticos (SPA Vue) ──────────────────────────────────────────
    serve_static(request, &path, &dist);
}

// ─────────────────────────────────────────────────────────────────────────────
// Responder JSON — función auxiliar
// ─────────────────────────────────────────────────────────────────────────────

/// Serializa `value` como JSON y lo envía como respuesta HTTP.
fn respond_json(request: Request, value: Value) {
    use std::str::FromStr;
    let body = value.to_string();
    let ct   = Header::from_str("Content-Type: application/json; charset=utf-8").unwrap();
    let cors = Header::from_str("Access-Control-Allow-Origin: *").unwrap();
    let _    = request.respond(
        Response::from_string(body)
            .with_header(ct)
            .with_header(cors),
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Router de la API REST
// ─────────────────────────────────────────────────────────────────────────────

fn route_api(
    path:   &str,
    method: &str,
    body:   &Value,
    token:  &str,
    tokens: &TokenMap,
) -> Value {
    match (method, path) {
        // ── Auth ──────────────────────────────────────────────────────────────
        ("POST", "/api/login") => api_login(body, tokens),

        ("POST", "/api/logout") => {
            tokens.lock().unwrap().remove(token);
            json!({ "ok": true, "data": null, "message": "Sesión cerrada" })
        }

        ("GET", "/api/session") => {
            match auth_token(tokens, token) {
                Some(u) => json!({ "ok": true, "data": u, "message": "" }),
                None    => json!({ "ok": false, "data": null, "message": "Sin sesión activa" }),
            }
        }

        // ── Mesas ─────────────────────────────────────────────────────────────
        ("GET", "/api/mesas") => {
            require_auth(tokens, token, |_| api_get_mesas())
        }

        // ── Productos ─────────────────────────────────────────────────────────
        ("GET", "/api/productos") => {
            require_auth(tokens, token, |_| api_get_productos())
        }

        // ── Tickets ───────────────────────────────────────────────────────────
        ("GET", "/api/tickets") => {
            require_auth(tokens, token, |_| api_get_tickets())
        }

        ("POST", "/api/ticket/abrir") => {
            require_auth(tokens, token, |u| {
                let mesa_id = body.get("mesa_id").and_then(|v| v.as_i64());
                let notas   = body.get("notas").and_then(|v| v.as_str()).map(String::from);
                api_abrir_ticket(mesa_id, notas, u.id)
            })
        }

        ("POST", "/api/ticket/agregar") => {
            require_auth(tokens, token, |_| {
                let ticket_id   = body.get("ticket_id").and_then(|v| v.as_i64()).unwrap_or(0);
                let producto_id = body.get("producto_id").and_then(|v| v.as_i64()).unwrap_or(0);
                let cantidad    = body.get("cantidad").and_then(|v| v.as_i64()).unwrap_or(1);
                api_agregar_detalle(ticket_id, producto_id, cantidad)
            })
        }

        ("POST", "/api/ticket/actualizar") => {
            require_auth(tokens, token, |_| {
                let detalle_id = body.get("detalle_id").and_then(|v| v.as_i64()).unwrap_or(0);
                let cantidad   = body.get("cantidad").and_then(|v| v.as_i64()).unwrap_or(0);
                api_actualizar_detalle(detalle_id, cantidad)
            })
        }

        ("POST", "/api/ticket/cerrar") => {
            require_auth(tokens, token, |u| {
                let ticket_id     = body.get("ticket_id").and_then(|v| v.as_i64()).unwrap_or(0);
                let pago_efectivo = body.get("pago_efectivo").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let pago_tarjeta  = body.get("pago_tarjeta").and_then(|v| v.as_f64()).unwrap_or(0.0);
                api_cerrar_ticket(ticket_id, pago_efectivo, pago_tarjeta, u.id)
            })
        }

        ("POST", "/api/ticket/cancelar") => {
            require_auth(tokens, token, |u| {
                if u.rol != "admin" {
                    return json!({ "ok": false, "data": null, "message": "Solo el admin puede cancelar tickets." });
                }
                let ticket_id = body.get("ticket_id").and_then(|v| v.as_i64()).unwrap_or(0);
                api_cancelar_ticket(ticket_id)
            })
        }

        // Ticket individual — debe ir DESPUÉS de las rutas específicas de /ticket/
        ("GET", p) if p.starts_with("/api/ticket/") => {
            let id_str = p.trim_start_matches("/api/ticket/");
            let id: i64 = id_str.parse().unwrap_or(0);
            require_auth(tokens, token, |_| api_get_ticket(id))
        }

        // ── Dashboard ─────────────────────────────────────────────────────────
        ("GET", "/api/dashboard") => {
            require_auth(tokens, token, |_| api_dashboard())
        }

        // ── Ruta no encontrada ────────────────────────────────────────────────
        _ => json!({
            "ok": false,
            "data": null,
            "message": format!("Endpoint no encontrado: {method} {path}")
        }),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Helper: verificar autenticación antes de ejecutar handler
// ─────────────────────────────────────────────────────────────────────────────

fn require_auth<F>(tokens: &TokenMap, token: &str, handler: F) -> Value
where
    F: FnOnce(SessionUser) -> Value,
{
    match auth_token(tokens, token) {
        Some(u) => handler(u),
        None    => json!({
            "ok": false,
            "data": null,
            "message": "No autenticado. Iniciá sesión primero."
        }),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Handlers de la API
// ─────────────────────────────────────────────────────────────────────────────

fn api_login(body: &Value, tokens: &TokenMap) -> Value {
    let nombre_usuario = match body.get("nombre_usuario").and_then(|v| v.as_str()) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => return json!({ "ok": false, "data": null, "message": "Usuario requerido." }),
    };
    let contrasena = match body.get("contrasena").and_then(|v| v.as_str()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => return json!({ "ok": false, "data": null, "message": "Contraseña requerida." }),
    };

    let conn = match db::open() {
        Ok(c)  => c,
        Err(e) => return db_err(e),
    };

    let result = conn.query_row(
        "SELECT id, nombre_usuario, contrasena, rol, nombre_completo
         FROM usuarios WHERE nombre_usuario = ?1 AND activo = 1",
        rusqlite::params![nombre_usuario],
        |r| Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, Option<String>>(4)?,
        )),
    );

    let (id, uname, hash, rol, nombre_completo) = match result {
        Ok(u)  => u,
        Err(_) => return json!({ "ok": false, "data": null, "message": "Usuario o contraseña incorrectos." }),
    };

    if !bcrypt::verify(&contrasena, &hash).unwrap_or(false) {
        return json!({ "ok": false, "data": null, "message": "Usuario o contraseña incorrectos." });
    }

    let user  = SessionUser { id, nombre_usuario: uname, rol, nombre_completo };
    let token = gen_token();

    tokens.lock().unwrap().insert(token.clone(), TokenEntry {
        user: user.clone(),
        last_access: Instant::now(),
    });

    json!({
        "ok": true,
        "data": { "token": token, "user": user },
        "message": "Login exitoso"
    })
}

fn api_get_mesas() -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let mut stmt = conn.prepare(
        "SELECT m.id, m.nombre, m.disponible, m.capacidad,
                (SELECT t.id FROM tickets t
                 WHERE t.mesa_id = m.id AND t.estado = 'abierto' LIMIT 1)
         FROM mesas m ORDER BY m.nombre"
    ).unwrap();

    let mesas: Vec<Value> = stmt.query_map([], |r| {
        Ok(json!({
            "id":         r.get::<_, i64>(0)?,
            "nombre":     r.get::<_, String>(1)?,
            "disponible": r.get::<_, i64>(2)? == 1,
            "capacidad":  r.get::<_, Option<i64>>(3)?,
            "ticket_id":  r.get::<_, Option<i64>>(4)?,
        }))
    }).unwrap().filter_map(|r| r.ok()).collect();

    json!({ "ok": true, "data": mesas, "message": "" })
}

fn api_get_productos() -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let mut stmt = conn.prepare(
        "SELECT p.id, p.nombre, p.descripcion, p.precio, p.cantidad,
                p.codigo_barras, p.codigo_manualmente, p.categoria_id, c.nombre
         FROM productos p
         LEFT JOIN categorias c ON p.categoria_id = c.id
         WHERE p.activo = 1 ORDER BY p.nombre"
    ).unwrap();

    let productos: Vec<Value> = stmt.query_map([], |r| {
        Ok(json!({
            "id":                 r.get::<_, i64>(0)?,
            "nombre":             r.get::<_, String>(1)?,
            "descripcion":        r.get::<_, Option<String>>(2)?,
            "precio":             r.get::<_, f64>(3)?,
            "cantidad":           r.get::<_, i64>(4)?,
            "codigo_barras":      r.get::<_, String>(5)?,
            "codigo_manualmente": r.get::<_, Option<String>>(6)?,
            "categoria_id":       r.get::<_, Option<i64>>(7)?,
            "categoria_nombre":   r.get::<_, Option<String>>(8)?,
            "activo":             true,
        }))
    }).unwrap().filter_map(|r| r.ok()).collect();

    json!({ "ok": true, "data": productos, "message": "" })
}

fn api_get_ticket(id: i64) -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let ticket = conn.query_row(
        "SELECT t.id, t.mesa_id, m.nombre, t.fecha_creacion, t.fecha_cierre,
                t.total, t.estado, t.usuario_id, u.nombre_usuario, t.notas
         FROM tickets t
         LEFT JOIN mesas    m ON t.mesa_id    = m.id
         LEFT JOIN usuarios u ON t.usuario_id = u.id
         WHERE t.id = ?1",
        rusqlite::params![id],
        |r| Ok(json!({
            "id":             r.get::<_, i64>(0)?,
            "mesa_id":        r.get::<_, Option<i64>>(1)?,
            "mesa_nombre":    r.get::<_, Option<String>>(2)?,
            "fecha_creacion": r.get::<_, String>(3)?,
            "fecha_cierre":   r.get::<_, Option<String>>(4)?,
            "total":          r.get::<_, f64>(5)?,
            "estado":         r.get::<_, String>(6)?,
            "usuario_id":     r.get::<_, Option<i64>>(7)?,
            "usuario_nombre": r.get::<_, Option<String>>(8)?,
            "notas":          r.get::<_, Option<String>>(9)?,
        })),
    );

    let mut ticket_val = match ticket {
        Ok(v)  => v,
        Err(_) => return json!({ "ok": false, "data": null, "message": "Ticket no encontrado." }),
    };

    // Cargar detalles del ticket
    let mut stmt = conn.prepare(
        "SELECT dt.id, dt.ticket_id, dt.producto_id, p.nombre,
                dt.cantidad, dt.precio_unitario, dt.subtotal
         FROM detalles_ticket dt
         JOIN productos p ON dt.producto_id = p.id
         WHERE dt.ticket_id = ?1 ORDER BY dt.id"
    ).unwrap();

    let detalles: Vec<Value> = stmt.query_map(rusqlite::params![id], |r| {
        Ok(json!({
            "id":              r.get::<_, i64>(0)?,
            "ticket_id":       r.get::<_, i64>(1)?,
            "producto_id":     r.get::<_, i64>(2)?,
            "producto_nombre": r.get::<_, String>(3)?,
            "cantidad":        r.get::<_, i64>(4)?,
            "precio_unitario": r.get::<_, f64>(5)?,
            "subtotal":        r.get::<_, f64>(6)?,
        }))
    }).unwrap().filter_map(|r| r.ok()).collect();

    ticket_val["detalles"] = json!(detalles);
    json!({ "ok": true, "data": ticket_val, "message": "" })
}

fn api_get_tickets() -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let mut stmt = conn.prepare(
        "SELECT t.id, t.mesa_id, m.nombre, t.total, t.estado, t.fecha_creacion
         FROM tickets t
         LEFT JOIN mesas m ON t.mesa_id = m.id
         WHERE t.estado = 'abierto'
         ORDER BY t.fecha_creacion DESC"
    ).unwrap();

    let tickets: Vec<Value> = stmt.query_map([], |r| {
        Ok(json!({
            "id":             r.get::<_, i64>(0)?,
            "mesa_id":        r.get::<_, Option<i64>>(1)?,
            "mesa_nombre":    r.get::<_, Option<String>>(2)?,
            "total":          r.get::<_, f64>(3)?,
            "estado":         r.get::<_, String>(4)?,
            "fecha_creacion": r.get::<_, String>(5)?,
        }))
    }).unwrap().filter_map(|r| r.ok()).collect();

    json!({ "ok": true, "data": tickets, "message": "" })
}

fn api_abrir_ticket(mesa_id: Option<i64>, notas: Option<String>, usuario_id: i64) -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    if let Some(mid) = mesa_id {
        let ocupada: i64 = conn.query_row(
            "SELECT COUNT(*) FROM tickets WHERE mesa_id = ?1 AND estado = 'abierto'",
            rusqlite::params![mid],
            |r| r.get(0),
        ).unwrap_or(0);

        if ocupada > 0 {
            return json!({ "ok": false, "data": null, "message": "Esa mesa ya tiene un ticket abierto." });
        }

        conn.execute(
            "UPDATE mesas SET disponible = 0 WHERE id = ?1",
            rusqlite::params![mid],
        ).unwrap();
    }

    conn.execute(
        "INSERT INTO tickets (mesa_id, fecha_creacion, total, estado, usuario_id, notas)
         VALUES (?1, datetime('now','localtime'), 0, 'abierto', ?2, ?3)",
        rusqlite::params![mesa_id, usuario_id, notas],
    ).unwrap();

    json!({ "ok": true, "data": conn.last_insert_rowid(), "message": "" })
}

fn api_agregar_detalle(ticket_id: i64, producto_id: i64, cantidad: i64) -> Value {
    if cantidad < 1 {
        return json!({ "ok": false, "data": null, "message": "La cantidad debe ser mayor a cero." });
    }

    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    // Verificar que el ticket está abierto
    let estado: String = match conn.query_row(
        "SELECT estado FROM tickets WHERE id = ?1",
        rusqlite::params![ticket_id],
        |r| r.get(0),
    ) {
        Ok(e)  => e,
        Err(_) => return json!({ "ok": false, "data": null, "message": "Ticket no encontrado." }),
    };

    if estado != "abierto" {
        return json!({ "ok": false, "data": null, "message": "El ticket no está abierto." });
    }

    // Obtener precio y stock del producto
    let (precio, stock): (f64, i64) = match conn.query_row(
        "SELECT precio, cantidad FROM productos WHERE id = ?1 AND activo = 1",
        rusqlite::params![producto_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ) {
        Ok(p)  => p,
        Err(_) => return json!({ "ok": false, "data": null, "message": "Producto no encontrado o inactivo." }),
    };

    if stock > 0 && cantidad > stock {
        return json!({
            "ok": false, "data": null,
            "message": format!("Stock insuficiente. Disponible: {stock}.")
        });
    }

    let subtotal = precio * cantidad as f64;

    // Upsert: si ya existe el producto en el ticket, sumar cantidades
    let existente: Option<i64> = conn.query_row(
        "SELECT id FROM detalles_ticket WHERE ticket_id = ?1 AND producto_id = ?2",
        rusqlite::params![ticket_id, producto_id],
        |r| r.get(0),
    ).ok();

    if let Some(did) = existente {
        conn.execute(
            "UPDATE detalles_ticket
             SET cantidad = cantidad + ?1, subtotal = subtotal + ?2
             WHERE id = ?3",
            rusqlite::params![cantidad, subtotal, did],
        ).unwrap();
    } else {
        conn.execute(
            "INSERT INTO detalles_ticket (ticket_id, producto_id, cantidad, precio_unitario, subtotal)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![ticket_id, producto_id, cantidad, precio, subtotal],
        ).unwrap();
    }

    recalcular_total(&conn, ticket_id);
    json!({ "ok": true, "data": null, "message": "" })
}

fn api_actualizar_detalle(detalle_id: i64, cantidad: i64) -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let (ticket_id, precio): (i64, f64) = match conn.query_row(
        "SELECT ticket_id, precio_unitario FROM detalles_ticket WHERE id = ?1",
        rusqlite::params![detalle_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ) {
        Ok(v)  => v,
        Err(_) => return json!({ "ok": false, "data": null, "message": "Detalle no encontrado." }),
    };

    if cantidad <= 0 {
        conn.execute(
            "DELETE FROM detalles_ticket WHERE id = ?1",
            rusqlite::params![detalle_id],
        ).unwrap();
    } else {
        conn.execute(
            "UPDATE detalles_ticket SET cantidad = ?1, subtotal = ?2 WHERE id = ?3",
            rusqlite::params![cantidad, precio * cantidad as f64, detalle_id],
        ).unwrap();
    }

    recalcular_total(&conn, ticket_id);
    json!({ "ok": true, "data": null, "message": "" })
}

fn api_cerrar_ticket(
    ticket_id:     i64,
    pago_efectivo: f64,
    pago_tarjeta:  f64,
    usuario_id:    i64,
) -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let (estado, total, mesa_id): (String, f64, Option<i64>) = match conn.query_row(
        "SELECT estado, total, mesa_id FROM tickets WHERE id = ?1",
        rusqlite::params![ticket_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    ) {
        Ok(t)  => t,
        Err(_) => return json!({ "ok": false, "data": null, "message": "Ticket no encontrado." }),
    };

    if estado != "abierto" {
        return json!({ "ok": false, "data": null, "message": "El ticket no está abierto." });
    }
    if total == 0.0 {
        return json!({ "ok": false, "data": null, "message": "El ticket está vacío." });
    }

    let pagado = pago_efectivo + pago_tarjeta;
    if pagado < total - 0.01 {
        return json!({
            "ok": false, "data": null,
            "message": format!("Pago insuficiente. Total: ${total:.2}, recibido: ${pagado:.2}.")
        });
    }

    // Registrar la venta
    conn.execute(
        "INSERT INTO ventas (ticket_id, total, pago_efectivo, pago_tarjeta, fecha, usuario_id)
         VALUES (?1, ?2, ?3, ?4, datetime('now','localtime'), ?5)",
        rusqlite::params![ticket_id, total, pago_efectivo, pago_tarjeta, usuario_id],
    ).unwrap();

    // Descontar stock de cada producto
    let mut stmt = conn.prepare(
        "SELECT producto_id, cantidad FROM detalles_ticket WHERE ticket_id = ?1"
    ).unwrap();
    let items: Vec<(i64, i64)> = stmt
        .query_map(rusqlite::params![ticket_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .filter_map(|r| r.ok())
        .collect();

    for (pid, cant) in items {
        conn.execute(
            "UPDATE productos SET cantidad = MAX(0, cantidad - ?1) WHERE id = ?2",
            rusqlite::params![cant, pid],
        ).unwrap();
    }

    // Liberar la mesa
    if let Some(mid) = mesa_id {
        conn.execute(
            "UPDATE mesas SET disponible = 1 WHERE id = ?1",
            rusqlite::params![mid],
        ).unwrap();
    }

    // Cerrar el ticket
    conn.execute(
        "UPDATE tickets SET estado = 'cerrado', fecha_cierre = datetime('now','localtime') WHERE id = ?1",
        rusqlite::params![ticket_id],
    ).unwrap();

    json!({ "ok": true, "data": null, "message": "Ticket cerrado correctamente." })
}

fn api_cancelar_ticket(ticket_id: i64) -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let (estado, mesa_id): (String, Option<i64>) = match conn.query_row(
        "SELECT estado, mesa_id FROM tickets WHERE id = ?1",
        rusqlite::params![ticket_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ) {
        Ok(t)  => t,
        Err(_) => return json!({ "ok": false, "data": null, "message": "Ticket no encontrado." }),
    };

    if estado != "abierto" {
        return json!({ "ok": false, "data": null, "message": "El ticket no está abierto." });
    }

    if let Some(mid) = mesa_id {
        conn.execute(
            "UPDATE mesas SET disponible = 1 WHERE id = ?1",
            rusqlite::params![mid],
        ).unwrap();
    }

    conn.execute(
        "UPDATE tickets SET estado = 'cancelado', fecha_cierre = datetime('now','localtime') WHERE id = ?1",
        rusqlite::params![ticket_id],
    ).unwrap();

    json!({ "ok": true, "data": null, "message": "Ticket cancelado." })
}

fn api_dashboard() -> Value {
    let conn = match db::open() { Ok(c) => c, Err(e) => return db_err(e) };

    let (total, cantidad, efectivo, tarjeta): (f64, i64, f64, f64) = conn.query_row(
        "SELECT COALESCE(SUM(total),0), COUNT(*),
                COALESCE(SUM(pago_efectivo),0), COALESCE(SUM(pago_tarjeta),0)
         FROM ventas
         WHERE DATE(fecha) = DATE('now','localtime')",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    ).unwrap_or((0.0, 0, 0.0, 0.0));

    let tickets_abiertos: i64 = conn.query_row(
        "SELECT COUNT(*) FROM tickets WHERE estado = 'abierto'",
        [], |r| r.get(0),
    ).unwrap_or(0);

    let mesas_ocupadas: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mesas WHERE disponible = 0",
        [], |r| r.get(0),
    ).unwrap_or(0);

    json!({
        "ok": true,
        "data": {
            "total_ventas":     total,
            "cantidad_ventas":  cantidad,
            "total_efectivo":   efectivo,
            "total_tarjeta":    tarjeta,
            "tickets_abiertos": tickets_abiertos,
            "mesas_ocupadas":   mesas_ocupadas,
            "producto_mas_vendido": null,
        },
        "message": ""
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Helpers internos
// ─────────────────────────────────────────────────────────────────────────────

/// Recalcula el total de un ticket sumando sus detalles.
fn recalcular_total(conn: &rusqlite::Connection, ticket_id: i64) {
    conn.execute(
        "UPDATE tickets
         SET total = (
             SELECT COALESCE(SUM(subtotal), 0)
             FROM detalles_ticket
             WHERE ticket_id = ?1
         )
         WHERE id = ?1",
        rusqlite::params![ticket_id],
    ).unwrap();
}

/// Formatea un error de DB como respuesta JSON de error.
fn db_err(e: rusqlite::Error) -> Value {
    json!({
        "ok": false,
        "data": null,
        "message": format!("Error de base de datos: {e}")
    })
}

// ─────────────────────────────────────────────────────────────────────────────
// Servir archivos estáticos (SPA Vue)
// ─────────────────────────────────────────────────────────────────────────────

fn serve_static(request: Request, path: &str, dist: &PathBuf) {
    use std::str::FromStr;

    let file_path = if path == "/" {
        dist.join("index.html")
    } else {
        let clean     = path.trim_start_matches('/');
        let candidate = dist.join(clean);
        // Prevenir path traversal
        if candidate.starts_with(dist) { candidate } else { dist.join("index.html") }
    };

    let (content, mime) = if file_path.exists() && file_path.is_file() {
        (std::fs::read(&file_path).unwrap_or_default(), mime_type(&file_path))
    } else {
        // Fallback SPA: rutas Vue como /mesas, /ticket/3, etc.
        (std::fs::read(dist.join("index.html")).unwrap_or_default(),
         "text/html; charset=utf-8".to_string())
    };

    let ct   = Header::from_str(&format!("Content-Type: {mime}")).unwrap();
    let cors = Header::from_str("Access-Control-Allow-Origin: *").unwrap();
    let _    = request.respond(Response::from_data(content).with_header(ct).with_header(cors));
}

fn mime_type(path: &PathBuf) -> String {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html")        => "text/html; charset=utf-8",
        Some("js")          => "application/javascript",
        Some("css")         => "text/css",
        Some("json")        => "application/json",
        Some("ico")         => "image/x-icon",
        Some("png")         => "image/png",
        Some("jpg"|"jpeg")  => "image/jpeg",
        Some("svg")         => "image/svg+xml",
        Some("woff")        => "font/woff",
        Some("woff2")       => "font/woff2",
        _                   => "application/octet-stream",
    }.to_string()
}
