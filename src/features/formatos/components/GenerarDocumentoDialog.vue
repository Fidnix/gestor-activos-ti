<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, Loader, Play } from "@lucide/vue";
import {
  Button,
  DatePicker,
  Dialog,
  InputText,
  Message,
  Select,
} from "primevue";
import {
  commands,
  type FormatoExportacion_Serialize,
  type Registro_Serialize,
  type ValorSql,
} from "@/bindings";
import { parseTauriError } from "@/lib/tauri-error";
import { useFormatos } from "../useFormatos";

const props = defineProps<{
  formato: FormatoExportacion_Serialize | null;
}>();

const emit = defineEmits<{
  close: [];
}>();

const { generarDocumento, generando } = useFormatos();

const valores = ref<Record<string, ValorSql>>({});
const fechas = ref<Record<string, Date | null>>({});
const rutaDestino = ref("");
const registrosPorCategoria = ref<
  Record<number, { id: number; label: string }[]>
>({});
const loadingOpciones = ref(false);
const error = ref<string | null>(null);
const archivosGenerados = ref<string[] | null>(null);

let loadSeq = 0;

const visible = computed({
  get: () => props.formato !== null,
  set: (v) => {
    if (!v && !generando.value) emit("close");
  },
});

function formatLocalIsoDate(date: Date): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

function getRegistroLabel(reg: Registro_Serialize): string {
  const preview = Object.values(reg.json_values)
    .filter((v) => v !== null && String(v).trim() !== "")
    .slice(0, 2)
    .map((v) => (Array.isArray(v) ? v.join(", ") : String(v)))
    .join(" · ");
  return preview ? `#${reg.id} — ${preview}` : `Registro #${reg.id}`;
}

watch(
  () => props.formato,
  async (formato) => {
    if (!formato) return;

    const seq = ++loadSeq;
    const iniciales: Record<string, ValorSql> = {};
    const fechasInit: Record<string, Date | null> = {};
    const categoriasUnicas = new Set<number>();

    for (const param of formato.mapeo_parametros) {
      if (param.tipo_input === "Date") {
        const hoy = param.default_now ? new Date() : null;
        fechasInit[param.token] = hoy;
        iniciales[param.token] = hoy ? formatLocalIsoDate(hoy) : "";
      } else if (param.tipo_input === "Text") {
        iniciales[param.token] = param.default_value ?? "";
      } else if (param.tipo_input === "Select") {
        iniciales[param.token] = null;
        if (param.categoria_id > 0) categoriasUnicas.add(param.categoria_id);
      }
    }

    valores.value = iniciales;
    fechas.value = fechasInit;
    rutaDestino.value = "";
    error.value = null;
    archivosGenerados.value = null;

    if (categoriasUnicas.size === 0) {
      registrosPorCategoria.value = {};
      return;
    }

    loadingOpciones.value = true;
    try {
      const entries = await Promise.all(
        Array.from(categoriasUnicas).map(async (categoriaId) => {
          const regs = await commands.obtenerRegistros({
            categoria_id: categoriaId,
            busqueda_global: null,
            filtros_campo: {},
            relacionado_con_id: null,
          });
          return [
            categoriaId,
            regs.map((r) => ({ id: r.id, label: getRegistroLabel(r) })),
          ] as const;
        }),
      );

      if (seq === loadSeq) {
        registrosPorCategoria.value = Object.fromEntries(entries);
      }
    } catch (err) {
      if (seq === loadSeq) {
        error.value = `Error cargando registros: ${parseTauriError(err)}`;
      }
    } finally {
      if (seq === loadSeq) loadingOpciones.value = false;
    }
  },
  { immediate: true },
);

function onFechaChange(
  token: string,
  val: Date | Date[] | (Date | null)[] | null | undefined,
) {
  const date = val instanceof Date ? val : null;
  fechas.value[token] = date;
  valores.value[token] = date ? formatLocalIsoDate(date) : "";
}

async function elegirCarpeta() {
  const selected = await open({ directory: true, multiple: false });
  if (typeof selected === "string") {
    rutaDestino.value = selected;
  }
}

