<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import {
  ArrowRight,
  Calendar,
  CheckCircle2,
  Clock,
  History,
  Link2,
  Loader,
  RefreshCw,
} from "@lucide/vue";
import {
  Button,
  Card,
  Select,
  Tag,
  Timeline,
  ToggleSwitch,
  useToast,
} from "primevue";
import {
  commands,
  type HistorialRelacionItem_Serialize,
  type TipoRelacion,
} from "@/bindings";
import { parseTauriError } from "@/lib/tauri-error";
import {
  calcularDuracion,
  colorPorTipoRelacion,
  formatearFechaHora,
  type ColorRelacion,
} from "./historial.helpers";

const props = withDefaults(
  defineProps<{
    /** Si se pasa, filtra el historial solo para ese registro */
    registroId?: number | null;
    pageSize?: number;
  }>(),
  {
    registroId: null,
    pageSize: 6,
  },
);

const toast = useToast();

const items = ref<HistorialRelacionItem_Serialize[]>([]);
const tiposRelacion = ref<TipoRelacion[]>([]);
const nextCursor = ref<number | null>(null);
const cargando = ref(false);
const cargandoMas = ref(false);

// Filtros rápidos
const tipoRelacionFiltro = ref<number | null>(null);
const soloActivas = ref(false);

const tiposPorId = computed(() => {
  const map = new Map<number, TipoRelacion>();
  for (const t of tiposRelacion.value) {
    map.set(t.id, t);
  }
  return map;
});

interface EventoEnriquecido extends HistorialRelacionItem_Serialize {
  tipoNombre: string;
  cardinalidad: string | null;
  color: ColorRelacion;
  activa: boolean;
}

const eventos = computed<EventoEnriquecido[]>(() =>
  items.value.map((item) => {
    const tipo =
      item.tipo_relacion_id !== null
        ? tiposPorId.value.get(item.tipo_relacion_id)
        : undefined;

    return {
      ...item,
      tipoNombre: tipo?.nombre ?? "Relación eliminada",
      cardinalidad: tipo?.cardinalidad ?? null,
      color: colorPorTipoRelacion(item.tipo_relacion_id),
      activa: item.fecha_hora_fin === null,
    };
  }),
);

async function cargarTipos() {
  try {
    tiposRelacion.value = await commands.obtenerTiposRelacion(null);
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error al cargar tipos de relación",
      detail: parseTauriError(err),
      life: 4000,
    });
  }
}

async function cargarHistorial(append = false) {
  if (append) {
    cargandoMas.value = true;
  } else {
    cargando.value = true;
    nextCursor.value = null;
  }

  try {
    const res = await commands.obtenerHistorialRelaciones({
      registro_id: props.registroId,
      tipo_relacion_id: tipoRelacionFiltro.value,
      solo_activas: soloActivas.value ? true : null,
      desde: null,
      hasta: null,
      cursor_id: append ? nextCursor.value : null,
      limit: props.pageSize,
    });

    items.value = append ? [...items.value, ...res.items] : res.items;
    nextCursor.value = res.next_cursor;
  } catch (err) {
    toast.add({
      severity: "error",
      summary: "Error al cargar historial",
      detail: parseTauriError(err),
      life: 4500,
    });
  } finally {
    cargando.value = false;
    cargandoMas.value = false;
  }
}

watch([() => props.registroId, tipoRelacionFiltro, soloActivas], () => {
  cargarHistorial(false);
});

onMounted(async () => {
  await Promise.all([cargarTipos(), cargarHistorial(false)]);
});
</script>

