<script setup lang="ts">
import { computed } from "vue";
import { Info, Plus, Trash2 } from "@lucide/vue";
import { Button, Checkbox, Column, DataTable, InputText } from "primevue";
import type { TipoFormato } from "@/bindings";
import type { EtiquetaMapeoForm } from "../formato.schema";

const props = withDefaults(
  defineProps<{
    tipoFormato?: TipoFormato;
    generarMultiples?: boolean;
    disabled?: boolean;
  }>(),
  {
    generarMultiples: false,
    disabled: false,
  },
);

const model = defineModel<EtiquetaMapeoForm[]>({ required: true });

const esCsv = computed(() => props.tipoFormato === "csv");
const esPlantilla = computed(
  () => props.tipoFormato === "docx" || props.tipoFormato === "xlsx",
);
const esListaDisabled = computed(
  () => props.disabled || esCsv.value || props.generarMultiples,
);

const motivoEsListaDisabled = computed(() => {
  if (esCsv.value) {
    return "CSV siempre exporta filas planas; no agrupa listas.";
  }
  if (props.generarMultiples) {
    return "Solo aplica en modo consolidado (un solo archivo para todos los registros).";
  }
  return "Marca las columnas repetibles (filas de tabla/viñetas en DOCX, filas en XLSX o arreglo 'items' en JSON). Las desmarcadas se leen una sola vez como cabecera.";
});

function agregarFila() {
  model.value = [
    ...model.value,
    { _key: crypto.randomUUID(), token: "", tag: "", es_lista: false },
  ];
}

function eliminarFila(index: number) {
  model.value = model.value.filter((_, i) => i !== index);
}

function actualizarFila<K extends keyof EtiquetaMapeoForm>(
  index: number,
  campo: K,
  val: EtiquetaMapeoForm[K],
) {
  model.value = model.value.map((item, i) =>
    i === index ? { ...item, [campo]: val } : item,
  );
}
</script>

<template>
  <section
    class="overflow-hidden rounded-lg border border-surface-200 bg-surface-0 dark:border-surface-700 dark:bg-surface-900"
  >
    <div
      class="flex flex-wrap items-center justify-between gap-2 border-b border-surface-200 px-4 py-3 dark:border-surface-700"
    >
      <span class="text-sm font-semibold">
        Salidas mapeadas ({{ model.length }})
      </span>

      <Button
        v-if="!disabled"
        type="button"
        label="Agregar salida"
        severity="secondary"
        outlined
        size="small"
        @click="agregarFila"
      >
        <template #icon><Plus size="1em" /></template>
      </Button>
    </div>

    <DataTable :value="model" data-key="_key" size="small" striped-rows>
      <Column header="Columna SQL (token)">
        <template #body="{ data, index }">
          <InputText
            :model-value="data.token"
            :disabled="disabled"
            placeholder="nombre"
            size="small"
            fluid
            class="font-mono!"
            @update:model-value="
              (val) => actualizarFila(index, 'token', val ?? '')
            "
          />
        </template>
      </Column>

      <Column
        :header="
          esPlantilla
            ? 'Etiqueta en archivo (tag)'
            : 'Clave / columna de salida (tag)'
        "
      >
        <template #body="{ data, index }">
          <InputText
            :model-value="data.tag"
            :disabled="disabled"
            :placeholder="esPlantilla ? '{nombre}' : 'nombre'"
            size="small"
            fluid
            class="font-mono!"
            @update:model-value="
              (val) => actualizarFila(index, 'tag', val ?? '')
            "
          />
        </template>
      </Column>

      <Column style="width: 10rem" body-style="text-align: center">
        <template #header>
          <span class="inline-flex items-center gap-1">
            <span>Repetir / Lista</span>
            <Info
              :size="14"
              class="text-surface-500"
              v-tooltip.top="motivoEsListaDisabled"
            />
          </span>
        </template>
        <template #body="{ data, index }">
          <span
            v-tooltip.top="
              esListaDisabled
                ? motivoEsListaDisabled
                : data.es_lista
                  ? 'Se repetirá por cada fila del SQL'
                  : 'Dato único de cabecera (primera fila)'
            "
          >
            <Checkbox
              :model-value="esCsv ? false : Boolean(data.es_lista)"
              binary
              :disabled="esListaDisabled"
              @update:model-value="
                (val) => actualizarFila(index, 'es_lista', Boolean(val))
              "
            />
          </span>
        </template>
      </Column>

      <Column v-if="!disabled" header="" style="width: 3.5rem">
        <template #body="{ index }">
          <Button
            type="button"
            severity="danger"
            text
            rounded
            size="small"
            aria-label="Quitar salida"
            v-tooltip.top="'Quitar salida'"
            @click="eliminarFila(index)"
          >
            <template #icon><Trash2 size="1em" /></template>
          </Button>
        </template>
      </Column>

      <template #empty>
        <div class="py-5 text-center text-xs italic text-surface-500">
          Sin salidas mapeadas. Agrega las columnas devueltas por tu SELECT.
        </div>
      </template>
    </DataTable>
  </section>
</template>
