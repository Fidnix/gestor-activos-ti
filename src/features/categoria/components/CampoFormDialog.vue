<script setup lang="ts">
import { computed, watch } from "vue";
import { useForm } from "vee-validate";
import { toTypedSchema } from "@vee-validate/zod";
import {
  Button,
  Checkbox,
  Dialog,
  Divider,
  InputText,
  Message,
  Select,
} from "primevue";
import { formatFormErrors } from "@/lib/zod-errors";
import {
  CampoFormSchema,
  TIPO_INPUT_OPTIONS,
  type CampoFormType,
} from "../categoria.schema";
import OpcionesEditor from "./OpcionesEditor.vue";

const visible = defineModel<boolean>("visible", { required: true });

const props = defineProps<{
  title: string;
  initialValues: CampoFormType;
}>();

const emit = defineEmits<{
  save: [value: CampoFormType];
}>();

const { handleSubmit, defineField, errors, resetForm } = useForm<CampoFormType>(
  {
    validationSchema: toTypedSchema(CampoFormSchema),
    initialValues: props.initialValues,
  },
);

// Re-inicializa cada vez que el modal se abre con un campo nuevo o existente
watch(
  () => [visible.value, props.initialValues] as const,
  ([isOpen, vals]) => {
    if (isOpen) {
      resetForm({
        values: {
          ...vals,
          opciones: vals.opciones.map((o) => ({ ...o })),
        },
      });
    }
  },
);

const fieldOpts = { validateOnModelUpdate: false };
const [nombreCampo] = defineField("nombre_campo", fieldOpts);
const [tipoInput] = defineField("tipo_input", fieldOpts);
const [esObligatorio] = defineField("es_obligatorio", fieldOpts);
const [valorDefecto] = defineField("valor_defecto", fieldOpts);
const [helpTool] = defineField("help_tool", fieldOpts);
const [descripcion] = defineField("descripcion", fieldOpts);
const [regexpFormato] = defineField("regexp_formato", fieldOpts);
const [opciones] = defineField("opciones", fieldOpts);
const [unidades] = defineField("unidades", fieldOpts);
const [currency] = defineField("currency", fieldOpts);
const [autoDate] = defineField("auto_date", fieldOpts);
const [autoTime] = defineField("auto_time", fieldOpts);

const errorList = computed(() =>
  formatFormErrors(errors.value, CampoFormSchema),
);

const onSubmit = handleSubmit((value) => {
  emit("save", value);
  visible.value = false;
});
</script>

<template>
  <Dialog
    v-model:visible="visible"
    modal
    :header="title"
    :style="{ width: '38rem' }"
    :breakpoints="{ '640px': '95vw' }"
  >
    <form class="flex flex-col gap-4 pt-1" @submit.prevent.stop="onSubmit">
      <!-- Listado centralizado de errores -->
      <Message v-if="errorList.length > 0" severity="error" size="small">
        <ul class="list-disc pl-4 flex flex-col gap-0.5 text-xs">
          <li v-for="err in errorList" :key="err.path">
            <strong>{{ err.label }}:</strong> {{ err.message }}
          </li>
        </ul>
      </Message>

      <!-- Datos principales -->
      <div class="grid grid-cols-1 sm:grid-cols-5 gap-3">
        <div class="sm:col-span-3 flex flex-col gap-1">
          <label for="campo-nombre" class="text-sm font-medium">
            Nombre del campo *
          </label>
          <InputText
            id="campo-nombre"
            v-model="nombreCampo"
            placeholder="Ej. Número de serie"
            size="small"
            autofocus
          />
        </div>

        <div class="sm:col-span-2 flex flex-col gap-1">
          <label for="campo-tipo" class="text-sm font-medium">
            Tipo de dato *
          </label>
          <Select
            input-id="campo-tipo"
            v-model="tipoInput"
            :options="TIPO_INPUT_OPTIONS"
            option-label="label"
            option-value="value"
            size="small"
          />
        </div>
      </div>

      <div class="flex items-center gap-2">
        <Checkbox v-model="esObligatorio" input-id="campo-obligatorio" binary />
        <label for="campo-obligatorio" class="text-sm cursor-pointer">
          Campo obligatorio
        </label>
      </div>

      <Divider class="my-0!" />

      <!-- Configuración general opcional -->
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <div class="flex flex-col gap-1">
          <label for="campo-default" class="text-sm font-medium">
            Valor por defecto
          </label>
          <InputText id="campo-default" v-model="valorDefecto" size="small" />
        </div>

        <div class="flex flex-col gap-1">
          <label for="campo-help" class="text-sm font-medium">
            Texto de ayuda (tooltip)
          </label>
          <InputText id="campo-help" v-model="helpTool" size="small" />
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <label for="campo-desc" class="text-sm font-medium">
          Descripción / placeholder
        </label>
        <InputText id="campo-desc" v-model="descripcion" size="small" />
      </div>

      <!-- Configuración específica según tipo_input -->
      <div v-if="tipoInput === 'T'" class="flex flex-col gap-1">
        <label for="campo-regexp" class="text-sm font-medium">
          Formato RegExp (opcional)
        </label>
        <InputText
          id="campo-regexp"
          v-model="regexpFormato"
          placeholder="^[A-Z]{2}-\d{4}$"
          size="small"
        />
      </div>

      <div
        v-else-if="tipoInput === 'I' || tipoInput === 'F'"
        class="grid grid-cols-1 sm:grid-cols-2 gap-3"
      >
        <div class="flex flex-col gap-1">
          <label for="campo-unidades" class="text-sm font-medium">
            Unidades
          </label>
          <InputText
            id="campo-unidades"
            v-model="unidades"
            placeholder="kg, GB, cm"
            size="small"
          />
        </div>
      </div>

      <div
        v-else-if="tipoInput === 'C'"
        class="grid grid-cols-1 sm:grid-cols-2 gap-3"
      >
        <div class="flex flex-col gap-1">
          <label for="campo-currency" class="text-sm font-medium">
            Moneda (ISO 3 letras) *
          </label>
          <InputText
            id="campo-currency"
            v-model="currency"
            placeholder="PEN, USD"
            :maxlength="3"
            size="small"
          />
        </div>
      </div>

      <div v-else-if="tipoInput === 'D'" class="flex items-center gap-2">
        <Checkbox v-model="autoDate" input-id="campo-auto-date" binary />
        <label for="campo-auto-date" class="text-sm cursor-pointer">
          Autocompletar con la fecha actual
        </label>
      </div>

      <div v-else-if="tipoInput === 'H'" class="flex items-center gap-2">
        <Checkbox v-model="autoTime" input-id="campo-auto-time" binary />
        <label for="campo-auto-time" class="text-sm cursor-pointer">
          Autocompletar con la hora actual
        </label>
      </div>

      <OpcionesEditor
        v-else-if="tipoInput === 'S' || tipoInput === 'M'"
        v-model="opciones"
      />

      <!-- Acciones -->
      <div
        class="flex justify-end gap-2 pt-2 border-t border-surface-200 dark:border-surface-700"
      >
        <Button
          type="button"
          label="Cancelar"
          severity="secondary"
          outlined
          size="small"
          @click="visible = false"
        />
        <Button type="submit" label="Guardar campo" size="small" />
      </div>
    </form>
  </Dialog>
</template>