async function handleGenerar() {
  if (!props.formato) return;
  if (!rutaDestino.value.trim()) {
    error.value = "Selecciona una carpeta de destino.";
    return;
  }

  error.value = null;
  const res = await generarDocumento({
    formato_id: props.formato.id,
    parametros: valores.value,
    ruta_destino: rutaDestino.value,
  });

  if (!res.ok) {
    error.value = res.message;
    return;
  }

  archivosGenerados.value = res.data.archivos_generados;
}
</script>

<template>
  <Dialog
    v-model:visible="visible"
    modal
    :closable="!generando"
    :dismissable-mask="!generando"
    :header="`Generar documento: ${formato?.nombre ?? ''}`"
    :style="{ width: '36rem' }"
    :breakpoints="{ '640px': '95vw' }"
  >
    <div class="flex flex-col gap-4">
      <Message v-if="error" severity="error" size="small">
        {{ error }}
      </Message>

      <Message v-if="archivosGenerados" severity="success" size="small">
        <div class="flex flex-col gap-1">
          <span class="font-semibold">
            Se generaron {{ archivosGenerados.length }} archivo(s):
          </span>
          <ul class="list-disc pl-4 font-mono text-xs">
            <li v-for="ruta in archivosGenerados" :key="ruta">{{ ruta }}</li>
          </ul>
        </div>
      </Message>

      <!-- Parámetros dinámicos -->
      <div
        v-if="formato && formato.mapeo_parametros.length > 0"
        class="flex flex-col gap-3"
      >
        <div class="flex items-center justify-between">
          <span class="text-sm font-semibold">Parámetros de la consulta</span>
          <span
            v-if="loadingOpciones"
            class="inline-flex items-center gap-1.5 text-xs text-surface-500"
          >
            <Loader :size="14" class="animate-spin" />
            Cargando registros…
          </span>
        </div>

        <div
          v-for="param in formato.mapeo_parametros"
          :key="param.token"
          class="flex flex-col gap-1"
        >
          <label
            class="text-xs font-medium text-surface-600 dark:text-surface-400"
          >
            Parámetro <span class="font-mono">{{ param.token }}</span>
          </label>

          <!-- Select (filtrable) -->
          <Select
            v-if="param.tipo_input === 'Select'"
            :model-value="
              typeof valores[param.token] === 'number'
                ? valores[param.token]
                : null
            "
            :options="registrosPorCategoria[param.categoria_id] ?? []"
            option-label="label"
            option-value="id"
            placeholder="Selecciona un registro..."
            filter
            show-clear
            size="small"
            fluid
            @update:model-value="(val) => (valores[param.token] = val ?? null)"
          />

          <!-- Date -->
          <DatePicker
            v-else-if="param.tipo_input === 'Date'"
            :model-value="fechas[param.token]"
            date-format="yy-mm-dd"
            show-icon
            show-button-bar
            size="small"
            fluid
            @update:model-value="(val) => onFechaChange(param.token, val)"
          />

          <!-- Text -->
          <InputText
            v-else
            :model-value="String(valores[param.token] ?? '')"
            size="small"
            fluid
            @update:model-value="(val) => (valores[param.token] = val ?? '')"
          />
        </div>
      </div>

      <p v-else class="text-sm text-surface-500">
        Este formato no requiere parámetros adicionales.
      </p>

      <!-- Carpeta de destino -->
      <div class="flex flex-col gap-1">
        <label class="text-sm font-medium">Carpeta de destino *</label>
        <div class="flex items-center gap-2">
          <InputText
            :model-value="rutaDestino"
            placeholder="Selecciona dónde guardar el archivo..."
            readonly
            size="small"
            fluid
          />
          <Button
            type="button"
            label="Elegir"
            severity="secondary"
            outlined
            size="small"
            :disabled="generando"
            @click="elegirCarpeta"
          >
            <template #icon><FolderOpen size="1em" /></template>
          </Button>
        </div>
      </div>
    </div>

    <template #footer>
      <Button
        type="button"
        label="Cerrar"
        severity="secondary"
        outlined
        size="small"
        :disabled="generando"
        @click="emit('close')"
      />
      <Button
        type="button"
        :label="generando ? 'Generando...' : 'Generar'"
        size="small"
        :loading="generando"
        :disabled="!rutaDestino"
        @click="handleGenerar"
      >
        <template #icon><Play size="1em" /></template>
      </Button>
    </template>
  </Dialog>
</template>
