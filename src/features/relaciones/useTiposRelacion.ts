import { ref, shallowRef } from "vue";
import { useToast } from "primevue";
import {
  commands,
  type ActualizarTipoRelacionInput,
  type CrearTipoRelacionInput,
  type TipoRelacion,
} from "@/bindings";
import { parseTauriError } from "@/lib/tauri-error";

// Estado compartido entre la tabla y las vistas de detalle/edición
const tiposRelacion = shallowRef<TipoRelacion[]>([]);
const cargandoLista = ref(false);
const ultimaActualizacion = ref<Date | null>(null);

export function useTiposRelacion() {
  const toast = useToast();

  const cargandoDetalle = ref(false);
  const guardando = ref(false);

  async function cargarTiposRelacion(
    categoriaId: number | null = null,
  ): Promise<TipoRelacion[]> {
    cargandoLista.value = true;
    try {
      const data = await commands.obtenerTiposRelacion(categoriaId);
      if (categoriaId === null) {
        tiposRelacion.value = data;
        ultimaActualizacion.value = new Date();
      }
      return data;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al cargar tipos de relación",
        detail: parseTauriError(err),
        life: 4500,
      });
      return [];
    } finally {
      cargandoLista.value = false;
    }
  }

  async function cargarTipoRelacionPorId(
    id: number,
  ): Promise<TipoRelacion | null> {
    cargandoDetalle.value = true;
    try {
      const lista = await commands.obtenerTiposRelacion(null);
      tiposRelacion.value = lista;
      ultimaActualizacion.value = new Date();
      return lista.find((t) => t.id === id) ?? null;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al cargar el tipo de relación",
        detail: parseTauriError(err),
        life: 4500,
      });
      return null;
    } finally {
      cargandoDetalle.value = false;
    }
  }

  async function crearTipoRelacion(
    input: CrearTipoRelacionInput,
  ): Promise<number | null> {
    guardando.value = true;
    try {
      const nuevoId = await commands.crearTipoRelacion(input);
      toast.add({
        severity: "success",
        summary: "Tipo de relación creado",
        detail: `"${input.nombre}" se registró correctamente.`,
        life: 3000,
      });
      await cargarTiposRelacion(null);
      return nuevoId;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo crear el tipo de relación",
        detail: parseTauriError(err),
        life: 5000,
      });
      return null;
    } finally {
      guardando.value = false;
    }
  }

  async function actualizarTipoRelacion(
    input: ActualizarTipoRelacionInput,
  ): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.actualizarTipoRelacion(input);
      toast.add({
        severity: "success",
        summary: "Tipo de relación actualizado",
        detail: `"${input.nombre}" se actualizó correctamente.`,
        life: 3000,
      });
      await cargarTiposRelacion(null);
      return true;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo actualizar",
        detail: parseTauriError(err),
        life: 5000,
      });
      return false;
    } finally {
      guardando.value = false;
    }
  }

  async function eliminarTipoRelacion(tipo: TipoRelacion): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.eliminarTipoRelacion(tipo.id);
      tiposRelacion.value = tiposRelacion.value.filter((t) => t.id !== tipo.id);
      toast.add({
        severity: "success",
        summary: "Tipo de relación eliminado",
        detail: `"${tipo.nombre}" fue eliminado.`,
        life: 3000,
      });
      return true;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo eliminar",
        detail: parseTauriError(err),
        life: 5000,
      });
      return false;
    } finally {
      guardando.value = false;
    }
  }

  return {
    tiposRelacion,
    cargandoLista,
    cargandoDetalle,
    guardando,
    ultimaActualizacion,
    cargarTiposRelacion,
    cargarTipoRelacionPorId,
    crearTipoRelacion,
    actualizarTipoRelacion,
    eliminarTipoRelacion,
  };
}
