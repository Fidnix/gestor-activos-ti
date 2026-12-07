<script setup lang="ts">
import { computed, watch } from "vue";
import { useForm } from "vee-validate";
import { toTypedSchema } from "@vee-validate/zod";
import { open } from "@tauri-apps/plugin-dialog";
import { FileUp, X } from "@lucide/vue";
import { Button, Checkbox, InputText, Message, Select } from "primevue";
import type {
  Categoria,
  FormatoExportacion_Serialize,
  TipoRelacion,
} from "@/bindings";
import { formatFormErrors } from "@/lib/zod-errors";
import {
  createEmptyFormato,
  formatoFromBackend,
  FormatoFormSchema,
  formatoToCreateBackend,
  formatoToUpdateBackend,
  requierePlantilla,
  TIPO_FORMATO_OPTIONS,
  toViewName,
  type FormatoFormType,
} from "./formato.schema";
import { useFormatos } from "./useFormatos";
import SqlQueryEditor, {
  type SqlRelacionOption,
  type SqlViewOption,
} from "./components/SqlQueryEditor.vue";
import MapeoParametrosTable from "./components/MapeoParametrosTable.vue";
import MapeoEtiquetasTable from "./components/MapeoEtiquetasTable.vue";

type Props =
  | {
      mode: "crear";
      initialData?: undefined;
      categorias: Categoria[];
      tiposRelacion?: TipoRelacion[];
      sqlViews?: SqlViewOption[];
    }
  | {
      mode: "editar" | "ver";
      initialData: FormatoExportacion_Serialize;
      categorias?: Categoria[];
      tiposRelacion?: TipoRelacion[];
      sqlViews?: SqlViewOption[];
    };

const props = defineProps<Props>();

const emit = defineEmits<{
  success: [id?: number];
  cancel: [];
}>();

const isReadOnly = computed(() => props.mode === "ver");
const isEdit = computed(() => props.mode === "editar");
const categorias = computed(() => props.categorias ?? []);

const { crearFormato, actualizarFormato, guardando } = useFormatos();

const views = computed<SqlViewOption[]>(() => {
  if (props.sqlViews && props.sqlViews.length > 0) return props.sqlViews;
  return categorias.value.map((cat) => ({
    vista: toViewName(cat.nombre),
    label: cat.nombre,
    columnas: ["id", "fecha_hora_creacion", "fecha_hora_actualizacion"],
  }));
});

const relaciones = computed<SqlRelacionOption[]>(() => {
  if (!props.tiposRelacion?.length) return [];
  const catById = new Map(categorias.value.map((c) => [c.id, c]));

  return props.tiposRelacion.flatMap((rel) => {
    const origen = catById.get(rel.categoria_origen_id);
    const destino = catById.get(rel.categoria_destino_id);
    if (!origen || !destino) return [];

    return [
      {
        id: rel.id,
        nombre: rel.nombre,
        cardinalidad: rel.cardinalidad,
        vistaOrigen: toViewName(origen.nombre),
        vistaDestino: toViewName(destino.nombre),
        labelOrigen: origen.nombre,
        labelDestino: destino.nombre,
      },
    ];
  });
});

const initialValues: FormatoFormType =
  props.mode === "crear"
    ? createEmptyFormato()
    : formatoFromBackend(props.initialData);

const { handleSubmit, defineField, errors } = useForm<FormatoFormType>({
  validationSchema: toTypedSchema(FormatoFormSchema),
  initialValues,
});

const fieldOpts = { validateOnModelUpdate: false };
const [nombre] = defineField("nombre", fieldOpts);
const [tipoFormato] = defineField("tipo_formato", fieldOpts);
const [nombreFormato] = defineField("nombre_formato", fieldOpts);
const [rutaArchivo] = defineField("ruta_archivo", fieldOpts);
const [consultaSql] = defineField("consulta_sql", fieldOpts);
const [generarMultiples] = defineField("generar_multiples_archivos", fieldOpts);
const [mapeoParametros] = defineField("mapeo_parametros", fieldOpts);
const [mapeoEtiquetas] = defineField("mapeo_etiquetas", fieldOpts);

const necesitaPlantilla = computed(() => requierePlantilla(tipoFormato.value));

// Limpia ruta_archivo si cambia a CSV/JSON o a otra extensión de plantilla
watch(tipoFormato, (nextTipo) => {
  const actual = rutaArchivo.value ?? "";
  if (!requierePlantilla(nextTipo)) {
    if (actual) rutaArchivo.value = null;
    return;
  }
  if (actual && !actual.toLowerCase().endsWith(`.${nextTipo}`)) {
    rutaArchivo.value = null;
  }
});

const errorList = computed(() =>
  formatFormErrors(errors.value, FormatoFormSchema),
);

async function seleccionarPlantilla() {
  const ext = tipoFormato.value;
  if (!requierePlantilla(ext)) return;

  const selected = await open({
    multiple: false,
    filters: [
      {
        name: ext === "docx" ? "Documento Word" : "Hoja de cálculo Excel",
        extensions: [ext],
      },
    ],
  });

  if (typeof selected === "string") {
    rutaArchivo.value = selected;
  }
}

