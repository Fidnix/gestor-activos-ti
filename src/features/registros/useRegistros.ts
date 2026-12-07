import { ref, shallowRef } from "vue";
import { useToast } from "primevue";
import {
  commands,
  type ActualizarRegistroInput,
  type CampoFormulario_Serialize,
  type CrearRegistroInput,
  type Registro_Serialize,
} from "@/bindings";
import { parseTauriError } from "@/lib/tauri-error";
import {
  formatearRegistrosParaCopiar,
  type RegistroRow,
} from "./registro.helpers";

export function useRegistros() {
  const toast = useToast();

  const registros = shallowRef<Registro_Serialize[]>([]);
  const cargandoLista = ref(false);
  const guardando = ref(false);
  const ultimaActualizacion = ref<Date | null>(null);

  let categoriaActualId: number | null = null;
  let requestSeq = 0;

  async function cargarRegistros(categoriaId?: number) {
    const targetId = categoriaId ?? categoriaActualId;
    if (targetId === null) return;

    categoriaActualId = targetId;
    const seq = ++requestSeq;
    cargandoLista.value = true;

    try {
      const data = await commands.obtenerRegistros({
        categoria_id: targetId,
        busqueda_global: null,
        filtros_campo: {},
        relacionado_con_id: null,
      });

      if (seq === requestSeq) {
        registros.value = data;
        ultimaActualizacion.value = new Date();
      }
    } catch (err) {
      if (seq === requestSeq) {
        toast.add({
          severity: "error",
          summary: "Error al cargar registros",
          detail: parseTauriError(err),
          life: 4500,
        });
      }
    } finally {
      if (seq === requestSeq) {
        cargandoLista.value = false;
      }
    }
  }

  async function crearRegistro(
    input: CrearRegistroInput,
  ): Promise<Registro_Serialize | null> {
    guardando.value = true;
    try {
      const creado = await commands.crearRegistro(input);
      registros.value = [creado, ...registros.value];
      ultimaActualizacion.value = new Date();
      toast.add({
        severity: "success",
        summary: "Registro creado",
        detail: `Se registró correctamente con ID #${creado.id}.`,
        life: 3000,
      });
      return creado;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo crear el registro",
        detail: parseTauriError(err),
        life: 5000,
      });
      return null;
    } finally {
      guardando.value = false;
    }
  }

  async function actualizarRegistro(
    input: ActualizarRegistroInput,
  ): Promise<Registro_Serialize | null> {
    guardando.value = true;
    try {
      const actualizado = await commands.actualizarRegistro(input);
      registros.value = registros.value.map((r) =>
        r.id === actualizado.id ? actualizado : r,
      );
      ultimaActualizacion.value = new Date();
      toast.add({
        severity: "success",
        summary: "Registro actualizado",
        detail: `Registro #${actualizado.id} guardado.`,
        life: 3000,
      });
      return actualizado;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo actualizar",
        detail: parseTauriError(err),
        life: 5000,
      });
      return null;
    } finally {
      guardando.value = false;
    }
  }

  async function eliminarRegistro(id: number): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.eliminarRegistro(id);
      registros.value = registros.value.filter((r) => r.id !== id);
      toast.add({
        severity: "success",
        summary: "Registro eliminado",
        detail: `El registro #${id} fue eliminado.`,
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

  async function eliminarRegistrosLote(ids: number[]): Promise<boolean> {
    if (ids.length === 0) return false;
    guardando.value = true;
    try {
      const eliminados = await commands.eliminarRegistrosLote({ ids });
      const idSet = new Set(ids);
      registros.value = registros.value.filter((r) => !idSet.has(r.id));
      toast.add({
        severity: "success",
        summary: "Registros eliminados",
        detail: `Se eliminaron ${eliminados} registro(s).`,
        life: 3000,
      });
      return true;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error en eliminación masiva",
        detail: parseTauriError(err),
        life: 5000,
      });
      return false;
    } finally {
      guardando.value = false;
    }
  }

  async function copiarRegistros(
    rows: RegistroRow[],
    campos: CampoFormulario_Serialize[],
    registrarFechas: boolean,
  ): Promise<void> {
    if (rows.length === 0) return;
    try {
      const texto = formatearRegistrosParaCopiar(rows, campos, registrarFechas);
      await navigator.clipboard.writeText(texto);
      toast.add({
        severity: "info",
        summary: "Copiado al portapapeles",
        detail:
          rows.length === 1
            ? `Registro #${rows[0].id} copiado.`
            : `${rows.length} registros copiados (formato tabla).`,
        life: 2500,
      });
    } catch {
      toast.add({
        severity: "error",
        summary: "Error al copiar",
        detail: "No se pudo acceder al portapapeles.",
        life: 3500,
      });
    }
  }

  return {
    registros,
    cargandoLista,
    guardando,
    ultimaActualizacion,
    cargarRegistros,
    crearRegistro,
    actualizarRegistro,
    eliminarRegistro,
    eliminarRegistrosLote,
    copiarRegistros,
  };
}
