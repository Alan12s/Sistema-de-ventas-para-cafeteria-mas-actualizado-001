//! # Módulo de base de datos (`db`)
//!
//! Responsable de:
//! - Abrir conexiones SQLite
//! - Crear el schema completo en la primera ejecución
//! - Sembrar datos iniciales (usuario admin, configuración)
//!
//! ## Decisiones de diseño
//! - `rusqlite` con feature `bundled`: SQLite compilado dentro del binario.
//!   No requiere que el usuario tenga SQLite instalado en el sistema.
//! - WAL (Write-Ahead Logging): mejora el rendimiento en escrituras concurrentes
//!   mínimas típicas de una cafetería (desktop + 1-2 celulares).
//! - Foreign keys ON: integridad referencial garantizada a nivel DB.
//! - Una conexión por operación: simple y suficiente para este volumen.
//!   Si el sistema escala a decenas de usuarios concurrentes, migrar a r2d2.

use chrono::Local;
use rusqlite::{Connection, Result};
use std::path::PathBuf;

// ─────────────────────────────────────────────────────────────────────────────
// Ruta de la base de datos
// ─────────────────────────────────────────────────────────────────────────────

/// Devuelve la ruta donde se guarda el archivo `.db`.
///
/// - Linux:   `~/.local/share/cafeteria-app/cafeteria.db`
/// - Windows: `C:\Users\<user>\AppData\Roaming\cafeteria-app\cafeteria.db`
///
/// Crea el directorio si no existe.
pub fn db_path() -> PathBuf {
    let mut path = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."));
    path.push("cafeteria-app");
    std::fs::create_dir_all(&path).ok();
    path.push("cafeteria.db");
    path
}

// ─────────────────────────────────────────────────────────────────────────────
// Conexión
// ─────────────────────────────────────────────────────────────────────────────

/// Abre una conexión a la base de datos y configura los PRAGMAs esenciales.
///
/// # Errors
/// Devuelve error si el archivo no se puede crear/abrir.
pub fn open() -> Result<Connection> {
    let conn = Connection::open(db_path())?;

    // WAL: lecturas no bloquean escrituras y viceversa.
    // foreign_keys: activa la verificación de FK (desactivada por defecto en SQLite).
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 3000;"
    )?;

    Ok(conn)
}

// ─────────────────────────────────────────────────────────────────────────────
// Inicialización del schema
// ─────────────────────────────────────────────────────────────────────────────

/// Crea todas las tablas, índices y datos iniciales.
///
/// Se ejecuta una sola vez al arrancar la app (`lib.rs::run()`).
/// Usa `CREATE TABLE IF NOT EXISTS` → idempotente; no borra datos existentes.
pub fn init() -> Result<()> {
    let conn = open()?;
    crear_tablas(&conn)?;
    crear_indices(&conn)?;
    sembrar_datos_iniciales(&conn)?;
    Ok(())
}