<template>
  <div class="flex flex-col gap-5">
    <!-- Barra de filtros y leyenda -->
    <div
      class="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900"
    >
      <div class="flex flex-wrap items-center gap-3">
        <Select
          v-model="tipoRelacionFiltro"
          :options="tiposRelacion"
          option-label="nombre"
          option-value="id"
          placeholder="Todos los tipos de relación"
          show-clear
          size="small"
          class="w-60"
        >
          <template #option="{ option }">
            <div class="flex items-center gap-2">
              <span
                class="h-2.5 w-2.5 shrink-0 rounded-full"
                :style="{
                  backgroundColor: colorPorTipoRelacion(option.id).accent,
                }"
              />
              <span>{{ option.nombre }}</span>
            </div>
          </template>
        </Select>

        <label class="flex cursor-pointer items-center gap-2 text-sm">
          <ToggleSwitch v-model="soloActivas" />
          <span class="text-surface-700 dark:text-surface-300">
            Solo activas
          </span>
        </label>
      </div>

      <Button
        label="Refrescar"
        severity="secondary"
        outlined
        size="small"
        :loading="cargando"
        @click="cargarHistorial(false)"
      >
        <template #icon>
          <RefreshCw size="1em" :class="{ 'animate-spin': cargando }" />
        </template>
      </Button>
    </div>

    <!-- Estado cargando inicial -->
    <div
      v-if="cargando && eventos.length === 0"
      class="flex flex-col items-center justify-center gap-2 py-14"
    >
      <Loader :size="32" class="animate-spin text-primary" />
      <span class="text-sm text-surface-500">Cargando línea de tiempo…</span>
    </div>

    <!-- Estado vacío -->
    <div
      v-else-if="eventos.length === 0"
      class="flex flex-col items-center justify-center gap-2 rounded-xl border border-dashed border-surface-300 py-14 text-surface-500 dark:border-surface-700"
    >
      <History :size="28" />
      <span class="text-sm"
        >No hay movimientos registrados con estos filtros.</span
      >
    </div>

    <!-- Timeline alternate de PrimeVue -->
    <Timeline v-else :value="eventos" align="alternate" class="w-full">
      <!-- Marcador customizado con color determinista -->
      <template #marker="{ item }">
        <span
          class="flex h-8 w-8 items-center justify-center rounded-full text-white shadow-sm ring-4 ring-surface-50 dark:ring-surface-950"
          :style="{ backgroundColor: item.color.accent }"
          v-tooltip.top="item.tipoNombre"
        >
          <Link2 :size="15" />
        </span>
      </template>

      <!-- Lado opuesto: fechas y duración -->
      <template #opposite="{ item }">
        <div class="flex flex-col gap-0.5 py-1 text-xs text-surface-500">
          <span
            class="inline-flex items-center gap-1 font-medium text-surface-700 dark:text-surface-300"
          >
            <Calendar :size="12" />
            {{ formatearFechaHora(item.fecha_hora_inicio) }}
          </span>
          <span class="inline-flex items-center gap-1">
            <Clock :size="12" />
            {{ calcularDuracion(item.fecha_hora_inicio, item.fecha_hora_fin) }}
          </span>
        </div>
      </template>

      <!-- Contenido principal del evento -->
      <template #content="{ item }">
        <Card
          class="mb-4 border border-surface-200 shadow-xs dark:border-surface-800"
          :style="{ borderTop: `3px solid ${item.color.accent}` }"
        >
          <template #title>
            <div
              class="flex flex-wrap items-center justify-between gap-2 text-base"
            >
              <span
                class="inline-flex items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-semibold"
                :style="{
                  backgroundColor: item.color.softBg,
                  color: item.color.accent,
                  border: `1px solid ${item.color.border}`,
                }"
              >
                {{ item.tipoNombre }}
                <span v-if="item.cardinalidad" class="opacity-75">
                  ({{ item.cardinalidad }})
                </span>
              </span>

              <Tag
                :value="item.activa ? 'Activa' : 'Finalizada'"
                :severity="item.activa ? 'success' : 'secondary'"
                rounded
              />
            </div>
          </template>

          <template #content>
            <div class="flex flex-col gap-2 text-sm">
              <!-- Origen -> Destino -->
              <div
                class="flex flex-wrap items-center gap-2 rounded-lg bg-surface-50 px-3 py-2 font-mono text-xs dark:bg-surface-950"
              >
                <span>
                  Origen:
                  <strong>{{
                    item.origen_id !== null
                      ? `#${String(item.origen_id).padStart(3, "0")}`
                      : "Eliminado"
                  }}</strong>
                </span>
                <ArrowRight :size="14" class="text-surface-400" />
                <span>
                  Destino:
                  <strong>{{
                    item.destino_id !== null
                      ? `#${String(item.destino_id).padStart(3, "0")}`
                      : "Eliminado"
                  }}</strong>
                </span>
              </div>

              <!-- Cierre si ya finalizó -->
              <div
                v-if="item.fecha_hora_fin"
                class="flex items-center gap-1.5 text-xs text-surface-500"
              >
                <CheckCircle2 :size="13" />
                Finalizó el {{ formatearFechaHora(item.fecha_hora_fin) }}
              </div>
            </div>
          </template>
        </Card>
      </template>
    </Timeline>

    <!-- Paginación por cursor -->
    <div v-if="nextCursor !== null" class="flex justify-center">
      <Button
        label="Cargar más movimientos"
        severity="secondary"
        outlined
        size="small"
        :loading="cargandoMas"
        @click="cargarHistorial(true)"
      />
    </div>
  </div>
</template>
