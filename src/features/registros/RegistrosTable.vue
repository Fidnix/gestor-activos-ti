<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { FilterMatchMode } from "primevue/api";
import {
  Button,
  Chip,
  Column,
  ContextMenu,
  DataTable,
  DatePicker,
  Dialog,
  IconField,
  InputIcon,
  InputNumber,
  InputText,
  MultiSelect,
  Select,
  Tag,
  useConfirm,
  useToast,
} from "primevue";
import type {
  DataTableRowContextMenuEvent,
  DataTableRowEditCancelEvent,
  DataTableRowEditSaveEvent,
} from "primevue/datatable";
import type {
  CampoFormulario_Serialize,
  Categoria,
  Registro_Serialize,
} from "@/bindings";
import BoolChip from "@/components/BoolChip.vue";
import { useTiempoRelativo } from "@/composables/useTiempoRelativo";
import {
  ARRAY_OVERLAPS_FILTER,
  createDraftRow,
  FIELD_KEY,
  formatValorCelda,
  registroToRow,
  rowToJsonValues,
  validarFilaRegistro,
  type RegistroRow,
} from "./registro.helpers";
import { useRegistros } from "./useRegistros";
import CampoCellEditor from "./components/CampoCellEditor.vue";

// Añadir Link2 al import de @lucide/vue
import {
  Copy,
  Download,
  FilterX,
  Link2,
  Loader,
  Pencil,
  Plus,
  RefreshCw,
  Search,
  Trash2,
  Upload,
} from "@lucide/vue";

// Añadir estos dos componentes
import RegistroRelacionesExpansion from "@/features/relaciones/components/RegistroRelacionesExpansion.vue";
import RegistroRelacionesDrawer from "@/features/relaciones/components/RegistroRelacionesDrawer.vue";

// Estado para filas expandidas y Drawer
const expandedRows = ref<Record<string, boolean>>({});
const registroDrawer = ref<RegistroRow | null>(null);

const props = defineProps<{
  categoria: Categoria;
  campos: CampoFormulario_Serialize[];
}>();

const emit = defineEmits<{
  /** Permite a la página recargar campos si auto_opciones agregó una opción nueva */
  camposActualizados: [];
}>();

const toast = useToast();
const confirm = useConfirm();

const {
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
} = useRegistros();

const { textoRelativo } = useTiempoRelativo(ultimaActualizacion, 10_000);

const dt = ref<InstanceType<typeof DataTable> | null>(null);
const cm = ref<InstanceType<typeof ContextMenu> | null>(null);

const filas = ref<RegistroRow[]>([]);
const registrosSeleccionados = ref<RegistroRow[]>([]);
const registroContextMenu = ref<RegistroRow | null>(null);
const editingRows = ref<RegistroRow[]>([]);
const importModalVisible = ref(false);

const BOOL_FILTER_OPTIONS = [
  { label: "Sí", value: true },
  { label: "No", value: false },
];

const camposOrdenados = computed(() =>
  [...props.campos].sort((a, b) => a.orden_tabla - b.orden_tabla),
);

const camposPorKey = computed(() => {
  const map = new Map<string, CampoFormulario_Serialize>();
  for (const c of camposOrdenados.value) {
    map.set(FIELD_KEY(c.id), c);
  }
  return map;
});

const globalFilterFields = computed(() => [
  "id",
  ...camposOrdenados.value.map((c) => FIELD_KEY(c.id)),
]);

const seleccionValida = computed(() =>
  registrosSeleccionados.value.filter((r) => r.id > 0),
);

const exportFilename = computed(() => {
  const slug = props.categoria.nombre
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_|_$/g, "");
  return `${slug || "registros"}_${new Date().toISOString().slice(0, 10)}`;
});

// --- Filtros dinámicos según TipoInput ---

function buildInitialFilters(): Record<
  string,
  { value: unknown; matchMode: string }
