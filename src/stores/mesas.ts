// ============================================================
// stores/mesas.ts — Store de mesas y tickets
// ============================================================

import { defineStore } from 'pinia'
import { ref } from 'vue'
import { useApi } from '../composables/useApi'
import type { Mesa, Ticket } from '../types'

export const useMesasStore = defineStore('mesas', () => {
  const mesas        = ref<Mesa[]>([])
  const ticketActivo = ref<Ticket | null>(null)
  const { loading, call } = useApi()

  async function cargarMesas() {
    mesas.value = await call<Mesa[]>('get_mesas')
  }

  async function cargarTicket(id: number) {
    ticketActivo.value = await call<Ticket>('get_ticket', { id })
  }

  async function abrirTicket(mesaId: number | null, notas?: string) {
    const id = await call<number>('abrir_ticket', {
      mesaId: mesaId ?? null,
      // HTTP body usa snake_case directo
      mesa_id: mesaId ?? null,
      notas:   notas ?? null,
    })
    await cargarMesas()
    return id
  }

  async function agregarDetalle(ticketId: number, detalle: { productoId: number; cantidad: number }) {
    await call<void>('agregar_detalle', {
      ticketId,
      ticket_id: ticketId,
      detalle: { producto_id: detalle.productoId, cantidad: detalle.cantidad },
      // Para HTTP (flat):
      producto_id: detalle.productoId,
      cantidad:    detalle.cantidad,
    })
    await cargarTicket(ticketId)
  }

  async function actualizarDetalle(detalleId: number, cantidad: number) {
    if (!ticketActivo.value) return
    await call<void>('actualizar_detalle', {
      detalleId,
      detalle_id: detalleId,
      cantidad,
    })
    await cargarTicket(ticketActivo.value.id)
  }

  async function cerrarTicket(ticketId: number, pagoEfectivo: number, pagoTarjeta: number) {
    await call<void>('cerrar_ticket', {
      ticketId,
      ticket_id:      ticketId,
      pagoEfectivo,
      pago_efectivo:  pagoEfectivo,
      pagoTarjeta,
      pago_tarjeta:   pagoTarjeta,
    })
    ticketActivo.value = null
    await cargarMesas()
  }

  async function cancelarTicket(ticketId: number) {
    await call<void>('cancelar_ticket', {
      ticketId,
      ticket_id: ticketId,
    })
    ticketActivo.value = null
    await cargarMesas()
  }

  return {
    mesas, ticketActivo, loading,
    cargarMesas, cargarTicket,
    abrirTicket, agregarDetalle, actualizarDetalle,
    cerrarTicket, cancelarTicket,
  }
})
