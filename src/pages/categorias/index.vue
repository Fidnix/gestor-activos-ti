<script setup lang="ts">
import { Categoria } from "@/bindings.ts";
import BoolChip from "@/components/BoolChip.vue";
import CategoryIcon from "@/components/CategoryIcon.vue";
import TipoCategoriaChip from "@/components/TipoCategoriaChip.vue";
import { useTiempoRelativo } from "@/composables/useTiempoRelativo";
import { useCategorias } from "@/features/categoria/useCategoria";
import {
  Copy,
  Eye,
  Pencil,
  Plus,
  RefreshCw,
  Trash2,
  LoaderCircle,
} from "@lucide/vue";
import { Button, ContextMenu, useToast } from "primevue";
import Column from "primevue/column";
import DataTable, { DataTableRowContextMenuEvent } from "primevue/datatable";
import { MenuItem } from "primevue/menuitem";
import { onMounted, ref, useTemplateRef } from "vue";
import { useRouter } from "vue-router";

definePage({
  meta: {
    title: "Categorías",
  },
});

const toast = useToast();
const router = useRouter();

const cm = useTemplateRef("cm");
const categoriaContextMenu = ref<Categoria | null>(null);
const categoriasSeleccionadas = ref<Categoria[]>([]);
const menuModel: MenuItem[] = [
  {
    label: "Copiar",
    icon: "pi pi-copy",
    command: () => {
      copiarHandler(categoriaContextMenu.value);
    },
  },
  {
    label: "Editar",
    icon: "pi pi-pencil",
    command: () => {
      if (categoriaContextMenu.value)
        router.push(`/categorias/${categoriaContextMenu.value.id}/editar`);
    },
  },
  {
    label: "Ver",
    icon: "pi pi-eye",
    command: () => {
      if (categoriaContextMenu.value)
        router.push(`/categorias/${categoriaContextMenu.value.id}/ver`);
    },
  },
  {
    label: "Eliminar",
    icon: "pi pi-trash",
    command: () => {
      eliminarHandler(categoriaContextMenu.value);
    },
  },
];
const { categorias, cargandoLista, cargarCategorias, ultimaActualizacion } =
  useCategorias();
const { textoRelativo } = useTiempoRelativo(ultimaActualizacion);

const onRowContextMenu = (event: DataTableRowContextMenuEvent) => {
  cm.value?.show(event.originalEvent);
};

const copiarHandler = async (data: Categoria | null) => {
  if (data === null) {
    toast.add({ severity: "error", summary: "Categoría no escogida" });
    return;
  }
  const texto = `${data.id}\n${data.icono}\n${data.nombre}\n${data.tipo}\n${String(data.registrar_fechas)}`;
  try {
    await navigator.clipboard.writeText(texto);
    toast.add({
      severity: "secondary",
      summary: "Fila copiado en portapapeles",
    });
  } catch (error) {
    toast.add({
      severity: "error",
      summary: "Error al copiar en portapapeles",
    });
  }
};

// TODO: Funciones eliminar con los comandos de tauri
const eliminarHandler = (data: Categoria | null) => {
  if (data === null) {
    toast.add({ severity: "error", summary: "Categoría no escogida" });
    return;
  }
  toast.add({
    severity: "error",
    summary: "Eliminación no implementada",
    detail: "Mejor ponte a chambear webon. Implementa para eliminar " + data.id,
  });
};

const eliminarSeleccionadosHandler = async () => {
  toast.add({
    severity: "error",
    summary: "Eliminación no implementada",
    detail:
      "Mejor ponte a chambear webon. Implementa para eliminar " +
      categoriasSeleccionadas.value.length +
      " datos",
  });
};

onMounted(() => {
  cargarCategorias();
});
</script>

<template>
  <div class="w-full">
    <div class="flex items-center gap-2 px-3 py-2">
      <div class="flex-1"></div>
      <Button
        v-if="categoriasSeleccionadas.length"
        size="small"
        severity="danger"
        variant="outlined"
        @click="eliminarSeleccionadosHandler"
      >
        <Trash2 class="mr-1" />
        Delete {{ categoriasSeleccionadas.length }}
      </Button>
      <Button
        label="Refrescar"
        severity="secondary"
        outlined
        size="small"
        :loading="cargandoLista"
        @click="cargarCategorias()"
      >
        <RefreshCw size="1em" :class="{ 'animate-spin': cargandoLista }" />
        <span
          v-if="ultimaActualizacion"
          class="text-xs text-surface-500"
          :title="ultimaActualizacion.toLocaleTimeString()"
        >
          Actualizado {{ textoRelativo }}
        </span>
      </Button>
      <Button as="router-link" to="/categorias/crear" size="small">
        <Plus />
        Registrar categoría
      </Button>
    </div>
    <!-- TODO: Filtros específicos en cada columna -->
    <DataTable
      :value="categorias"
      dataKey="id"
      tableStyle="min-width: 50rem"
      showGridlines
      stripedRows
      :loading="cargandoLista"
      v-model:selection="categoriasSeleccionadas"
      contextMenu
      v-model:contextMenuSelection="categoriaContextMenu"
      @row-contextmenu="onRowContextMenu"
    >
      <Column selectionMode="multiple" headerStyle="width: 3rem"></Column>

      <Column field="id" header="ID" />

      <Column field="icono" header="Icono">
        <template #body="{ data: { icono } }">
          <CategoryIcon :name="icono" />
        </template>
      </Column>

      <Column field="nombre" header="Nombre" />

      <Column field="tipo" header="Tipo">
        <template #body="{ data: { tipo } }">
          <TipoCategoriaChip :tipo="tipo" />
        </template>
      </Column>

      <Column field="registrar_fechas" header="Registra fechas">
        <template #body="{ data: { registrar_fechas } }">
          <BoolChip :value="registrar_fechas" />
        </template>
      </Column>

      <Column header="Acciones" :exportable="false" style="width: 9rem">
        <template #body="{ data }: { data: Categoria }">
          <div class="flex items-center gap-1">
            <Button
              severity="contrast"
              text
              rounded
              size="small"
              aria-label="Copiar detalle"
              @click="copiarHandler(data)"
            >
              <Copy size="1em" />
            </Button>
            <Button
              as="router-link"
              :to="`/categorias/${data.id}/editar`"
              severity="secondary"
              text
              rounded
              size="small"
              aria-label="Editar"
            >
              <Pencil size="1em" />
            </Button>

            <Button
              as="router-link"
              :to="`/categorias/${data.id}/ver`"
              severity="secondary"
              text
              rounded
              size="small"
              aria-label="Ver detalle"
            >
              <Eye size="1em" />
            </Button>

            <Button
              severity="danger"
              text
              rounded
              size="small"
              aria-label="Eliminar"
              @click="eliminarHandler(data)"
            >
              <Trash2 size="1em" />
            </Button>
          </div>
        </template>
      </Column>
      <template #loading>
        <div class="flex flex-col items-center gap-2">
          <LoaderCircle :size="40" class="animate-spin text-primary" />
          <span class="text-sm text-surface-600 dark:text-surface-300"
            >Cargando categorias…</span
          >
        </div>
      </template>
    </DataTable>

    <ContextMenu
      ref="cm"
      :model="menuModel"
      @hide="categoriaContextMenu = null"
    >
    </ContextMenu>
  </div>
</template>
