//! # Tipos compartidos del backend (`types`)
//!
//! Define las estructuras de datos que se serializan como respuesta JSON
//! a los comandos Tauri. El frontend recibe estos datos directamente.
//!
//! ## Convención de nomenclatura
//! Los campos usan `snake_case` en Rust. Tauri los serializa en `camelCase`
//! para el frontend por defecto (configurado en `lib.rs`).

use serde::{Deserialize, Serialize};

// ─────────────────────────────────────────────────────────────────────────────
// Respuesta genérica de la API
// ─────────────────────────────────────────────────────────────────────────────

/// Envuelve todas las respuestas de comandos Tauri.
///
/// El frontend siempre recibe `{ ok, data, message }`.
/// Si `ok` es `false`, `data` es `null` y `message` contiene el error.
#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub ok:      bool,
    pub data:    Option<T>,
    pub message: String,
}

impl<T: Serialize> ApiResponse<T> {
    /// Respuesta exitosa con datos.
    pub fn ok(data: T) -> Self {
        ApiResponse { ok: true, data: Some(data), message: String::new() }
    }

    /// Respuesta exitosa con mensaje personalizado y sin datos adicionales.
    pub fn ok_msg(data: T, msg: &str) -> Self {
        ApiResponse { ok: true, data: Some(data), message: msg.to_string() }
    }

    /// Error con mensaje descriptivo.
    pub fn err(msg: &str) -> Self {
        ApiResponse { ok: false, data: None, message: msg.to_string() }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Usuarios
// ─────────────────────────────────────────────────────────────────────────────

/// Usuario activo en la sesión (nunca incluye la contraseña).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionUser {
    pub id:              i64,
    pub nombre_usuario:  String,
    pub rol:             String,   // "admin" | "vendedor"
    pub nombre_completo: Option<String>,
}

/// Usuario completo para el panel de administración.
#[derive(Debug, Serialize)]
pub struct Usuario {
    pub id:              i64,
    pub nombre_usuario:  String,
    pub rol:             String,
    pub nombre_completo: Option<String>,
    pub activo:          bool,
    pub fecha_creacion:  String,
}

// ─────────────────────────────────────────────────────────────────────────────
// Productos y categorías
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct Categoria {
    pub id:     i64,
    pub nombre: String,
}

#[derive(Debug, Serialize)]
pub struct Producto {
    pub id:                 i64,
    pub nombre:             String,
    pub descripcion:        Option<String>,
    pub precio:             f64,
    pub cantidad:           i64,
    pub fecha_agregado:     String,
    pub codigo_barras:      String,
    pub codigo_manualmente: Option<String>,
    pub categoria_id:       Option<i64>,
    pub categoria_nombre:   Option<String>,  // JOIN con categorias
    pub activo:             bool,
}

/// Payload para crear o actualizar un producto.
#[derive(Debug, Deserialize)]
pub struct ProductoInput {
    pub nombre:             String,
    pub descripcion:        Option<String>,
    pub precio:             f64,
    pub cantidad:           i64,
    pub codigo_barras:      String,
    pub codigo_manualmente: Option<String>,
    pub categoria_id:       Option<i64>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Mesas
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Mesa {
    pub id:         i64,
    pub nombre:     String,
    pub disponible: bool,
    pub capacidad:  Option<i64>,
    /// Si tiene ticket abierto, su ID (para navegación rápida).
    pub ticket_id:  Option<i64>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Tickets y detalles
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Ticket {
    pub id:             i64,
    pub mesa_id:        Option<i64>,
    pub mesa_nombre:    Option<String>,
    pub fecha_creacion: String,
    pub fecha_cierre:   Option<String>,
    pub total:          f64,
    pub estado:         String,   // "abierto" | "cerrado" | "cancelado"
    pub usuario_id:     Option<i64>,
    pub usuario_nombre: Option<String>,
    pub notas:          Option<String>,
    pub detalles:       Vec<DetalleTicket>,
}

#[derive(Debug, Serialize)]
pub struct DetalleTicket {
    pub id:              i64,
    pub ticket_id:       i64,
    pub producto_id:     i64,
    pub producto_nombre: String,
    pub cantidad:        i64,
    pub precio_unitario: f64,
    pub subtotal:        f64,
}

/// Payload para agregar un ítem al ticket.
#[derive(Debug, Deserialize)]
pub struct DetalleInput {
    pub producto_id: i64,
    pub cantidad:    i64,
}

// ─────────────────────────────────────────────────────────────────────────────
// Ventas y reportes
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Venta {
    pub id:            i64,
    pub ticket_id:     Option<i64>,
    pub total:         f64,
    pub pago_efectivo: f64,
    pub pago_tarjeta:  f64,
    pub fecha:         String,
    pub usuario_id:    Option<i64>,
    pub usuario_nombre: Option<String>,
}

/// Resumen del día para el dashboard.
#[derive(Debug, Serialize)]
pub struct ResumenDia {
    pub total_ventas:      f64,
    pub cantidad_ventas:   i64,
    pub total_efectivo:    f64,
    pub total_tarjeta:     f64,
    pub tickets_abiertos:  i64,
    pub mesas_ocupadas:    i64,
    pub producto_mas_vendido: Option<String>,
}

// ─────────────────────────────────────────────────────────────────────────────
// Configuración
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct ConfigItem {
    pub clave: String,
    pub valor: Option<String>,
}
