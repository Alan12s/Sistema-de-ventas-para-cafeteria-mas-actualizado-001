// ============================================================
// types/index.ts — Tipos TypeScript compartidos del frontend
//
// Espeja exactamente las structs de Rust (types.rs).
// Si agregás un campo en Rust, agregalo acá también.
// ============================================================

// ── Respuesta genérica de la API ─────────────────────────────
export interface ApiResponse<T = void> {
  ok:      boolean
  data:    T | null
  message: string
}

// ── Auth ─────────────────────────────────────────────────────
export type Rol = 'admin' | 'vendedor'

export interface SessionUser {
  id:              number
  nombre_usuario:  string
  rol:             Rol
  nombre_completo: string | null
}

export interface Usuario {
  id:              number
  nombre_usuario:  string
  rol:             Rol
  nombre_completo: string | null
  activo:          boolean
  fecha_creacion:  string
}

// ── Productos ─────────────────────────────────────────────────
export interface Categoria {
  id:     number
  nombre: string
}

export interface Producto {
  id:                 number
  nombre:             string
  descripcion:        string | null
  precio:             number
  cantidad:           number
  fecha_agregado:     string
  codigo_barras:      string
  codigo_manualmente: string | null
  categoria_id:       number | null
  categoria_nombre:   string | null
  activo:             boolean
}

export interface ProductoInput {
  nombre:             string
  descripcion:        string | null
  precio:             number
  cantidad:           number
  codigo_barras:      string
  codigo_manualmente: string | null
  categoria_id:       number | null
}

// ── Mesas ──────────────────────────────────────────────────────
export interface Mesa {
  id:         number
  nombre:     string
  disponible: boolean
  capacidad:  number | null
  ticket_id:  number | null
}

// ── Tickets ────────────────────────────────────────────────────
export type EstadoTicket = 'abierto' | 'cerrado' | 'cancelado'

export interface DetalleTicket {
  id:              number
  ticket_id:       number
  producto_id:     number
  producto_nombre: string
  cantidad:        number
  precio_unitario: number
  subtotal:        number
}

export interface Ticket {
  id:             number
  mesa_id:        number | null
  mesa_nombre:    string | null
  fecha_creacion: string
  fecha_cierre:   string | null
  total:          number
  estado:         EstadoTicket
  usuario_id:     number | null
  usuario_nombre: string | null
  notas:          string | null
  detalles:       DetalleTicket[]
}

// ── Ventas ─────────────────────────────────────────────────────
export interface Venta {
  id:             number
  ticket_id:      number | null
  total:          number
  pago_efectivo:  number
  pago_tarjeta:   number
  fecha:          string
  usuario_id:     number | null
  usuario_nombre: string | null
}

export interface ResumenDia {
  total_ventas:          number
  cantidad_ventas:       number
  total_efectivo:        number
  total_tarjeta:         number
  tickets_abiertos:      number
  mesas_ocupadas:        number
  producto_mas_vendido:  string | null
}

// ── Configuración ──────────────────────────────────────────────
export interface ConfigItem {
  clave: string
  valor: string | null
}

// ── Inputs ─────────────────────────────────────────────────────
// Payload para agregar un ítem al ticket (usado en stores/mesas.ts)
export interface DetalleInput {
  producto_id: number
  cantidad:    number
}
