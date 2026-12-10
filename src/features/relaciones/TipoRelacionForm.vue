<script setup lang="ts">
import { computed } from "vue";
import { useForm } from "vee-validate";
import { toTypedSchema } from "@vee-validate/zod";
import { ArrowRight, Info } from "@lucide/vue";
import { Button, Checkbox, InputText, Message, Select, Tag } from "primevue";
import type { Categoria, TipoRelacion } from "@/bindings";
import DynamicIcon from "@/components/DynamicIcon.vue";
import { formatFormErrors } from "@/lib/zod-errors";
import {
  CARDINALIDAD_OPTIONS,
  CARDINALIDAD_SEVERITY,
  createEmptyTipoRelacion,
  tipoRelacionFromBackend,
  TipoRelacionFormSchema,
  tipoRelacionToCreateBackend,
  tipoRelacionToUpdateBackend,
  type TipoRelacionFormType,
} from "./tipoRelacion.schema";
import { useTiposRelacion } from "./useTiposRelacion";

type Props =
  | {
      mode: "crear";
      initialData?: undefined;
      categorias: Categoria[];
    }
  | {
      mode: "editar" | "ver";
      initialData: TipoRelacion;
      categorias: Categoria[];
    };

const props = defineProps<Props>();

const emit = defineEmits<{
  success: [id?: number];
  cancel: [];
}>();

const isReadOnly = computed(() => props.mode === "ver");
const isEdit = computed(() => props.mode === "editar");
const categoriasBloqueadas = computed(() => isReadOnly.value || isEdit.value);

const { crearTipoRelacion, actualizarTipoRelacion, guardando } =
  useTiposRelacion();

const initialValues: TipoRelacionFormType =
  props.mode === "crear"
    ? createEmptyTipoRelacion()
    : tipoRelacionFromBackend(props.initialData);

const { handleSubmit, defineField, errors } = useForm<TipoRelacionFormType>({
  validationSchema: toTypedSchema(TipoRelacionFormSchema),
  initialValues,
});

const fieldOpts = { validateOnModelUpdate: false };
const [nombre] = defineField("nombre", fieldOpts);
const [categoriaOrigenId] = defineField("categoria_origen_id", fieldOpts);
const [categoriaDestinoId] = defineField("categoria_destino_id", fieldOpts);
const [cardinalidad] = defineField("cardinalidad", fieldOpts);
const [guardarHistorial] = defineField("guardar_historial", fieldOpts);

const errorList = computed(() =>
  formatFormErrors(errors.value, TipoRelacionFormSchema),
);

const categoriaOrigen = computed(
  () => props.categorias.find((c) => c.id === categoriaOrigenId.value) ?? null,
);

const categoriaDestino = computed(
  () => props.categorias.find((c) => c.id === categoriaDestinoId.value) ?? null,
);

const cardinalidadInfo = computed(() =>
  CARDINALIDAD_OPTIONS.find((o) => o.value === cardinalidad.value),
);

const onSubmit = handleSubmit(async (value) => {
  if (isReadOnly.value) return;

  if (props.mode === "editar") {
    const id = props.initialData.id;
    const ok = await actualizarTipoRelacion(
      tipoRelacionToUpdateBackend(id, value),
    );
    if (ok) emit("success", id);
    return;
  }

  const nuevoId = await crearTipoRelacion(tipoRelacionToCreateBackend(value));
  if (nuevoId !== null) emit("success", nuevoId);
});
</script>

