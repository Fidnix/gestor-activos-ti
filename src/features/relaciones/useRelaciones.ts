import { ref, shallowRef } from "vue";
import { useToast } from "primevue";
import {
  commands,
  type Categoria,
  type CrearRelacionInput,
  type Registro_Serialize,
  type Relacion,
  type TipoRelacion,
} from "@/bindings";
import { parseTauriError } from "@/lib/tauri-error";
import {
  colorPorTipoRelacion,
  type ColorRelacion,
} from "@/features/historial/historial.helpers";

export type SentidoRelacion = "saliente" | "entrante";

export interface RelacionEnriquecida {
  relacion: Relacion;
  tipo: TipoRelacion | null;
  sentido: SentidoRelacion;
  color: ColorRelacion;
  contraparteId: number;
  contraparteLabel: string;
  contraparteCategoria: Categoria | null;
}

export interface OpcionTipoVinculacion {
  key: string;
  tipo: TipoRelacion;
  sentido: SentidoRelacion;
  categoriaContraparte: Categoria | null;
  categoriaContraparteId: number;
  label: string;
  color: ColorRelacion;
}

// Caché reactiva compartida entre el expandible de filas y el Drawer
const relacionesPorRegistro = ref<Record<number, Relacion[]>>({});
const cargandoPorRegistro = ref<Record<number, boolean>>({});
const tiposRelacionCache = shallowRef<TipoRelacion[]>([]);
const categoriasCache = shallowRef<Categoria[]>([]);
const registrosPorCategoria = ref<Record<number, Registro_Serialize[]>>({});

let catalogoCargado = false;

export function formatearResumenRegistro(reg: Registro_Serialize): string {
  const preview = Object.values(reg.json_values)
    .filter((v) => v !== null && v !== undefined && String(v).trim() !== "")
    .slice(0, 2)
    .map((v) => (Array.isArray(v) ? v.join(", ") : String(v)))
    .join(" · ");

  const idFmt = `#${String(reg.id).padStart(3, "0")}`;
  return preview ? `${idFmt} — ${preview}` : `Registro ${idFmt}`;
}

