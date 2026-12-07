import { ref, shallowRef } from "vue";
import { useToast } from "primevue";
import {
  commands,
  type ActualizarFormatoInput_Deserialize,
  type CrearFormatoInput_Deserialize,
  type FormatoExportacion_Serialize,
  type GenerarDocumentoInput,
  type GenerarDocumentoOutput,
  type InspeccionSqlOutput,
} from "@/bindings";
import { parseTauriError } from "@/lib/tauri-error";

// Estado compartido entre futuras vistas (tabla, selector rápido, etc.)
const formatos = shallowRef<FormatoExportacion_Serialize[]>([]);
const cargandoLista = ref(false);
const ultimaActualizacion = ref<Date | null>(null);

export function useFormatos() {
  const toast = useToast();

  const cargandoDetalle = ref(false);
  const guardando = ref(false);
  const inspeccionando = ref(false);
  const generando = ref(false);

  async function cargarFormatos(): Promise<void> {
    cargandoLista.value = true;
    try {
      formatos.value = await commands.obtenerFormatos();
      ultimaActualizacion.value = new Date();
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al cargar formatos",
        detail: parseTauriError(err),
        life: 4500,
      });
    } finally {
      cargandoLista.value = false;
    }
  }

  async function cargarFormatoPorId(
    id: number,
  ): Promise<FormatoExportacion_Serialize | null> {
    cargandoDetalle.value = true;
    try {
      return await commands.obtenerFormatoPorId(id);
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al cargar el formato",
        detail: parseTauriError(err),
        life: 4500,
      });
      return null;
    } finally {
      cargandoDetalle.value = false;
    }
  }

  async function crearFormato(
    input: CrearFormatoInput_Deserialize,
  ): Promise<number | null> {
    guardando.value = true;
    try {
      const nuevoId = await commands.crearFormatoExportacion(input);
      toast.add({
        severity: "success",
        summary: "Formato creado",
        detail: `"${input.nombre}" se registró correctamente.`,
        life: 3000,
      });
      await cargarFormatos();
      return nuevoId;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo crear el formato",
        detail: parseTauriError(err),
        life: 5000,
      });
      return null;
    } finally {
      guardando.value = false;
    }
  }

  async function actualizarFormato(
    input: ActualizarFormatoInput_Deserialize,
  ): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.actualizarFormatoExportacion(input);
      toast.add({
        severity: "success",
        summary: "Formato actualizado",
        detail: `"${input.nombre}" se actualizó correctamente.`,
        life: 3000,
      });
      await cargarFormatos();
      return true;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo actualizar el formato",
        detail: parseTauriError(err),
        life: 5000,
      });
      return false;
    } finally {
      guardando.value = false;
    }
  }

  async function eliminarFormato(
    formato: FormatoExportacion_Serialize,
  ): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.eliminarFormatoExportacion(formato.id);
      formatos.value = formatos.value.filter((f) => f.id !== formato.id);
      toast.add({
        severity: "success",
        summary: "Formato eliminado",
        detail: `"${formato.nombre}" fue eliminado.`,
        life: 3000,
      });
      return true;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo eliminar el formato",
        detail: parseTauriError(err),
        life: 5000,
      });
      return false;
    } finally {
      guardando.value = false;
    }
  }

  async function inspeccionarSql(
    consultaSql: string,
  ): Promise<InspeccionSqlOutput | null> {
    if (!consultaSql.trim()) return null;
    inspeccionando.value = true;
    try {
      return await commands.inspeccionarSql(consultaSql);
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al inspeccionar SQL",
        detail: parseTauriError(err),
        life: 5000,
      });
      return null;
    } finally {
      inspeccionando.value = false;
    }
  }

  async function generarDocumento(
    input: GenerarDocumentoInput,
  ): Promise<
    { ok: true; data: GenerarDocumentoOutput } | { ok: false; message: string }
  > {
    generando.value = true;
    try {
      const data = await commands.generarDocumento(input);
      toast.add({
        severity: "success",
        summary: "Documento generado",
        detail: `Se crearon ${data.archivos_generados.length} archivo(s).`,
        life: 3500,
      });
      return { ok: true, data };
    } catch (err) {
      const message = parseTauriError(err);
      toast.add({
        severity: "error",
        summary: "No se pudo generar el documento",
        detail: message,
        life: 5000,
      });
      return { ok: false, message };
    } finally {
      generando.value = false;
    }
  }

  return {
    formatos,
    cargandoLista,
    cargandoDetalle,
    guardando,
    inspeccionando,
    generando,
    ultimaActualizacion,
    cargarFormatos,
    cargarFormatoPorId,
    crearFormato,
    actualizarFormato,
    eliminarFormato,
    inspeccionarSql,
    generarDocumento,
  };
}