<template>
  <form class="flex max-w-3xl flex-col gap-5" @submit.prevent="onSubmit">
    <!-- Listado único de errores -->
    <Message v-if="errorList.length > 0" severity="error" size="small">
      <div class="flex flex-col gap-1">
        <span class="text-sm font-semibold">
          Corrige los siguientes errores antes de continuar:
        </span>
        <ul class="flex list-disc flex-col gap-0.5 pl-4 text-xs">
          <li v-for="err in errorList" :key="err.path">
            <strong>{{ err.label }}:</strong> {{ err.message }}
          </li>
        </ul>
      </div>
    </Message>

    <!-- Campos principales -->
    <section
      class="flex flex-col gap-4 rounded-lg border border-surface-200 bg-surface-0 p-5 dark:border-surface-700 dark:bg-surface-900"
    >
      <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
        <div class="flex flex-col gap-1 md:col-span-2">
          <label for="rel-nombre" class="text-sm font-medium">
            Nombre de la relación *
          </label>
          <InputText
            id="rel-nombre"
            v-model="nombre"
            placeholder="Ej. Asignado a, Ubicado en, Conectado a..."
            size="small"
            :disabled="isReadOnly"
          />
        </div>

        <div class="flex flex-col gap-1">
          <label for="rel-cardinalidad" class="text-sm font-medium">
            Cardinalidad *
          </label>
          <Select
            input-id="rel-cardinalidad"
            v-model="cardinalidad"
            :options="CARDINALIDAD_OPTIONS"
            option-label="label"
            option-value="value"
            size="small"
            :disabled="isReadOnly"
          />
        </div>
      </div>

      <p
        v-if="cardinalidadInfo"
        class="flex items-center gap-1.5 text-xs text-surface-500"
      >
        <Info :size="14" class="shrink-0" />
        <span>{{ cardinalidadInfo.descripcion }}</span>
      </p>

      <!-- Categorías origen y destino -->
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
        <div class="flex flex-col gap-1">
          <label for="rel-origen" class="text-sm font-medium">
            Categoría origen *
          </label>
          <Select
            input-id="rel-origen"
            v-model="categoriaOrigenId"
            :options="categorias"
            option-label="nombre"
            option-value="id"
            placeholder="Selecciona categoría origen..."
            filter
            size="small"
            :disabled="categoriasBloqueadas"
          >
            <template #option="{ option }">
              <div class="flex items-center gap-2">
                <DynamicIcon :name="option.icono" class="text-surface-500" />
                <span>{{ option.nombre }}</span>
              </div>
            </template>
          </Select>
        </div>

        <div class="flex flex-col gap-1">
          <label for="rel-destino" class="text-sm font-medium">
            Categoría destino *
          </label>
          <Select
            input-id="rel-destino"
            v-model="categoriaDestinoId"
            :options="categorias"
            option-label="nombre"
            option-value="id"
            placeholder="Selecciona categoría destino..."
            filter
            size="small"
            :disabled="categoriasBloqueadas"
          >
            <template #option="{ option }">
              <div class="flex items-center gap-2">
                <DynamicIcon :name="option.icono" class="text-surface-500" />
                <span>{{ option.nombre }}</span>
              </div>
            </template>
          </Select>
        </div>
      </div>

      <p v-if="isEdit" class="text-xs text-surface-500">
        Las categorías de origen y destino no se pueden modificar una vez creado
        el tipo de relación para preservar la integridad de los vínculos.
      </p>

      <!-- Vista previa visual del sentido de la relación -->
      <div
        v-if="categoriaOrigen || categoriaDestino"
        class="flex flex-wrap items-center justify-center gap-2.5 rounded-lg border border-surface-200 bg-surface-50 px-4 py-3 text-sm dark:border-surface-800 dark:bg-surface-950"
      >
        <span class="inline-flex items-center gap-1.5 font-medium">
          <DynamicIcon
            v-if="categoriaOrigen"
            :name="categoriaOrigen.icono"
            class="text-primary"
          />
          {{ categoriaOrigen?.nombre ?? "Origen" }}
        </span>

        <ArrowRight :size="15" class="text-surface-400" />

        <Tag
          :value="`${nombre.trim() || 'Relación'} (${cardinalidad})`"
          :severity="CARDINALIDAD_SEVERITY[cardinalidad]"
        />

        <ArrowRight :size="15" class="text-surface-400" />

        <span class="inline-flex items-center gap-1.5 font-medium">
          <DynamicIcon
            v-if="categoriaDestino"
            :name="categoriaDestino.icono"
            class="text-primary"
          />
          {{ categoriaDestino?.nombre ?? "Destino" }}
        </span>
      </div>

      <!-- Historial -->
      <div class="flex items-start gap-2 pt-1">
        <Checkbox
          v-model="guardarHistorial"
          input-id="rel-historial"
          binary
          :disabled="isReadOnly"
        />
        <label
          for="rel-historial"
          class="flex cursor-pointer flex-col text-sm leading-snug"
        >
          <span class="font-medium">Guardar historial de movimientos</span>
          <span class="text-xs text-surface-500">
            Registra automáticamente la fecha de inicio y cierre en la línea de
            tiempo al vincular o desvincular registros.
          </span>
        </label>
      </div>
    </section>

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
        :label="isEdit ? 'Guardar cambios' : 'Crear tipo de relación'"
        size="small"
        :loading="guardando"
      />
    </div>
  </form>
</template>