> {
  const f: Record<string, { value: unknown; matchMode: string }> = {
    global: { value: null, matchMode: FilterMatchMode.CONTAINS },
    id: { value: null, matchMode: FilterMatchMode.EQUALS },
  };

  for (const campo of camposOrdenados.value) {
    const key = FIELD_KEY(campo.id);
    switch (campo.tipo_input) {
      case "I":
      case "F":
      case "C":
      case "S":
      case "B":
        f[key] = { value: null, matchMode: FilterMatchMode.EQUALS };
        break;
      case "D":
        f[key] = { value: null, matchMode: FilterMatchMode.DATE_IS };
        break;
      case "M":
        f[key] = { value: null, matchMode: ARRAY_OVERLAPS_FILTER };
        break;
      default:
        f[key] = { value: null, matchMode: FilterMatchMode.CONTAINS };
    }
  }

  if (props.categoria.registrar_fechas) {
    f.fecha_hora_creacion = {
      value: null,
      matchMode: FilterMatchMode.CONTAINS,
    };
    f.fecha_hora_actualizacion = {
      value: null,
      matchMode: FilterMatchMode.CONTAINS,
    };
  }

  return f;
}

const filters = ref(buildInitialFilters());

function limpiarFiltros() {
  filters.value = buildInitialFilters();
}

// Re-cargar registros y reconstruir filtros al cambiar de categoría
watch(
  () => props.categoria.id,
  (id) => {
    registrosSeleccionados.value = [];
    editingRows.value = [];
    filters.value = buildInitialFilters();
    cargarRegistros(id);
    expandedRows.value = {};
    registroDrawer.value = null;
  },
  { immediate: true },
);

// Sincronizar filas planas cuando cambian los registros o los campos
watch(
  [registros, camposOrdenados],
  ([regs, campos]: [Registro_Serialize[], CampoFormulario_Serialize[]]) => {
    const draft = filas.value.find((f) => f.id < 0);
    const mapeadas = regs.map((r) => registroToRow(r, campos));
    filas.value = draft ? [draft, ...mapeadas] : mapeadas;
  },
  { immediate: true },
);

watch(camposOrdenados, () => {
  filters.value = buildInitialFilters();
});

// --- Creación y edición inline (row edition) ---

function agregarFilaNueva() {
  const existente = filas.value.find((f) => f.id < 0);
  if (existente) {
    toast.add({
      severity: "warn",
      summary: "Fila en creación",
      detail:
        "Guarda o cancela el nuevo registro actual antes de agregar otro.",
      life: 3000,
    });
    return;
  }

  const draft = createDraftRow(props.categoria.id, camposOrdenados.value);
  filas.value = [draft, ...filas.value];
  editingRows.value = [...editingRows.value, draft];
}

function iniciarEdicionFila(row: RegistroRow) {
  if (!editingRows.value.some((r) => r.id === row.id)) {
    editingRows.value = [...editingRows.value, row];
  }
}

function onRowEditCancel(event: DataTableRowEditCancelEvent) {
  const row = event.data as RegistroRow;
  if (row.id < 0) {
    filas.value = filas.value.filter((f) => f.id !== row.id);
  }
}

async function onRowEditSave(event: DataTableRowEditSaveEvent) {
  const newData = event.newData as RegistroRow;
  const errores = validarFilaRegistro(newData, camposOrdenados.value);

  if (errores.length > 0) {
    toast.add({
      severity: "error",
      summary: "Revisa la fila antes de guardar",
      detail: errores.join(" "),
      life: 4500,
    });
    mantenerEnEdicion(newData);
    return;
  }

  const json_values = rowToJsonValues(newData, camposOrdenados.value);
  const tieneAutoOpciones = camposOrdenados.value.some((c) => c.auto_opciones);

  if (newData.id < 0) {
    const creado = await crearRegistro({
      categoria_id: props.categoria.id,
      json_values,
    });
    if (!creado) {
      mantenerEnEdicion(newData);
      return;
    }
    filas.value = filas.value.filter((f) => f.id !== newData.id);
    if (tieneAutoOpciones) emit("camposActualizados");
    return;
  }

  const actualizado = await actualizarRegistro({
    id: newData.id,
    json_values,
  });
  if (!actualizado) {
    mantenerEnEdicion(newData);
    return;
  }
  if (tieneAutoOpciones) emit("camposActualizados");
}

function mantenerEnEdicion(row: RegistroRow) {
  filas.value = filas.value.map((f) => (f.id === row.id ? row : f));
  if (!editingRows.value.some((r) => r.id === row.id)) {
    editingRows.value = [...editingRows.value, row];
  }
}

