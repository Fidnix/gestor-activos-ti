import { ref } from "vue";
import { useToast } from "primevue";
import {
  commands,
  type ActualizarCategoriaInput_Deserialize,
  type CampoFormulario_Serialize,
  type Categoria,
  type CrearCategoriaInput_Deserialize,
  type TipoCategoria,
} from "@/bindings";
import { parseTauriError } from "@/lib/tauri-error";

// Estado compartido entre la tabla de /categorias y AppSidebar
const categorias = ref<Categoria[]>([]);
const cargandoLista = ref(false);
let ultimoFiltroTipo: TipoCategoria | null = null;

export function useCategorias() {
  const toast = useToast();
  const guardando = ref(false);
  const cargandoDetalle = ref(false);
  const ultimaActualizacion = ref<Date | null>(null);

  async function cargarCategorias(
    tipo: TipoCategoria | null = ultimoFiltroTipo,
  ) {
    ultimoFiltroTipo = tipo;
    cargandoLista.value = true;
    try {
      categorias.value = await commands.obtenerCategorias(tipo);
      ultimaActualizacion.value = new Date();
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al cargar categorías",
        detail: parseTauriError(err),
        life: 4000,
      });
    } finally {
      cargandoLista.value = false;
    }
  }

  async function cargarCategoriaConCampos(id: number): Promise<{
    categoria: Categoria;
    campos: CampoFormulario_Serialize[];
  } | null> {
    cargandoDetalle.value = true;
    try {
      const [categoria, campos] = await Promise.all([
        commands.obtenerCategoriaPorId(id),
        commands.obtenerCamposPorCategoria(id),
      ]);
      return { categoria, campos };
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al cargar la categoría",
        detail: parseTauriError(err),
        life: 4000,
      });
      return null;
    } finally {
      cargandoDetalle.value = false;
    }
  }

  async function crearCategoria(
    input: CrearCategoriaInput_Deserialize,
  ): Promise<number | null> {
    guardando.value = true;
    try {
      const nuevoId = await commands.crearCategoriaConFormulario(input);
      toast.add({
        severity: "success",
        summary: "Categoría creada",
        detail: `"${input.nombre}" se registró correctamente.`,
        life: 3000,
      });
      await cargarCategorias();
      return nuevoId;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo crear la categoría",
        detail: parseTauriError(err),
        life: 5000,
      });
      return null;
    } finally {
      guardando.value = false;
    }
  }

  async function actualizarCategoria(
    input: ActualizarCategoriaInput_Deserialize,
  ): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.actualizarCategoriaConFormulario(input);
      toast.add({
        severity: "success",
        summary: "Categoría actualizada",
        detail: `"${input.nombre}" se actualizó correctamente.`,
        life: 3000,
      });
      await cargarCategorias();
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

  async function eliminarCategoria(cat: Categoria): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.eliminarCategoria(cat.id);
      // Actualización optimista local tras confirmar en SQLite
      categorias.value = categorias.value.filter((c) => c.id !== cat.id);
      toast.add({
        severity: "success",
        summary: "Categoría eliminada",
        detail: `"${cat.nombre}" fue eliminada.`,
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
    categorias,
    cargandoLista,
    cargandoDetalle,
    guardando,
    ultimaActualizacion,
    cargarCategorias,
    cargarCategoriaConCampos,
    crearCategoria,
    actualizarCategoria,
    eliminarCategoria,
  };
}
