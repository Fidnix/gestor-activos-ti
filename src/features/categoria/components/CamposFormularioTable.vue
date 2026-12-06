<script setup lang="ts">
import { ref } from "vue";
import { Pencil, Plus, Trash2 } from "@lucide/vue";
import { Button, Chip, Column, DataTable } from "primevue";
import type { DataTableRowReorderEvent } from "primevue/datatable";
import BoolChip from "@/components/BoolChip.vue";
import {
  createEmptyCampo,
  TIPO_INPUT_LABELS,
  type CampoFormType,
} from "../categoria.schema";
import CampoFormDialog from "./CampoFormDialog.vue";
import { TipoInput } from "@/bindings";

const props = withDefaults(
  defineProps<{
    campos: CampoFormType[];
    disabled?: boolean;
  }>(),
  { disabled: false },
);

const emit = defineEmits<{
  add: [campo: CampoFormType];
  update: [index: number, campo: CampoFormType];
  remove: [index: number];
  reorder: [fromIndex: number, toIndex: number];
}>();

const dialogVisible = ref(false);
const editingIndex = ref<number | null>(null);
const dialogInitialValues = ref<CampoFormType>(createEmptyCampo(1));

function abrirCrear() {
  editingIndex.value = null;
  dialogInitialValues.value = createEmptyCampo(props.campos.length + 1);
  dialogVisible.value = true;
}

function abrirEditar(index: number, campo: CampoFormType) {
  editingIndex.value = index;
  dialogInitialValues.value = campo;
  dialogVisible.value = true;
}

function onDialogSave(value: CampoFormType) {
  if (editingIndex.value === null) {
    emit("add", value);
  } else {
    emit("update", editingIndex.value, value);
  }
}

function onRowReorder(event: DataTableRowReorderEvent) {
  if (event.dragIndex !== event.dropIndex) {
    emit("reorder", event.dragIndex, event.dropIndex);
  }
}

function summarizeConfig(c: CampoFormType): string {
  const parts: string[] = [];
  if (c.valor_defecto) parts.push(`Default: ${c.valor_defecto}`);
  if (c.tipo_input === "T" && c.regexp_formato) parts.push("RegExp");
  if (c.tipo_input === "S" || c.tipo_input === "M") {
    parts.push(`${c.opciones.length} opciones`);
  }
  if ((c.tipo_input === "I" || c.tipo_input === "F") && c.unidades) {
    parts.push(c.unidades);
  }
  if (c.tipo_input === "C" && c.currency) {
    parts.push(c.currency.toUpperCase());
  }
  if (c.tipo_input === "D" && c.auto_date) parts.push("Fecha automática");
  if (c.tipo_input === "H" && c.auto_time) parts.push("Hora automática");
  return parts.length > 0 ? parts.join(" · ") : "—";
}
</script>

<template>
  <div class="flex flex-col gap-3">
    <DataTable
      :value="campos"
      data-key="_key"
      size="small"
      show-gridlines
      striped-rows
      @row-reorder="onRowReorder"
    >
      <template #header>
        <div class="flex items-center justify-between gap-2">
          <span class="text-sm font-semibold">
            Campos del formulario ({{ campos.length }})
          </span>
          <Button
            v-if="!disabled"
            type="button"
            label="Agregar campo"
            severity="secondary"
            outlined
            size="small"
            @click="abrirCrear"
          >
            <Plus size="1em" />
          </Button>
        </div>
      </template>

      <Column
        v-if="!disabled"
        row-reorder
        header-style="width: 3rem"
        :reorderable-column="false"
      />

      <Column field="nombre_campo" header="Nombre del campo">
        <template #body="{ data: { nombre_campo } }">
          <span class="font-medium">{{ nombre_campo }}</span>
        </template>
      </Column>

      <Column field="tipo_input" header="Tipo" style="width: 11rem">
        <template #body="{ data: { tipo_input } }">
          <Chip
            :label="TIPO_INPUT_LABELS[tipo_input as TipoInput]"
            class="text-xs"
          />
        </template>
      </Column>

      <Column field="es_obligatorio" header="Obligatorio" style="width: 7.5rem">
        <template #body="{ data: { es_obligatorio } }">
          <BoolChip :value="es_obligatorio" />
        </template>
      </Column>

      <Column header="Configuración">
        <template #body="{ data }">
          <span class="text-xs text-surface-500">
            {{ summarizeConfig(data) }}
          </span>
        </template>
      </Column>

      <Column v-if="!disabled" header="Acciones" style="width: 6.5rem">
        <template #body="{ data, index }">
          <div class="flex items-center gap-1">
            <Button
              type="button"
              severity="secondary"
              text
              rounded
              size="small"
              aria-label="Editar campo"
              @click="abrirEditar(index, data)"
            >
              <Pencil size="1em" />
            </Button>
            <Button
              type="button"
              severity="danger"
              text
              rounded
              size="small"
              aria-label="Eliminar campo"
              @click="emit('remove', index)"
            >
              <Trash2 size="1em" />
            </Button>
          </div>
        </template>
      </Column>

      <template #empty>
        <div class="py-6 text-center text-sm text-surface-500">
          Aún no has definido campos para esta categoría.
        </div>
      </template>
    </DataTable>

    <CampoFormDialog
      v-model:visible="dialogVisible"
      :title="
        editingIndex === null
          ? 'Agregar campo'
          : `Editar campo: ${dialogInitialValues.nombre_campo}`
      "
      :initial-values="dialogInitialValues"
      @save="onDialogSave"
    />
  </div>
</template>