/// Crea el schema completo de la cafetería.
fn crear_tablas(conn: &Connection) -> Result<()> {
    conn.execute_batch("
        -- ── Usuarios ─────────────────────────────────────────────────────────
        -- Almacena cuentas de operadores del sistema.
        -- La contraseña NUNCA se guarda en texto plano; siempre es un hash bcrypt.
        CREATE TABLE IF NOT EXISTS usuarios (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre_usuario  TEXT    NOT NULL UNIQUE,
            contrasena      TEXT    NOT NULL,
            rol             TEXT    NOT NULL
                            CHECK(rol IN ('admin', 'vendedor')),
            nombre_completo TEXT,
            activo          INTEGER NOT NULL DEFAULT 1,   -- 0 = desactivado (soft delete)
            fecha_creacion  TEXT    NOT NULL
        );

        -- ── Categorías ────────────────────────────────────────────────────────
        -- Agrupa productos. Separada para facilitar filtros y reportes.
        CREATE TABLE IF NOT EXISTS categorias (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre TEXT    NOT NULL UNIQUE
        );

        -- ── Productos ─────────────────────────────────────────────────────────
        -- Catálogo de ítems vendibles.
        -- `cantidad` es stock actual. Se descuenta en cada venta confirmada.
        CREATE TABLE IF NOT EXISTS productos (
            id                 INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre             TEXT          NOT NULL,
            descripcion        TEXT,
            precio             DECIMAL(10,2) NOT NULL CHECK(precio >= 0),
            cantidad           INTEGER       NOT NULL DEFAULT 0 CHECK(cantidad >= 0),
            fecha_agregado     TEXT          NOT NULL,
            codigo_barras      TEXT          NOT NULL UNIQUE,
            codigo_manualmente TEXT,
            categoria_id       INTEGER       REFERENCES categorias(id) ON DELETE SET NULL,
            activo             INTEGER       NOT NULL DEFAULT 1
        );

        -- ── Mesas ─────────────────────────────────────────────────────────────
        -- Representa las mesas físicas del local.
        -- `disponible`: 1 = libre, 0 = ocupada (tiene ticket abierto).
        CREATE TABLE IF NOT EXISTS mesas (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre     TEXT    NOT NULL UNIQUE,
            disponible INTEGER NOT NULL DEFAULT 1,
            capacidad  INTEGER
        );

        -- ── Tickets ───────────────────────────────────────────────────────────
        -- Un ticket = una comanda asociada a una mesa o consumo en barra.
        -- Estados posibles: 'abierto' | 'cerrado' | 'cancelado'
        CREATE TABLE IF NOT EXISTS tickets (
            id             INTEGER PRIMARY KEY AUTOINCREMENT,
            mesa_id        INTEGER REFERENCES mesas(id),
            fecha_creacion TEXT          NOT NULL,
            fecha_cierre   TEXT,
            total          DECIMAL(10,2) NOT NULL DEFAULT 0,
            estado         TEXT          NOT NULL DEFAULT 'abierto'
                           CHECK(estado IN ('abierto', 'cerrado', 'cancelado')),
            usuario_id     INTEGER REFERENCES usuarios(id),
            notas          TEXT
        );

        -- ── Detalles del ticket ────────────────────────────────────────────────
        -- Cada fila = un producto dentro de un ticket.
        -- `precio_unitario` se guarda al momento de la venta (snapshot de precio).
        CREATE TABLE IF NOT EXISTS detalles_ticket (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            ticket_id       INTEGER       NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
            producto_id     INTEGER       NOT NULL REFERENCES productos(id),
            cantidad        INTEGER       NOT NULL CHECK(cantidad > 0),
            precio_unitario DECIMAL(10,2) NOT NULL,
            subtotal        DECIMAL(10,2) NOT NULL
        );

        -- ── Ventas ────────────────────────────────────────────────────────────
        -- Registro histórico de cada venta cerrada.
        -- Separada de tickets para facilitar reportes y no perder historia
        -- si se eliminan tickets viejos.
        CREATE TABLE IF NOT EXISTS ventas (
            id            INTEGER PRIMARY KEY AUTOINCREMENT,
            ticket_id     INTEGER       REFERENCES tickets(id),
            total         DECIMAL(10,2) NOT NULL,
            pago_efectivo DECIMAL(10,2) NOT NULL DEFAULT 0,
            pago_tarjeta  DECIMAL(10,2) NOT NULL DEFAULT 0,
            fecha         TEXT          NOT NULL,
            usuario_id    INTEGER       REFERENCES usuarios(id)
        );

        -- ── Configuración ─────────────────────────────────────────────────────
        -- Pares clave-valor para ajustes del negocio.
        -- Ejemplo: nombre_negocio, moneda, impuesto, etc.
        CREATE TABLE IF NOT EXISTS configuracion (
            clave TEXT PRIMARY KEY,
            valor TEXT
        );
    ")?;

    Ok(())
}

/// Crea índices para acelerar las consultas más frecuentes.
fn crear_indices(conn: &Connection) -> Result<()> {
    conn.execute_batch("
        CREATE INDEX IF NOT EXISTS idx_ventas_fecha        ON ventas(fecha);
        CREATE INDEX IF NOT EXISTS idx_tickets_estado      ON tickets(estado);
        CREATE INDEX IF NOT EXISTS idx_tickets_mesa        ON tickets(mesa_id);
        CREATE INDEX IF NOT EXISTS idx_detalles_ticket_id  ON detalles_ticket(ticket_id);
        CREATE INDEX IF NOT EXISTS idx_productos_categoria ON productos(categoria_id);
        CREATE INDEX IF NOT EXISTS idx_productos_barras    ON productos(codigo_barras);
    ")?;
    Ok(())
}

/// Inserta datos iniciales solo si las tablas están vacías.
fn sembrar_datos_iniciales(conn: &Connection) -> Result<()> {
    sembrar_admin(conn)?;
    sembrar_configuracion(conn)?;
    sembrar_mesas_ejemplo(conn)?;
    sembrar_categorias_ejemplo(conn)?;
    Ok(())
}

/// Crea el usuario admin por defecto en la primera ejecución.
/// Credenciales: admin / admin123  → cambiar en primer login.
fn sembrar_admin(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM usuarios",
        [],
        |r| r.get(0),
    )?;

    if count == 0 {
        let hash = bcrypt::hash("admin123", bcrypt::DEFAULT_COST)
            .expect("Error al hashear la contraseña inicial");

        conn.execute(
            "INSERT INTO usuarios
             (nombre_usuario, contrasena, rol, nombre_completo, fecha_creacion)
             VALUES ('admin', ?1, 'admin', 'Administrador', ?2)",
            rusqlite::params![hash, Local::now().to_rfc3339()],
        )?;

        println!("[DB] ✓ Usuario admin creado (admin / admin123)");
    }

    Ok(())
}

/// Configuración base del negocio.
fn sembrar_configuracion(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM configuracion",
        [],
        |r| r.get(0),
    )?;

    if count == 0 {
        let defaults = [
            ("nombre_negocio",  "Mi Cafetería"),
            ("moneda",          "ARS"),
            ("moneda_simbolo",  "$"),
            ("impuesto_pct",    "0"),
            ("version_db",      "1"),
        ];

        for (clave, valor) in &defaults {
            conn.execute(
                "INSERT OR IGNORE INTO configuracion (clave, valor) VALUES (?1, ?2)",
                rusqlite::params![clave, valor],
            )?;
        }

        println!("[DB] ✓ Configuración inicial cargada");
    }

    Ok(())
}

/// Mesas de ejemplo para poder arrancar a operar el primer día.
fn sembrar_mesas_ejemplo(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM mesas",
        [],
        |r| r.get(0),
    )?;

    if count == 0 {
        for i in 1..=5 {
            conn.execute(
                "INSERT INTO mesas (nombre, disponible, capacidad) VALUES (?1, 1, 4)",
                rusqlite::params![format!("Mesa {i}")],
            )?;
        }
        conn.execute(
            "INSERT INTO mesas (nombre, disponible, capacidad) VALUES ('Barra', 1, 8)",
            [],
        )?;
        println!("[DB] ✓ Mesas de ejemplo creadas (Mesa 1-5 + Barra)");
    }

    Ok(())
}

/// Categorías de ejemplo.
fn sembrar_categorias_ejemplo(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM categorias",
        [],
        |r| r.get(0),
    )?;

    if count == 0 {
        for cat in ["Cafetería", "Bebidas", "Comidas", "Postres", "Otros"] {
            conn.execute(
                "INSERT INTO categorias (nombre) VALUES (?1)",
                rusqlite::params![cat],
            )?;
        }
        println!("[DB] ✓ Categorías de ejemplo creadas");
    }

    Ok(())
}
