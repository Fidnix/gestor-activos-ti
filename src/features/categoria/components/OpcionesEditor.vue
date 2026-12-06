<script setup lang="ts">
import { ref } from "vue";
import { Plus, Trash2 } from "@lucide/vue";
import { Button, Column, DataTable, InputText, Tag } from "primevue";
import type { OpcionFormType } from "../categoria.schema";

const opciones = defineModel<OpcionFormType[]>({ required: true });

const nuevaEtiqueta = ref("");

function agregarOpcion() {
  const label = nuevaEtiqueta.value.trim();
  if (!label) return;

  opciones.value = [
    ...opciones.value,
    { _key: crypto.randomUUID(), id: null, label },
  ];
  nuevaEtiqueta.value = "";
}

function actualizarEtiqueta(index: number, nuevoValor: string | undefined) {
  const copia = [...opciones.value];
  const actual = copia[index];
  if (!actual) return;
  copia[index] = { ...actual, label: nuevoValor ?? "" };
  opciones.value = copia;
}

function eliminarOpcion(index: number) {
  opciones.value = opciones.value.filter((_, i) => i !== index);
}
</script>

<template>
  <div class="flex flex-col gap-2">
    <label class="text-sm font-medium">Opciones *</label>

    <div class="flex gap-2">
      <InputText
        v-model="nuevaEtiqueta"
        placeholder="Escribe una opción y pulsa Enter"
        size="small"
        class="flex-1"
        @keydown.enter.prevent="agregarOpcion"
      />
      <Button
        type="button"
        label="Agregar"
        severity="secondary"
        outlined
        size="small"
        :disabled="!nuevaEtiqueta.trim()"
        @click="agregarOpcion"
      >
        <Plus size="1em" />
      </Button>
    </div>

    <DataTable
      :value="opciones"
      data-key="_key"
      size="small"
      show-gridlines
      scrollable
      scroll-height="13rem"
    >
      <Column header="Etiqueta">
        <template #body="{ data, index }">
          <InputText
            :model-value="data.label"
            size="small"
            class="w-full"
            @update:model-value="(val) => actualizarEtiqueta(index, val)"
            @keydown.enter.prevent
          />
        </template>
      </Column>

      <Column header="Estado" style="width: 6.5rem">
        <template #body="{ data }">
          <Tag
            :value="data.id !== null ? `#${data.id}` : 'Nueva'"
            :severity="data.id !== null ? 'secondary' : 'info'"
          />
        </template>
      </Column>

      <Column header="" style="width: 3.5rem">
        <template #body="{ index }">
          <Button
            type="button"
            severity="danger"
            text
            rounded
            size="small"
            aria-label="Eliminar opción"
            @click="eliminarOpcion(index)"
          >
            <Trash2 size="1em" />
          </Button>
        </template>
      </Column>

      <template #empty>
        <div class="py-3 text-center text-xs text-surface-500">
          Aún no hay opciones agregadas.
        </div>
      </template>
    </DataTable>
  </div>
</template>
