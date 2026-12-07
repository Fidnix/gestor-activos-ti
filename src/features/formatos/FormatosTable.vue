<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { FilterMatchMode } from "primevue/api";
import {
  Eye,
  FilePlus,
  FilterX,
  Loader,
  Pencil,
  Play,
  RefreshCw,
  Search,
  Trash2,
} from "@lucide/vue";
import {
  Button,
  Column,
  ContextMenu,
  DataTable,
  IconField,
  InputIcon,
  InputNumber,
  InputText,
  Select,
  Tag,
  useConfirm,
} from "primevue";
import type {
  DataTableFilterMeta,
  DataTableFilterMetaData,
  DataTableRowContextMenuEvent,
} from "primevue/datatable";
import type { FormatoExportacion_Serialize, TipoFormato } from "@/bindings";
import { useTiempoRelativo } from "@/composables/useTiempoRelativo";
import { useFormatos } from "./useFormatos";
import GenerarDocumentoDialog from "./components/GenerarDocumentoDialog.vue";

const router = useRouter();
const confirm = useConfirm();

const {
  formatos,
  cargandoLista,
  guardando,
  ultimaActualizacion,
  cargarFormatos,
  eliminarFormato,
} = useFormatos();

const { textoRelativo } = useTiempoRelativo(ultimaActualizacion, 10_000);

const cm = ref<InstanceType<typeof ContextMenu> | null>(null);
const formatosSeleccionados = ref<FormatoExportacion_Serialize[]>([]);
const formatoContextMenu = ref<FormatoExportacion_Serialize | null>(null);
const formatoAGenerar = ref<FormatoExportacion_Serialize | null>(null);

const FORMATO_TAG_SEVERITY: Record<
  TipoFormato,
  "info" | "success" | "warn" | "secondary"
> = {
  docx: "info",
  xlsx: "success",
  csv: "warn",
  json: "secondary",
};

const EXTENSION_FILTER_OPTIONS: { label: string; value: TipoFormato }[] = [
  { label: ".docx", value: "docx" },
  { label: ".xlsx", value: "xlsx" },
  { label: ".csv", value: "csv" },
  { label: ".json", value: "json" },
];

const GENERACION_FILTER_OPTIONS = [
  { label: "Múltiples (1 por registro)", value: true },
  { label: "Único (Consolidado)", value: false },
];

function buildInitialFilters(): DataTableFilterMeta {
  return {
    global: { value: null, matchMode: FilterMatchMode.CONTAINS },
    id: { value: null, matchMode: FilterMatchMode.EQUALS },
    nombre: { value: null, matchMode: FilterMatchMode.CONTAINS },
    tipo_formato: { value: null, matchMode: FilterMatchMode.EQUALS },
    nombre_formato: { value: null, matchMode: FilterMatchMode.CONTAINS },
    ruta_archivo: { value: null, matchMode: FilterMatchMode.CONTAINS },
    generar_multiples_archivos: {
      value: null,
      matchMode: FilterMatchMode.EQUALS,
    },
  };
}

const filters = ref<DataTableFilterMeta>(buildInitialFilters());

const globalSearch = computed<string>({
  get: () => {
    const meta = filters.value.global as DataTableFilterMetaData | undefined;
    return typeof meta?.value === "string" ? meta.value : "";
  },
  set: (val) => {
    filters.value.global = {
      value: val || null,
      matchMode: FilterMatchMode.CONTAINS,
    };
  },
});

function limpiarFiltros() {
  filters.value = buildInitialFilters();
}

function extraerNombreArchivo(ruta: string): string {
  return ruta.split(/[/\\]/).pop() ?? ruta;
}

function confirmarEliminar(formato: FormatoExportacion_Serialize) {
  confirm.require({
    message: `¿Seguro que deseas eliminar el formato "${formato.nombre}"?`,
    header: "Confirmar eliminación",
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger",
    accept: async () => {
      const ok = await eliminarFormato(formato);
      if (ok) {
        formatosSeleccionados.value = formatosSeleccionados.value.filter(
          (f) => f.id !== formato.id,
        );
      }
    },
  });
}

