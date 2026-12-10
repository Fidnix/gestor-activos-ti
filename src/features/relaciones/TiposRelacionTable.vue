<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { FilterMatchMode } from "primevue/api";
import {
  Eye,
  FilterX,
  Link2,
  Loader,
  Pencil,
  Plus,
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
import type { Categoria, TipoRelacion } from "@/bindings";
import BoolChip from "@/components/BoolChip.vue";
import DynamicIcon from "@/components/DynamicIcon.vue";
import { useTiempoRelativo } from "@/composables/useTiempoRelativo";
import { colorPorTipoRelacion } from "@/features/historial/historial.helpers";
import {
  CARDINALIDAD_OPTIONS,
  CARDINALIDAD_SEVERITY,
} from "./tipoRelacion.schema";
import { useTiposRelacion } from "./useTiposRelacion";

interface TipoRelacionRow extends TipoRelacion {
  origenNombre: string;
  origenIcono: string | null;
  destinoNombre: string;
  destinoIcono: string | null;
}

const props = defineProps<{
  categorias: Categoria[];
}>();

const router = useRouter();
const confirm = useConfirm();

const {
  tiposRelacion,
  cargandoLista,
  guardando,
  ultimaActualizacion,
  cargarTiposRelacion,
  eliminarTipoRelacion,
} = useTiposRelacion();

const { textoRelativo } = useTiempoRelativo(ultimaActualizacion, 10_000);

const cm = ref<InstanceType<typeof ContextMenu> | null>(null);
const seleccionados = ref<TipoRelacionRow[]>([]);
const filaContextMenu = ref<TipoRelacionRow | null>(null);

const BOOL_FILTER_OPTIONS = [
  { label: "Sí", value: true },
  { label: "No", value: false },
];

const categoriasPorId = computed(() => {
  const map = new Map<number, Categoria>();
  for (const cat of props.categorias) {
    map.set(cat.id, cat);
  }
  return map;
});

const filas = computed<TipoRelacionRow[]>(() =>
  tiposRelacion.value.map((rel) => {
    const origen = categoriasPorId.value.get(rel.categoria_origen_id);
    const destino = categoriasPorId.value.get(rel.categoria_destino_id);
    return {
      ...rel,
      origenNombre: origen?.nombre ?? `Categoría #${rel.categoria_origen_id}`,
      origenIcono: origen?.icono ?? null,
      destinoNombre:
        destino?.nombre ?? `Categoría #${rel.categoria_destino_id}`,
      destinoIcono: destino?.icono ?? null,
    };
  }),
);

function buildInitialFilters(): DataTableFilterMeta {
  return {
    global: { value: null, matchMode: FilterMatchMode.CONTAINS },
    id: { value: null, matchMode: FilterMatchMode.EQUALS },
    nombre: { value: null, matchMode: FilterMatchMode.CONTAINS },
    categoria_origen_id: { value: null, matchMode: FilterMatchMode.EQUALS },
    categoria_destino_id: { value: null, matchMode: FilterMatchMode.EQUALS },
    cardinalidad: { value: null, matchMode: FilterMatchMode.EQUALS },
    guardar_historial: { value: null, matchMode: FilterMatchMode.EQUALS },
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

function confirmarEliminar(row: TipoRelacionRow) {
  confirm.require({
    message: `¿Seguro que deseas eliminar el tipo de relación "${row.nombre}"?`,
    header: "Confirmar eliminación",
    acceptLabel: "Eliminar",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger",
    accept: async () => {
      const ok = await eliminarTipoRelacion(row);
      if (ok) {
        seleccionados.value = seleccionados.value.filter(
          (r) => r.id !== row.id,
        );
      }
    },
  });
}

const menuModel = [
  {
    label: "Editar",
    lucideIcon: Pencil,
    command: () => {
      if (filaContextMenu.value) {
        router.push(`/relaciones/${filaContextMenu.value.id}/editar`);
      }
    },
  },
  {
    label: "Ver detalle",
    lucideIcon: Eye,
    command: () => {
      if (filaContextMenu.value) {
        router.push(`/relaciones/${filaContextMenu.value.id}/ver`);
      }
    },
  },
  {
    label: "Eliminar",
    lucideIcon: Trash2,
    command: () => {
      if (filaContextMenu.value) {
        confirmarEliminar(filaContextMenu.value);
      }
    },
  },
];

function onRowContextMenu(event: DataTableRowContextMenuEvent) {
  cm.value?.show(event.originalEvent);
}

onMounted(() => {
  cargarTiposRelacion(null);
});
</script>

<template>
  <div class="flex flex-col gap-3">
    <p class="text-sm text-surface-600 dark:text-surface-400">
      Define las reglas de vinculación entre categorías, su cardinalidad y si
      registran trazabilidad histórica.
    </p>

    <!-- Barra superior -->
    <div class="flex flex-wrap items-center justify-between gap-2">
      <Button
        as="router-link"
        to="/relaciones/crear"
        label="Nuevo tipo de relación"
        size="small"
      >
        <template #icon><Plus size="1em" /></template>
      </Button>

      <div class="flex flex-wrap items-center gap-2">
        <IconField>
          <InputIcon>
            <Search size="1em" />
          </InputIcon>
          <InputText
            v-model="globalSearch"
            placeholder="Buscar relación..."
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
          @click="cargarTiposRelacion(null)"
        >
          <template #icon>
            <RefreshCw size="1em" :class="{ 'animate-spin': cargandoLista }" />
          </template>
        </Button>
      </div>
    </div>

    <!-- Menú contextual -->
    <ContextMenu ref="cm" :model="menuModel" @hide="filaContextMenu = null">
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
      v-model:selection="seleccionados"
      v-model:context-menu-selection="filaContextMenu"
      :value="filas"
      :loading="cargandoLista"
      :global-filter-fields="[
        'id',
        'nombre',
        'origenNombre',
        'destinoNombre',
        'cardinalidad',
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

      <!-- Nombre + punto de color determinista del timeline -->
      <Column
        field="nombre"
        header="Nombre"
        sortable
        :show-filter-menu="false"
        style="min-width: 14rem"
      >
        <template #body="{ data }: { data: TipoRelacionRow }">
          <div class="flex items-center gap-2">
            <span
              class="h-2.5 w-2.5 shrink-0 rounded-full"
              :style="{
                backgroundColor: colorPorTipoRelacion(data.id).accent,
              }"
            />
            <span class="font-medium">{{ data.nombre }}</span>
          </div>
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

      <!-- Categoría Origen -->
      <Column
        field="categoria_origen_id"
        header="Origen"
        sortable
        :show-filter-menu="false"
        style="min-width: 13rem"
      >
        <template #body="{ data }: { data: TipoRelacionRow }">
          <div class="flex items-center gap-2 text-sm">
            <DynamicIcon :name="data.origenIcono" class="text-surface-500" />
            <span>{{ data.origenNombre }}</span>
          </div>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <Select
            v-model="filterModel.value"
            :options="categorias"
            option-label="nombre"
            option-value="id"
            placeholder="Todas"
            filter
            show-clear
            size="small"
            fluid
            @change="filterCallback()"
          />
        </template>
      </Column>

      <!-- Categoría Destino -->
      <Column
        field="categoria_destino_id"
        header="Destino"
        sortable
        :show-filter-menu="false"
        style="min-width: 13rem"
      >
        <template #body="{ data }: { data: TipoRelacionRow }">
          <div class="flex items-center gap-2 text-sm">
            <DynamicIcon :name="data.destinoIcono" class="text-surface-500" />
            <span>{{ data.destinoNombre }}</span>
          </div>
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <Select
            v-model="filterModel.value"
            :options="categorias"
            option-label="nombre"
            option-value="id"
            placeholder="Todas"
            filter
            show-clear
            size="small"
            fluid
            @change="filterCallback()"
          />
        </template>
      </Column>

      <!-- Cardinalidad -->
      <Column
        field="cardinalidad"
        header="Cardinalidad"
        sortable
        :show-filter-menu="false"
        style="width: 9.5rem; min-width: 9rem"
      >
        <template #body="{ data }: { data: TipoRelacionRow }">
          <Tag
            :value="data.cardinalidad"
            :severity="CARDINALIDAD_SEVERITY[data.cardinalidad]"
            class="font-mono! font-semibold!"
          />
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <Select
            v-model="filterModel.value"
            :options="CARDINALIDAD_OPTIONS"
            option-label="value"
            option-value="value"
            placeholder="Todas"
            show-clear
            size="small"
            fluid
            @change="filterCallback()"
          />
        </template>
      </Column>

      <!-- Guardar historial -->
      <Column
        field="guardar_historial"
        header="Historial"
        data-type="boolean"
        sortable
        :show-filter-menu="false"
        style="width: 9rem; min-width: 8.5rem"
      >
        <template #body="{ data }">
          <BoolChip :value="data.guardar_historial" />
        </template>
        <template #filter="{ filterModel, filterCallback }">
          <Select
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
        </template>
      </Column>

      <!-- Acciones -->
      <Column
        header="Acciones"
        :exportable="false"
        style="width: 8.5rem; min-width: 8.5rem"
      >
        <template #body="{ data }: { data: TipoRelacionRow }">
          <div class="flex items-center gap-1">
            <Button
              as="router-link"
              :to="`/relaciones/${data.id}/editar`"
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
              :to="`/relaciones/${data.id}/ver`"
              severity="secondary"
              text
              rounded
              size="small"
              aria-label="Ver detalle"
              v-tooltip.top="'Ver detalle'"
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
            Cargando tipos de relación…
          </span>
        </div>
      </template>

      <template #empty>
        <div
          class="flex flex-col items-center justify-center gap-1.5 py-8 text-sm text-surface-500"
        >
          <Link2 :size="24" />
          <span>No hay tipos de relación registrados.</span>
        </div>
      </template>
    </DataTable>
  </div>
</template>
