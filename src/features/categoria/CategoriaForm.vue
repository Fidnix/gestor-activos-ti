<script setup lang="ts">
import { computed } from "vue";
import { useFieldArray, useForm } from "vee-validate";
import { toTypedSchema } from "@vee-validate/zod";
import { Button, Checkbox, InputText, Message, Select } from "primevue";
import type { CampoFormulario_Serialize, Categoria } from "@/bindings";
import IconPicker from "@/components/IconPicker.vue";
import { formatFormErrors } from "@/lib/zod-errors";
import { useCategorias } from "./useCategoria";
import {
  CategoriaFormSchema,
  categoriaFromBackend,
  categoriaToCreateBackend,
  categoriaToUpdateBackend,
  createEmptyCategoria,
  TIPO_CATEGORIA_OPTIONS,
  type CampoFormType,
  type CategoriaFormType,
} from "./categoria.schema";
import CamposFormularioTable from "./components/CamposFormularioTable.vue";

type Props =
  | {
      mode: "crear";
      initialData?: undefined;
    }
  | {
      mode: "editar" | "ver";
      initialData: {
        categoria: Categoria;
        campos: CampoFormulario_Serialize[];
      };
    };

const props = defineProps<Props>();

const emit = defineEmits<{
  success: [id?: number];
  cancel: [];
}>();

const isReadOnly = computed(() => props.mode === "ver");

const { crearCategoria, actualizarCategoria, guardando } = useCategorias();

const initialValues: CategoriaFormType =
  props.mode === "crear"
    ? createEmptyCategoria()
    : categoriaFromBackend(
        props.initialData.categoria,
        props.initialData.campos,
      );

const { handleSubmit, defineField, errors } = useForm<CategoriaFormType>({
  validationSchema: toTypedSchema(CategoriaFormSchema),
  initialValues,
});

const fieldOpts = { validateOnModelUpdate: false };
const [nombre] = defineField("nombre", fieldOpts);
const [tipo] = defineField("tipo", fieldOpts);
const [icono] = defineField("icono", fieldOpts);
const [registrarFechas] = defineField("registrar_fechas", fieldOpts);

const {
  fields: campoFields,
  push: pushCampo,
  remove: removeCampo,
  update: updateCampo,
  move: moveCampo,
} = useFieldArray<CampoFormType>("campos");

const camposList = computed(() => campoFields.value.map((f) => f.value));

const errorList = computed(() =>
  formatFormErrors(errors.value, CategoriaFormSchema),
);

const onSubmit = handleSubmit(async (value) => {
  if (isReadOnly.value) return;

  if (props.mode === "editar") {
    const id = props.initialData.categoria.id;
    const ok = await actualizarCategoria(categoriaToUpdateBackend(id, value));
    if (ok) emit("success", id);
    return;
  }

  const nuevoId = await crearCategoria(categoriaToCreateBackend(value));
  if (nuevoId !== null) emit("success", nuevoId);
});
</script>

<template>
  <form class="flex flex-col gap-5" @submit.prevent="onSubmit">
    <!-- Listado único de errores del formulario -->
    <Message v-if="errorList.length > 0" severity="error" size="small">
      <div class="flex flex-col gap-1">
        <span class="font-semibold text-sm">
          Corrige los siguientes errores antes de continuar:
        </span>
        <ul class="list-disc pl-4 flex flex-col gap-0.5 text-xs">
          <li v-for="err in errorList" :key="err.path">
            <strong>{{ err.label }}:</strong> {{ err.message }}
          </li>
        </ul>
      </div>
    </Message>

    <!-- Datos generales -->
    <section
      class="p-5 rounded-lg border border-surface-200 dark:border-surface-700 bg-surface-0 dark:bg-surface-900 flex flex-col gap-4"
    >
      <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
        <div class="md:col-span-2 flex flex-col gap-1">
          <label for="cat-nombre" class="text-sm font-medium">Nombre *</label>
          <InputText
            id="cat-nombre"
            v-model="nombre"
            placeholder="Ej. Laptops, Trabajadores..."
            size="small"
            :disabled="isReadOnly"
          />
        </div>

        <div class="flex flex-col gap-1">
          <label for="cat-tipo" class="text-sm font-medium">Tipo *</label>
          <Select
            input-id="cat-tipo"
            v-model="tipo"
            :options="TIPO_CATEGORIA_OPTIONS"
            option-label="label"
            option-value="value"
            size="small"
            :disabled="isReadOnly"
          />
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <label class="text-sm font-medium">Ícono *</label>
        <IconPicker
          v-model="icono"
          :default-icon="initialData?.categoria.icono"
          :disabled="isReadOnly"
        />
      </div>

      <div class="flex items-center gap-2">
        <Checkbox
          v-model="registrarFechas"
          input-id="cat-registrar-fechas"
          binary
          :disabled="isReadOnly"
        />
        <label for="cat-registrar-fechas" class="text-sm cursor-pointer">
          Registrar fechas de creación y actualización automáticamente
        </label>
      </div>
    </section>

    <!-- Tabla de campos dinámicos -->
    <CamposFormularioTable
      :campos="camposList"
      :disabled="isReadOnly"
      @add="(campo: CampoFormType) => pushCampo(campo)"
      @update="
        (index: number, campo: CampoFormType) => updateCampo(index, campo)
      "
      @remove="(index: number) => removeCampo(index)"
      @reorder="(from: number, to: number) => moveCampo(from, to)"
    />

    <!-- Acciones -->
    <div v-if="!isReadOnly" class="flex justify-end gap-2">
      <Button
        type="button"
        label="Cancelar"
        severity="secondary"
        outlined
        size="small"
        :disabled="guardando"
        @click="emit('cancel')"
      />
      <Button
        type="submit"
        :label="mode === 'editar' ? 'Guardar cambios' : 'Crear categoría'"
        size="small"
        :loading="guardando"
      />
    </div>
  </form>
</template>