// --- Eliminación individual y masiva ---

function confirmarEliminarFila(row: RegistroRow) {
  if (row.id < 0) {
    filas.value = filas.value.filter((f) => f.id !== row.id);
    editingRows.value = editingRows.value.filter((r) => r.id !== row.id);
    return;
  }

  confirm.require({
    message: `¿Seguro que deseas eliminar el registro #${row.id}?`,
    header: "Confirmar eliminación",
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger",
    accept: async () => {
      const ok = await eliminarRegistro(row.id);
      if (ok) {
        registrosSeleccionados.value = registrosSeleccionados.value.filter(
          (r) => r.id !== row.id,
        );
      }
    },
  });
}

function confirmarEliminarSeleccionados() {
  const ids = seleccionValida.value.map((r) => r.id);
  if (ids.length === 0) return;

  confirm.require({
    message: `¿Seguro que deseas eliminar los ${ids.length} registro(s) seleccionados?`,
    header: "Confirmar eliminación masiva",
    acceptLabel: `Eliminar (${ids.length})`,
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger",
    accept: async () => {
      const ok = await eliminarRegistrosLote(ids);
      if (ok) registrosSeleccionados.value = [];
    },
  });
}

// --- ExportCSV (DataTable nativo) ---

function exportarTodoCsv() {
  dt.value?.exportCSV();
}

function exportarSeleccionCsv() {
  if (seleccionValida.value.length === 0) return;
  dt.value?.exportCSV({ selectionOnly: true });
}

function exportCellValue({
  data,
  field,
}: {
  data: unknown;
  field: string;
}): string {
  const campo = camposPorKey.value.get(field);
  if (campo) return formatValorCelda(campo, data);
  return data === null || data === undefined ? "" : String(data);
}

// --- Copiar y ContextMenu ---

function copiarFila(row: RegistroRow) {
  copiarRegistros(
    [row],
    camposOrdenados.value,
    props.categoria.registrar_fechas,
  );
}

function copiarSeleccionados() {
  copiarRegistros(
    seleccionValida.value,
    camposOrdenados.value,
    props.categoria.registrar_fechas,
  );
}

const menuModel = [
  {
    label: "Copiar fila",
    lucideIcon: Copy,
    command: () => {
      if (registroContextMenu.value) copiarFila(registroContextMenu.value);
    },
  },
  {
    label: "Editar fila",
    lucideIcon: Pencil,
    command: () => {
      if (registroContextMenu.value)
        iniciarEdicionFila(registroContextMenu.value);
    },
  },
  {
    label: "Eliminar fila",
    lucideIcon: Trash2,
    command: () => {
      if (registroContextMenu.value)
        confirmarEliminarFila(registroContextMenu.value);
    },
  },
  {
    label: "Gestionar relaciones",
    lucideIcon: Link2,
    command: () => {
      if (registroContextMenu.value && registroContextMenu.value.id > 0) {
        registroDrawer.value = registroContextMenu.value;
      }
    },
  },
];

function onRowContextMenu(event: DataTableRowContextMenuEvent) {
  cm.value?.show(event.originalEvent);
}

function opcionesSelect(campo: CampoFormulario_Serialize) {
  return (campo.opciones ?? []).map((o) => ({
    label: o.label,
    value: o.id.toString(),
  }));
}

function dataTypeFor(
  campo: CampoFormulario_Serialize,
): "text" | "numeric" | "date" | "boolean" {
  switch (campo.tipo_input) {
    case "I":
    case "F":
    case "C":
      return "numeric";
    case "D":
      return "date";
    case "B":
      return "boolean";
    default:
      return "text";
  }
}
</script>

