// ============================================================
// stores/productos.ts — Store de productos y categorías
// ============================================================

import { defineStore } from 'pinia'
import { ref } from 'vue'
import { useApi } from '../composables/useApi'
import type { Categoria, Producto, ProductoInput } from '../types'

export const useProductosStore = defineStore('productos', () => {
  const productos   = ref<Producto[]>([])
  const categorias  = ref<Categoria[]>([])
  const { loading, call } = useApi()

  async function cargarProductos(categoriaId?: number, soloConStock?: boolean) {
    productos.value = await call<Producto[]>('get_productos', {
      categoriaId:   categoriaId ?? null,
      soloConStock:  soloConStock ?? false,
    })
  }

  async function cargarCategorias() {
    categorias.value = await call<Categoria[]>('get_categorias')
  }

  async function crearProducto(input: ProductoInput) {
    await call<number>('crear_producto', { input })
    await cargarProductos()
  }

  async function actualizarProducto(id: number, input: ProductoInput) {
    await call<void>('actualizar_producto', { id, input })
    await cargarProductos()
  }

  async function desactivarProducto(id: number) {
    await call<void>('desactivar_producto', { id })
    await cargarProductos()
  }

  async function ajustarStock(productoId: number, delta: number) {
    return await call<number>('ajustar_stock', { productoId, delta })
  }

  async function crearCategoria(nombre: string) {
    const cat = await call<Categoria>('crear_categoria', { nombre })
    categorias.value.push(cat)
    return cat
  }

  async function eliminarCategoria(id: number) {
    await call<void>('eliminar_categoria', { id })
    categorias.value = categorias.value.filter(c => c.id !== id)
  }

  return {
    productos, categorias, loading,
    cargarProductos, cargarCategorias,
    crearProducto, actualizarProducto, desactivarProducto, ajustarStock,
    crearCategoria, eliminarCategoria,
  }
})
