<script setup lang="ts">
import {
  Checkbox,
  DatePicker,
  InputNumber,
  InputText,
  MultiSelect,
  Select,
  Textarea,
} from "primevue";
import type { CampoFormulario_Serialize } from "@/bindings";

defineProps<{
  campo: CampoFormulario_Serialize;
}>();

const model = defineModel<any>({ required: true });
</script>

<template>
  <!-- Texto -->
  <InputText
    v-if="campo.tipo_input === 'T'"
    v-model="model"
    :placeholder="campo.descripcion ?? ''"
    size="small"
    fluid
  />

  <!-- Área de texto -->
  <Textarea
    v-else-if="campo.tipo_input === 'A'"
    v-model="model"
    :placeholder="campo.descripcion ?? ''"
    rows="1"
    auto-resize
    size="small"
    fluid
  />

  <!-- Entero -->
  <InputNumber
    v-else-if="campo.tipo_input === 'I'"
    v-model="model"
    :max-fraction-digits="0"
    :suffix="campo.unidades ? ` ${campo.unidades}` : undefined"
    size="small"
    fluid
  />

  <!-- Decimal -->
  <InputNumber
    v-else-if="campo.tipo_input === 'F'"
    v-model="model"
    :min-fraction-digits="0"
    :max-fraction-digits="4"
    :suffix="campo.unidades ? ` ${campo.unidades}` : undefined"
    size="small"
    fluid
  />

  <!-- Moneda -->
  <InputNumber
    v-else-if="campo.tipo_input === 'C'"
    v-model="model"
    mode="currency"
    :currency="campo.currency || 'PEN'"
    locale="es-PE"
    size="small"
    fluid
  />

  <!-- Fecha -->
  <DatePicker
    v-else-if="campo.tipo_input === 'D'"
    v-model="model"
    date-format="yy-mm-dd"
    show-icon
    show-button-bar
    size="small"
    fluid
  />

  <!-- Hora -->
  <InputText
    v-else-if="campo.tipo_input === 'H'"
    v-model="model"
    type="time"
    size="small"
    fluid
  />

  <!-- Selección única (editable si auto_opciones está activo) -->
  <Select
    v-else-if="campo.tipo_input === 'S'"
    v-model="model"
    :options="campo.opciones ?? []"
    option-label="label"
    option-value="label"
    :editable="campo.auto_opciones"
    :show-clear="!campo.es_obligatorio"
    placeholder="Seleccionar"
    size="small"
    fluid
  />

  <!-- Selección múltiple (checkboxes nativos de MultiSelect) -->
  <MultiSelect
    v-else-if="campo.tipo_input === 'M'"
    v-model="model"
    :options="campo.opciones ?? []"
    option-label="label"
    option-value="label"
    display="chip"
    placeholder="Seleccionar"
    size="small"
    fluid
  />

  <!-- Booleano -->
  <div v-else-if="campo.tipo_input === 'B'" class="flex justify-center">
    <Checkbox v-model="model" binary />
  </div>
</template>