<template>
  <div class="flex flex-col gap-3">
    <!-- Barra superior de acciones -->
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex flex-wrap items-center gap-2">
        <Button
          label="Nuevo registro"
          size="small"
          :disabled="guardando"
          @click="agregarFilaNueva"
        >
          <template #icon><Plus size="1em" /></template>
        </Button>

        <Button
          label="Importar"
          severity="secondary"
          outlined
          size="small"
          @click="importModalVisible = true"
        >
          <template #icon><Upload size="1em" /></template>
        </Button>

        <Button
          label="Exportar CSV"
          severity="secondary"
          outlined
          size="small"
          :disabled="filas.length === 0"
          @click="exportarTodoCsv"
        >
          <template #icon><Download size="1em" /></template>
        </Button>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <IconField>
          <InputIcon>
            <Search size="1em" />
          </InputIcon>
          <InputText
            v-model="filters.global.value as string"
            placeholder="Buscar en la tabla..."
            size="small"
          />
        </IconField>

        <Button
          severity="secondary"
          text
          size="small"
          v-tooltip.top="'Limpiar filtros'"
          aria-label="Limpiar filtros"
          @click="limpiarFiltros"
        >
          <template #icon><FilterX size="1em" /></template>
        </Button>

        <span
          v-if="textoRelativo"
          class="text-xs text-surface-500 hidden sm:inline"
        >
          Actualizado {{ textoRelativo }}
        </span>

        <Button
          label="Refrescar"
          severity="secondary"
          outlined
          size="small"
          :loading="cargandoLista"
          @click="cargarRegistros()"
        >
          <template #icon>
            <RefreshCw size="1em" :class="{ 'animate-spin': cargandoLista }" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Barra contextual al seleccionar uno o más registros -->
    <div
      v-if="seleccionValida.length > 0"
      class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 rounded-lg border border-primary/30 bg-primary/5"
    >
      <span class="text-sm font-medium">
        {{ seleccionValida.length }} registro(s) seleccionado(s)
      </span>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          :label="`Copiar (${seleccionValida.length})`"
          severity="secondary"
          outlined
          size="small"
          @click="copiarSeleccionados"
        >
          <template #icon><Copy size="1em" /></template>
        </Button>

        <Button
          :label="`Exportar (${seleccionValida.length})`"
          severity="secondary"
          outlined
          size="small"
          @click="exportarSeleccionCsv"
        >
          <template #icon><Download size="1em" /></template>
        </Button>

        <Button
          :label="`Eliminar (${seleccionValida.length})`"
          severity="danger"
          outlined
          size="small"
          :loading="guardando"
          @click="confirmarEliminarSeleccionados"
        >
          <template #icon><Trash2 size="1em" /></template>
        </Button>
      </div>
    </div>

    <!-- Menú contextual (clic derecho en fila) -->
    <ContextMenu ref="cm" :model="menuModel" @hide="registroContextMenu = null">
      <template #item="{ item, props: itemProps }">
        <a v-bind="itemProps.action" class="flex items-center gap-2">
          <component :is="item.lucideIcon" v-if="item.lucideIcon" size="1em" />
          <span>{{ item.label }}</span>
        </a>
      </template>
    </ContextMenu>

    <!-- Tabla principal con filtros por columna y edición por fila -->
    <DataTable
      ref="dt"
      v-model:filters="filters"
      v-model:selection="registrosSeleccionados"
      v-model:editing-rows="editingRows"
      v-model:expanded-rows="expandedRows"
      v-model:context-menu-selection="registroContextMenu"
      :value="filas"
      :loading="cargandoLista"
      :global-filter-fields="globalFilterFields"
      :export-filename="exportFilename"
      :export-function="exportCellValue"
      data-key="id"
      edit-mode="row"
      filter-display="row"
      context-menu
      show-gridlines
      striped-rows
      removable-sort
      paginator
      :rows="15"
      :rows-per-page-options="[15, 30, 50, 100]"
      size="small"
      scrollable
      @row-edit-save="onRowEditSave"
      @row-edit-cancel="onRowEditCancel"
      @row-contextmenu="onRowContextMenu"
    >
      <Column expander header-style="width: 3rem" :exportable="false" />
      <!-- Multiselect con checkboxes -->
      <Column
        selection-mode="multiple"
        header-style="width: 3rem"
        :exportable="false"
      />

      <!-- ID -->
      <Column
        field="id"
        header="ID"
        data-type="numeric"
        sortable
        style="min-width: 6rem; width: 6.5rem"
        :show-filter-menu="false"
      >
        <template #body="{ data }">
          <Tag v-if="data.id < 0" value="NUEVO" severity="info" />
          <span v-else class="font-mono text-xs">
            {{ String(data.id).padStart(3, "0") }}
          </span>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <InputNumber
            v-model="filterModel.value"
            placeholder="#"
            :max-fraction-digits="0"
            size="small"
            fluid
            @update:model-value="filterCallback()"
          />
        </template>
      </Column>

      <!-- Columnas dinámicas guiadas por campos del formulario -->
      <Column
        v-for="campo in camposOrdenados"
        :key="campo.id"
        :field="FIELD_KEY(campo.id)"
        :header="campo.nombre_campo"
        :data-type="dataTypeFor(campo)"
        sortable
        :show-filter-menu="
          campo.tipo_input === 'I' ||
          campo.tipo_input === 'F' ||
          campo.tipo_input === 'C' ||
          campo.tipo_input === 'D'
        "
        style="min-width: 11rem"
      >
        <template #header>
          <span v-tooltip.top="campo.help_tool ?? undefined">
            {{ campo.nombre_campo }}
            <span v-if="campo.es_obligatorio" class="text-red-500 ml-0.5"
              >*</span
            >
          </span>
        </template>

        <!-- Visualización de celda -->
        <template #body="{ data }">
          <BoolChip
            v-if="
              campo.tipo_input === 'B' && data[FIELD_KEY(campo.id)] !== null
            "
            :value="Boolean(data[FIELD_KEY(campo.id)])"
          />

          <div
            v-else-if="
              campo.tipo_input === 'M' &&
              Array.isArray(data[FIELD_KEY(campo.id)])
            "
            class="flex flex-wrap gap-1"
          >
            <Chip
              v-for="item in data[FIELD_KEY(campo.id)]"
              :key="item"
              :label="item"
              class="text-xs!"
            />
          </div>

          <Tag
            v-else-if="campo.tipo_input === 'S' && data[FIELD_KEY(campo.id)]"
            :value="String(data[FIELD_KEY(campo.id)])"
            severity="secondary"
          />

          <span v-else class="text-sm">
            {{ formatValorCelda(campo, data[FIELD_KEY(campo.id)]) || "—" }}
          </span>
        </template>

        <!-- Editor inline por fila -->
        <template #editor="{ data, field }">
          <CampoCellEditor v-model="data[field]" :campo="campo" />
        </template>

        <!-- Filtro según tipo de dato -->
        <template #filter="{ filterModel, filterCallback }">
          <!-- Entero / Decimal / Moneda -->
          <InputNumber
            v-if="
              campo.tipo_input === 'I' ||
              campo.tipo_input === 'F' ||
              campo.tipo_input === 'C'
            "
            v-model="filterModel.value"
            :max-fraction-digits="campo.tipo_input === 'I' ? 0 : 4"
            placeholder="Filtrar..."
            size="small"
            fluid
            @update:model-value="filterCallback()"
          />

          <!-- Fecha -->
          <DatePicker
            v-else-if="campo.tipo_input === 'D'"
            v-model="filterModel.value"
            date-format="yy-mm-dd"
            placeholder="YYYY-MM-DD"
            show-button-bar
            size="small"
            fluid
            @date-select="filterCallback()"
            @clear-click="filterCallback()"
          />

          <!-- Selección única -->
          <Select
            v-else-if="campo.tipo_input === 'S'"
            v-model="filterModel.value"
            :options="opcionesSelect(campo)"
            option-label="label"
            option-value="value"
            placeholder="Todos"
            show-clear
            size="small"
            fluid
            @change="filterCallback()"
          />

          <!-- Selección múltiple (con checkboxes) -->
          <MultiSelect
            v-else-if="campo.tipo_input === 'M'"
            v-model="filterModel.value"
            :options="opcionesSelect(campo)"
            option-label="label"
            option-value="value"
            placeholder="Filtrar..."
            :max-selected-labels="1"
            size="small"
            fluid
            @change="filterCallback()"
          />

          <!-- Booleano -->
          <Select
            v-else-if="campo.tipo_input === 'B'"
            v-model="filterModel.value"
            :options="BOOL_FILTER_OPTIONS"
            option-label="label"
            option-value="value"
            placeholder="Todos"
            show-clear
            size="small"
            fluid
            @change="filterCallback()"
          />

          <!-- Texto / Área de texto / Hora -->
          <InputText
            v-else
            v-model="filterModel.value"
            :type="campo.tipo_input === 'H' ? 'time' : 'text'"
            placeholder="Filtrar..."
            size="small"
            fluid
            @input="filterCallback()"
          />
        </template>
      </Column>

      <!-- Fechas automáticas de la categoría (solo lectura) -->
      <Column
        v-if="categoria.registrar_fechas"
        field="fecha_hora_creacion"
        header="Creado"
        sortable
        style="min-width: 11rem"
        :show-filter-menu="false"
      >
        <template #body="{ data }">
          <span class="text-xs text-surface-500">
            {{ data.fecha_hora_creacion ?? "—" }}
          </span>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <InputText
            v-model="filterModel.value"
            placeholder="Filtrar..."
            size="small"
            fluid
            @input="filterCallback()"
          />
        </template>
      </Column>

      <Column
        v-if="categoria.registrar_fechas"
        field="fecha_hora_actualizacion"
        header="Actualizado"
        sortable
        style="min-width: 11rem"
        :show-filter-menu="false"
      >
        <template #body="{ data }">
          <span class="text-xs text-surface-500">
            {{ data.fecha_hora_actualizacion ?? "—" }}
          </span>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <InputText
            v-model="filterModel.value"
            placeholder="Filtrar..."
            size="small"
            fluid
            @input="filterCallback()"
          />
        </template>
      </Column>

      <!-- Controles nativos de row edition (Editar / Guardar / Cancelar) -->
      <Column
        :row-editor="true"
        :exportable="false"
        style="width: 6.5rem; min-width: 6.5rem"
        body-style="text-align: center"
      />

      <!-- Acciones rápidas por fila -->
      <Column
        header="Acciones"
        :exportable="false"
        style="width: 6rem; min-width: 6rem"
      >
        <template #body="{ data }">
          <div class="flex items-center gap-1">
            <Button
              v-if="data.id > 0"
              severity="contrast"
              text
              rounded
              size="small"
              aria-label="Copiar fila"
              v-tooltip.top="'Copiar fila'"
              @click="copiarFila(data)"
            >
              <template #icon><Copy size="1em" /></template>
            </Button>

            <Button
              severity="danger"
              text
              rounded
              size="small"
              aria-label="Eliminar registro"
              v-tooltip.top="'Eliminar'"
              @click="confirmarEliminarFila(data)"
            >
              <template #icon><Trash2 size="1em" /></template>
            </Button>
            <Button
              v-if="data.id > 0"
              severity="secondary"
              text
              rounded
              size="small"
              aria-label="Relaciones"
              v-tooltip.top="'Relaciones'"
              @click="registroDrawer = data"
            >
              <template #icon><Link2 size="1em" /></template>
            </Button>
          </div>
        </template>
      </Column>

      <template #expansion="{ data }">
        <RegistroRelacionesExpansion
          v-if="data.id > 0"
          :registro-id="data.id"
          :categoria="categoria"
          @open-drawer="registroDrawer = data"
        />
        <p v-else class="py-2 text-center text-xs italic text-surface-500">
          Guarda el registro primero para poder vincular relaciones.
        </p>
      </template>

      <template #loading>
        <div class="flex flex-col items-center gap-2">
          <Loader :size="36" class="animate-spin text-primary" />
          <span class="text-sm text-surface-600 dark:text-surface-300">
            Cargando registros…
          </span>
        </div>
      </template>

      <template #empty>
        <div class="py-8 text-center text-sm text-surface-500">
          No hay registros que coincidan con los filtros actuales.
        </div>
      </template>
    </DataTable>

    <!-- Modal vacío de importación (placeholder) -->
    <Dialog
      v-model:visible="importModalVisible"
      modal
      header="Importar registros"
      :style="{ width: '32rem' }"
      :breakpoints="{ '640px': '95vw' }"
    >
      <p class="py-6 text-center text-sm text-surface-500">
        El asistente de importación por lotes se implementará más adelante.
      </p>
      <template #footer>
        <Button
          label="Cerrar"
          severity="secondary"
          outlined
          size="small"
          @click="importModalVisible = false"
        />
      </template>
    </Dialog>

    <RegistroRelacionesDrawer
      :registro="registroDrawer"
      :categoria="categoria"
      :campos="camposOrdenados"
      @close="registroDrawer = null"
    />
  </div>
</template>