const menuModel = [
  {
    label: "Generar documento",
    lucideIcon: Play,
    command: () => {
      if (formatoContextMenu.value) {
        formatoAGenerar.value = formatoContextMenu.value;
      }
    },
  },
  {
    label: "Editar",
    lucideIcon: Pencil,
    command: () => {
      if (formatoContextMenu.value) {
        router.push(`/formatos/${formatoContextMenu.value.id}/editar`);
      }
    },
  },
  {
    label: "Ver configuración",
    lucideIcon: Eye,
    command: () => {
      if (formatoContextMenu.value) {
        router.push(`/formatos/${formatoContextMenu.value.id}/ver`);
      }
    },
  },
  {
    label: "Eliminar",
    lucideIcon: Trash2,
    command: () => {
      if (formatoContextMenu.value) {
        confirmarEliminar(formatoContextMenu.value);
      }
    },
  },
];

function onRowContextMenu(event: DataTableRowContextMenuEvent) {
  cm.value?.show(event.originalEvent);
}

onMounted(() => {
  cargarFormatos();
});
</script>

<template>
  <div class="flex flex-col gap-3">
    <p class="text-sm text-surface-600 dark:text-surface-400">
      Formatos de exportación (DOCX, XLSX, CSV, JSON) vinculados a consultas
      SQL.
    </p>

    <!-- Barra superior -->
    <div class="flex flex-wrap items-center justify-between gap-2">
      <Button
        as="router-link"
        to="/formatos/crear"
        label="Registrar nuevo formato"
        size="small"
      >
        <template #icon><FilePlus size="1em" /></template>
      </Button>

      <div class="flex flex-wrap items-center gap-2">
        <IconField>
          <InputIcon>
            <Search size="1em" />
          </InputIcon>
          <InputText
            v-model="globalSearch"
            placeholder="Buscar formato..."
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
          class="hidden text-xs text-surface-500 sm:inline"
        >
          Actualizado {{ textoRelativo }}
        </span>

        <Button
          label="Refrescar"
          severity="secondary"
          outlined
          size="small"
          :loading="cargandoLista"
          @click="cargarFormatos()"
        >
          <template #icon>
            <RefreshCw size="1em" :class="{ 'animate-spin': cargandoLista }" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Menú contextual -->
    <ContextMenu ref="cm" :model="menuModel" @hide="formatoContextMenu = null">
      <template #item="{ item, props: itemProps }">
        <a v-bind="itemProps.action" class="flex items-center gap-2">
          <component :is="item.lucideIcon" v-if="item.lucideIcon" size="1em" />
          <span>{{ item.label }}</span>
        </a>
      </template>
    </ContextMenu>

    <!-- Tabla principal -->
    <DataTable
      v-model:filters="filters"
      v-model:selection="formatosSeleccionados"
      v-model:context-menu-selection="formatoContextMenu"
      :value="formatos"
      :loading="cargandoLista"
      :global-filter-fields="[
        'id',
        'nombre',
        'tipo_formato',
        'nombre_formato',
        'ruta_archivo',
      ]"
      data-key="id"
      filter-display="row"
      context-menu
      show-gridlines
      striped-rows
      removable-sort
      paginator
      :rows="15"
      :rows-per-page-options="[15, 30, 50]"
      size="small"
      scrollable
      @row-contextmenu="onRowContextMenu"
    >
      <Column selection-mode="multiple" header-style="width: 3rem" />

      <!-- ID -->
      <Column
        field="id"
        header="ID"
        data-type="numeric"
        sortable
        :show-filter-menu="false"
        style="width: 6.5rem; min-width: 6rem"
      >
        <template #body="{ data }">
          <span class="font-mono text-xs">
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

      <!-- Nombre -->
      <Column
        field="nombre"
        header="Nombre"
        sortable
        :show-filter-menu="false"
        style="min-width: 14rem"
      >
        <template #body="{ data }">
          <span class="font-medium">{{ data.nombre }}</span>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <InputText
            v-model="filterModel.value"
            placeholder="Filtrar nombre..."
            size="small"
            fluid
            @input="filterCallback()"
          />
        </template>
      </Column>

      <!-- Extensión -->
      <Column
        field="tipo_formato"
        header="Extensión"
        sortable
        :show-filter-menu="false"
        style="width: 9rem; min-width: 8.5rem"
      >
        <template #body="{ data }: { data: FormatoExportacion_Serialize }">
          <Tag
            :value="`.${data.tipo_formato}`"
            :severity="FORMATO_TAG_SEVERITY[data.tipo_formato]"
            class="font-mono! font-semibold!"
          />
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <Select
            v-model="filterModel.value"
            :options="EXTENSION_FILTER_OPTIONS"
            option-label="label"
            option-value="value"
            placeholder="Todas"
            show-clear
            size="small"
            fluid
            @change="filterCallback()"
          />
        </template>
      </Column>

      <!-- Patrón de archivo -->
      <Column
        field="nombre_formato"
        header="Patrón de archivo"
        sortable
        :show-filter-menu="false"
        style="min-width: 15rem"
      >
        <template #body="{ data }">
          <span
            class="font-mono text-xs text-surface-600 dark:text-surface-400"
          >
            {{ data.nombre_formato }}
          </span>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <InputText
            v-model="filterModel.value"
            placeholder="Filtrar patrón..."
            size="small"
            fluid
            @input="filterCallback()"
          />
        </template>
      </Column>

      <!-- Plantilla -->
      <Column
        field="ruta_archivo"
        header="Plantilla"
        sortable
        :show-filter-menu="false"
        style="min-width: 13rem"
      >
        <template #body="{ data }">
          <span
            v-if="!data.ruta_archivo"
            class="font-mono text-xs italic text-surface-400"
          >
            NULL
          </span>
          <span
            v-else
            v-tooltip.top="data.ruta_archivo"
            class="block max-w-56 truncate text-sm"
          >
            {{ extraerNombreArchivo(data.ruta_archivo) }}
          </span>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <InputText
            v-model="filterModel.value"
            placeholder="Filtrar plantilla..."
            size="small"
            fluid
            @input="filterCallback()"
          />
        </template>
      </Column>

      <!-- Generación -->
      <Column
        field="generar_multiples_archivos"
        header="Generación"
        data-type="boolean"
        sortable
        :show-filter-menu="false"
        style="min-width: 13rem"
      >
        <template #body="{ data }">
          <Tag
            :value="
              data.generar_multiples_archivos
                ? 'Múltiples (1 por registro)'
                : 'Único (Consolidado)'
            "
            :severity="data.generar_multiples_archivos ? 'info' : 'success'"
            rounded
          />
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <Select
            v-model="filterModel.value"
            :options="GENERACION_FILTER_OPTIONS"
            option-label="label"
            option-value="value"
            placeholder="Todos"
            show-clear
            size="small"
            fluid
            @change="filterCallback()"
          />
        </template>
      </Column>

      <!-- Acciones -->
      <Column
        header="Acciones"
        :exportable="false"
        style="width: 10.5rem; min-width: 10.5rem"
      >
        <template #body="{ data }: { data: FormatoExportacion_Serialize }">
          <div class="flex items-center gap-1">
            <Button
              severity="primary"
              text
              rounded
              size="small"
              aria-label="Generar documento"
              v-tooltip.top="'Generar documento'"
              @click="formatoAGenerar = data"
            >
              <template #icon><Play size="1em" /></template>
            </Button>

            <Button
              as="router-link"
              :to="`/formatos/${data.id}/editar`"
              severity="secondary"
              text
              rounded
              size="small"
              aria-label="Editar"
              v-tooltip.top="'Editar'"
            >
              <template #icon><Pencil size="1em" /></template>
            </Button>

            <Button
              as="router-link"
              :to="`/formatos/${data.id}/ver`"
              severity="secondary"
              text
              rounded
              size="small"
              aria-label="Ver configuración"
              v-tooltip.top="'Ver configuración'"
            >
              <template #icon><Eye size="1em" /></template>
            </Button>

            <Button
              severity="danger"
              text
              rounded
              size="small"
              aria-label="Eliminar"
              v-tooltip.top="'Eliminar'"
              :disabled="guardando"
              @click="confirmarEliminar(data)"
            >
              <template #icon><Trash2 size="1em" /></template>
            </Button>
          </div>
        </template>
      </Column>

      <template #loading>
        <div class="flex flex-col items-center gap-2">
          <Loader :size="36" class="animate-spin text-primary" />
          <span class="text-sm text-surface-600 dark:text-surface-300">
            Cargando formatos…
          </span>
        </div>
      </template>

      <template #empty>
        <div class="py-8 text-center text-sm text-surface-500">
          No hay formatos de exportación registrados.
        </div>
      </template>
    </DataTable>

    <!-- Modal de generación -->
    <GenerarDocumentoDialog
      :formato="formatoAGenerar"
      @close="formatoAGenerar = null"
    />
  </div>
</template>