export function useRelaciones() {
  const toast = useToast();
  const guardando = ref(false);

  async function asegurarCatalogos(force = false): Promise<void> {
    if (catalogoCargado && !force) return;
    const [cats, tipos] = await Promise.all([
      commands.obtenerCategorias(null),
      commands.obtenerTiposRelacion(null),
    ]);
    categoriasCache.value = cats;
    tiposRelacionCache.value = tipos;
    catalogoCargado = true;
  }

  async function asegurarRegistrosCategoria(
    categoriaId: number,
    force = false,
  ): Promise<Registro_Serialize[]> {
    if (!force && registrosPorCategoria.value[categoriaId]) {
      return registrosPorCategoria.value[categoriaId];
    }

    const data = await commands.obtenerRegistros({
      categoria_id: categoriaId,
      busqueda_global: null,
      filtros_campo: {},
      relacionado_con_id: null,
    });

    registrosPorCategoria.value = {
      ...registrosPorCategoria.value,
      [categoriaId]: data,
    };
    return data;
  }

  async function cargarRelacionesDeRegistro(
    registroId: number,
    categoriaId: number,
    force = false,
  ): Promise<void> {
    cargandoPorRegistro.value = {
      ...cargandoPorRegistro.value,
      [registroId]: true,
    };

    try {
      const [rels] = await Promise.all([
        commands.obtenerRelaciones({
          registro_id: registroId,
          tipo_relacion_id: null,
        }),
        asegurarCatalogos(force),
      ]);

      relacionesPorRegistro.value = {
        ...relacionesPorRegistro.value,
        [registroId]: rels,
      };

      // Pre-cargar categorías contraparte aplicables (en paralelo y usando caché)
      const tiposAplicables = tiposRelacionCache.value.filter(
        (t) =>
          t.categoria_origen_id === categoriaId ||
          t.categoria_destino_id === categoriaId,
      );

      const catIds = new Set<number>();
      for (const t of tiposAplicables) {
        if (t.categoria_origen_id !== categoriaId) {
          catIds.add(t.categoria_origen_id);
        }
        if (t.categoria_destino_id !== categoriaId) {
          catIds.add(t.categoria_destino_id);
        }
        if (t.categoria_origen_id === t.categoria_destino_id) {
          catIds.add(categoriaId);
        }
      }

      await Promise.all(
        Array.from(catIds).map((id) => asegurarRegistrosCategoria(id, force)),
      );
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "Error al cargar relaciones",
        detail: parseTauriError(err),
        life: 4500,
      });
    } finally {
      cargandoPorRegistro.value = {
        ...cargandoPorRegistro.value,
        [registroId]: false,
      };
    }
  }

  function obtenerOpcionesVinculacion(
    categoriaId: number,
  ): OpcionTipoVinculacion[] {
    const catById = new Map(categoriasCache.value.map((c) => [c.id, c]));
    const opciones: OpcionTipoVinculacion[] = [];

    for (const tipo of tiposRelacionCache.value) {
      if (tipo.categoria_origen_id === categoriaId) {
        const dest = catById.get(tipo.categoria_destino_id) ?? null;
        opciones.push({
          key: `${tipo.id}:saliente`,
          tipo,
          sentido: "saliente",
          categoriaContraparte: dest,
          categoriaContraparteId: tipo.categoria_destino_id,
          label: `${tipo.nombre} → ${dest?.nombre ?? `Cat #${tipo.categoria_destino_id}`}`,
          color: colorPorTipoRelacion(tipo.id),
        });
      }

      if (tipo.categoria_destino_id === categoriaId) {
        const orig = catById.get(tipo.categoria_origen_id) ?? null;
        opciones.push({
          key: `${tipo.id}:entrante`,
          tipo,
          sentido: "entrante",
          categoriaContraparte: orig,
          categoriaContraparteId: tipo.categoria_origen_id,
          label: `${orig?.nombre ?? `Cat #${tipo.categoria_origen_id}`} — ${tipo.nombre} → (Este registro)`,
          color: colorPorTipoRelacion(tipo.id),
        });
      }
    }

    return opciones;
  }

  function obtenerRelacionesEnriquecidas(
    registroId: number,
  ): RelacionEnriquecida[] {
    const lista = relacionesPorRegistro.value[registroId] ?? [];
    const tipoById = new Map(tiposRelacionCache.value.map((t) => [t.id, t]));
    const catById = new Map(categoriasCache.value.map((c) => [c.id, c]));

    const regById = new Map<number, Registro_Serialize>();
    for (const regs of Object.values(registrosPorCategoria.value)) {
      for (const r of regs) regById.set(r.id, r);
    }

    return lista.map((rel) => {
      const tipo = tipoById.get(rel.tipo_relacion_id) ?? null;
      const sentido: SentidoRelacion =
        rel.origen_id === registroId ? "saliente" : "entrante";
      const contraparteId =
        sentido === "saliente" ? rel.destino_id : rel.origen_id;

      const contraparteReg = regById.get(contraparteId);
      const contraparteCatId =
        contraparteReg?.categoria_id ??
        (tipo
          ? sentido === "saliente"
            ? tipo.categoria_destino_id
            : tipo.categoria_origen_id
          : null);

      const contraparteCategoria =
        contraparteCatId !== null
          ? (catById.get(contraparteCatId) ?? null)
          : null;

      return {
        relacion: rel,
        tipo,
        sentido,
        color: colorPorTipoRelacion(rel.tipo_relacion_id),
        contraparteId,
        contraparteLabel: contraparteReg
          ? formatearResumenRegistro(contraparteReg)
          : `Registro #${String(contraparteId).padStart(3, "0")}`,
        contraparteCategoria,
      };
    });
  }

  async function crearRelacion(
    input: CrearRelacionInput,
  ): Promise<Relacion | null> {
    guardando.value = true;
    try {
      const creada = await commands.crearRelacion(input);

      // Actualiza ambos extremos si están en caché
      const next = { ...relacionesPorRegistro.value };
      for (const regId of [creada.origen_id, creada.destino_id]) {
        if (next[regId]) {
          next[regId] = [creada, ...next[regId]];
        }
      }
      relacionesPorRegistro.value = next;

      toast.add({
        severity: "success",
        summary: "Relación vinculada",
        detail: "El vínculo se registró correctamente.",
        life: 3000,
      });
      return creada;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo vincular",
        detail: parseTauriError(err),
        life: 5000,
      });
      return null;
    } finally {
      guardando.value = false;
    }
  }

  async function eliminarRelacion(relacion: Relacion): Promise<boolean> {
    guardando.value = true;
    try {
      await commands.eliminarRelacion(relacion.id);

      const next = { ...relacionesPorRegistro.value };
      for (const regId of [relacion.origen_id, relacion.destino_id]) {
        if (next[regId]) {
          next[regId] = next[regId].filter((r) => r.id !== relacion.id);
        }
      }
      relacionesPorRegistro.value = next;

      toast.add({
        severity: "success",
        summary: "Relación desvinculada",
        detail: "El vínculo fue eliminado.",
        life: 3000,
      });
      return true;
    } catch (err) {
      toast.add({
        severity: "error",
        summary: "No se pudo desvincular",
        detail: parseTauriError(err),
        life: 5000,
      });
      return false;
    } finally {
      guardando.value = false;
    }
  }

  return {
    relacionesPorRegistro,
    cargandoPorRegistro,
    tiposRelacionCache,
    categoriasCache,
    registrosPorCategoria,
    guardando,
    cargarRelacionesDeRegistro,
    asegurarRegistrosCategoria,
    obtenerOpcionesVinculacion,
    obtenerRelacionesEnriquecidas,
    crearRelacion,
    eliminarRelacion,
  };
}