function detectarParametrosDesdeSql() {
  const encontrados = Array.from(
    new Set(consultaSql.value.match(/\$[a-zA-Z0-9_]+/g) ?? []),
  );
  const actuales = mapeoParametros.value;
  const existentes = new Set(actuales.map((p) => p.token));

  const nuevos = encontrados
    .filter((token) => !existentes.has(token))
    .map((token) => ({
      _key: crypto.randomUUID(),
      token,
      tipo_input: "Text" as const,
      default_value: null,
    }));

  if (nuevos.length > 0) {
    mapeoParametros.value = [...actuales, ...nuevos];
  }
}

const onSubmit = handleSubmit(async (value) => {
  if (isReadOnly.value) return;

  if (props.mode === "editar") {
    const id = props.initialData.id;
    const ok = await actualizarFormato(formatoToUpdateBackend(id, value));
    if (ok) emit("success", id);
    return;
  }

  const nuevoId = await crearFormato(formatoToCreateBackend(value));
  if (nuevoId !== null) emit("success", nuevoId);
});
</script>

<template>
  <form class="flex max-w-4xl flex-col gap-5" @submit.prevent="onSubmit">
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

    <!-- Datos generales y plantilla -->
    <section
      class="flex flex-col gap-4 rounded-lg border border-surface-200 bg-surface-0 p-5 dark:border-surface-700 dark:bg-surface-900"
    >
      <div class="grid grid-cols-1 gap-4 md:grid-cols-3">
        <div class="flex flex-col gap-1 md:col-span-2">
          <label for="formato-nombre" class="text-sm font-medium">
            Nombre para identificar el formato *
          </label>
          <InputText
            id="formato-nombre"
            v-model="nombre"
            placeholder="Ej. Acta de entrega de equipo"
            size="small"
            :disabled="isReadOnly"
          />
        </div>

        <div class="flex flex-col gap-1">
          <label for="formato-tipo" class="text-sm font-medium">
            Tipo de formato *
          </label>
          <Select
            input-id="formato-tipo"
            v-model="tipoFormato"
            :options="TIPO_FORMATO_OPTIONS"
            option-label="label"
            option-value="value"
            size="small"
            :disabled="isReadOnly"
          />
        </div>
      </div>

      <div class="flex flex-col gap-1">
        <label for="formato-patron" class="text-sm font-medium">
          Patrón de nombre de archivo *
        </label>
        <InputText
          id="formato-patron"
          v-model="nombreFormato"
          placeholder="acta de entrega - {nombre} - @YYYY @MM"
          size="small"
          :disabled="isReadOnly"
        />
      </div>

      <!-- Plantilla física solo para DOCX y XLSX -->
      <div v-if="necesitaPlantilla" class="flex flex-col gap-1">
        <label for="formato-archivo" class="text-sm font-medium">
          Archivo preformateado (.{{ tipoFormato }}) *
        </label>
        <div class="flex items-center gap-2">
          <InputText
            id="formato-archivo"
            :model-value="rutaArchivo ?? ''"
            placeholder="Selecciona una plantilla..."
            readonly
            size="small"
            fluid
            :disabled="isReadOnly"
          />
          <Button
            v-if="!isReadOnly"
            type="button"
            label="Elegir"
            severity="secondary"
            outlined
            size="small"
            @click="seleccionarPlantilla"
          >
            <template #icon><FileUp size="1em" /></template>
          </Button>
          <Button
            v-if="!isReadOnly && rutaArchivo"
            type="button"
            severity="secondary"
            text
            rounded
            size="small"
            aria-label="Quitar archivo"
            @click="rutaArchivo = null"
          >
            <template #icon><X size="1em" /></template>
          </Button>
        </div>
      </div>

      <!-- Editor SQL -->
      <SqlQueryEditor
        v-model="consultaSql"
        :views="views"
        :relaciones="relaciones"
        :disabled="isReadOnly"
      />

      <div class="flex items-center gap-2">
        <Checkbox
          v-model="generarMultiples"
          input-id="formato-multiples"
          binary
          :disabled="isReadOnly"
        />
        <label for="formato-multiples" class="cursor-pointer text-sm">
          Generar un archivo por cada registro
        </label>
      </div>
    </section>

    <!-- Sub-tablas de mapeo -->
    <MapeoParametrosTable
      v-model="mapeoParametros"
      :categorias="categorias"
      :disabled="isReadOnly"
      :can-detect-sql="!isReadOnly"
      @detectar-sql="detectarParametrosDesdeSql"
    />

    <MapeoEtiquetasTable
      v-model="mapeoEtiquetas"
      :tipo-formato="tipoFormato"
      :generar-multiples="generarMultiples"
      :disabled="isReadOnly"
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
        :label="isEdit ? 'Guardar cambios' : 'Guardar formato'"
        size="small"
        :loading="guardando"
      />
    </div>
  </form>
</template>
