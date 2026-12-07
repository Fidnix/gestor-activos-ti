<script setup lang="ts">
import { Plus, Sparkles, Trash2 } from "@lucide/vue";
import {
  Button,
  Checkbox,
  Column,
  DataTable,
  InputText,
  Select,
} from "primevue";
import type { Categoria } from "@/bindings";
import {
  TIPO_PARAMETRO_OPTIONS,
  type ParametroMapeoForm,
} from "../formato.schema";

type TipoParametro = ParametroMapeoForm["tipo_input"];

const props = withDefaults(
  defineProps<{
    categorias: Categoria[];
    disabled?: boolean;
    canDetectSql?: boolean;
  }>(),
  {
    disabled: false,
    canDetectSql: false,
  },
);

const emit = defineEmits<{
  detectarSql: [];
}>();

const model = defineModel<ParametroMapeoForm[]>({ required: true });

function agregarFila() {
  model.value = [
    ...model.value,
    {
      _key: crypto.randomUUID(),
      token: `$param${model.value.length + 1}`,
      tipo_input: "Text",
      default_value: null,
    },
  ];
}

function eliminarFila(index: number) {
  model.value = model.value.filter((_, i) => i !== index);
}

function actualizarFila(index: number, nextItem: ParametroMapeoForm) {
  model.value = model.value.map((item, i) => (i === index ? nextItem : item));
}

function cambiarTipo(index: number, tipo: TipoParametro) {
  const actual = model.value[index];
  if (!actual || actual.tipo_input === tipo) return;

  if (tipo === "Select") {
    actualizarFila(index, {
      _key: actual._key,
      token: actual.token,
      tipo_input: "Select",
      categoria_id: props.categorias[0]?.id ?? 0,
    });
  } else if (tipo === "Date") {
    actualizarFila(index, {
      _key: actual._key,
      token: actual.token,
      tipo_input: "Date",
      default_now: true,
    });
  } else {
    actualizarFila(index, {
      _key: actual._key,
      token: actual.token,
      tipo_input: "Text",
      default_value: null,
    });
  }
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
        Parámetros del SQL ({{ model.length }})
      </span>

      <div v-if="!disabled" class="flex flex-wrap items-center gap-2">
        <Button
          v-if="canDetectSql"
          type="button"
          label="Detectar del SQL"
          severity="secondary"
          outlined
          size="small"
          @click="emit('detectarSql')"
        >
          <template #icon><Sparkles size="1em" /></template>
        </Button>

        <Button
          type="button"
          label="Agregar parámetro"
          severity="secondary"
          outlined
          size="small"
          @click="agregarFila"
        >
          <template #icon><Plus size="1em" /></template>
        </Button>
      </div>
    </div>

    <DataTable :value="model" data-key="_key" size="small" striped-rows>
      <Column header="Parámetro" style="width: 11rem">
        <template #body="{ data, index }">
          <InputText
            :model-value="data.token"
            :disabled="disabled"
            placeholder="$id"
            size="small"
            fluid
            class="font-mono!"
            @update:model-value="
              (val) => actualizarFila(index, { ...data, token: val ?? '' })
            "
          />
        </template>
      </Column>

      <Column header="Tipo input" style="width: 13rem">
        <template #body="{ data, index }">
          <Select
            :model-value="data.tipo_input"
            :options="TIPO_PARAMETRO_OPTIONS"
            option-label="label"
            option-value="value"
            :disabled="disabled"
            size="small"
            fluid
            @update:model-value="(val) => cambiarTipo(index, val)"
          />
        </template>
      </Column>

      <Column header="Configuración">
        <template #body="{ data, index }">
          <!-- Select: elegir categoría -->
          <Select
            v-if="data.tipo_input === 'Select'"
            :model-value="data.categoria_id || null"
            :options="categorias"
            option-label="nombre"
            option-value="id"
            placeholder="Selecciona categoría..."
            :disabled="disabled"
            size="small"
            fluid
            @update:model-value="
              (val) =>
                actualizarFila(index, {
                  ...data,
                  categoria_id: Number(val ?? 0),
                })
            "
          />

          <!-- Date: usar fecha actual -->
          <label
            v-else-if="data.tipo_input === 'Date'"
            class="flex cursor-pointer items-center gap-2 text-sm"
          >
            <Checkbox
              :model-value="data.default_now"
              binary
              :disabled="disabled"
              @update:model-value="
                (val) =>
                  actualizarFila(index, { ...data, default_now: Boolean(val) })
              "
            />
            <span>Usar fecha actual (NOW)</span>
          </label>

          <!-- Text: valor por defecto opcional -->
          <InputText
            v-else
            :model-value="data.default_value ?? ''"
            :disabled="disabled"
            placeholder="Valor por defecto (opcional)"
            size="small"
            fluid
            @update:model-value="
              (val) =>
                actualizarFila(index, {
                  ...data,
                  default_value: val?.trim() ? val : null,
                })
            "
          />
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
            aria-label="Quitar parámetro"
            v-tooltip.top="'Quitar parámetro'"
            @click="eliminarFila(index)"
          >
            <template #icon><Trash2 size="1em" /></template>
          </Button>
        </template>
      </Column>

      <template #empty>
        <div class="py-5 text-center text-xs italic text-surface-500">
          Sin parámetros configurados. Escribe variables como $1 o $fecha en el
          SQL.
        </div>
      </template>
    </DataTable>
  </section>
</template>
