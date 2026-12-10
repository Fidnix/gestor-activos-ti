<script setup lang="ts">
import { computed, watch } from "vue";
import {
  ArrowLeft,
  ArrowRight,
  Link2,
  Loader,
  Plus,
  RefreshCw,
  Unlink,
} from "@lucide/vue";
import { Button, Tag, useConfirm } from "primevue";
import type { Categoria } from "@/bindings";
import DynamicIcon from "@/components/DynamicIcon.vue";
import { formatearFechaHora } from "@/features/historial/historial.helpers";
import { CARDINALIDAD_SEVERITY } from "../tipoRelacion.schema";
import { useRelaciones, type RelacionEnriquecida } from "../useRelaciones";

const props = defineProps<{
  registroId: number;
  categoria: Categoria;
}>();

const emit = defineEmits<{
  openDrawer: [];
}>();

const confirm = useConfirm();

const {
  cargandoPorRegistro,
  guardando,
  cargarRelacionesDeRegistro,
  obtenerRelacionesEnriquecidas,
  eliminarRelacion,
} = useRelaciones();

const cargando = computed(() =>
  Boolean(cargandoPorRegistro.value[props.registroId]),
);

const relaciones = computed(() =>
  obtenerRelacionesEnriquecidas(props.registroId),
);

interface GrupoRelaciones {
  key: string;
  nombre: string;
  cardinalidad: string | null;
  colorAccent: string;
  colorSoftBg: string;
  colorBorder: string;
  items: RelacionEnriquecida[];
}

const grupos = computed<GrupoRelaciones[]>(() => {
  const map = new Map<string, GrupoRelaciones>();

  for (const item of relaciones.value) {
    const key = `${item.relacion.tipo_relacion_id}:${item.sentido}`;
    let grupo = map.get(key);
    if (!grupo) {
      grupo = {
        key,
        nombre:
          item.tipo?.nombre ?? `Relación #${item.relacion.tipo_relacion_id}`,
        cardinalidad: item.tipo?.cardinalidad ?? null,
        colorAccent: item.color.accent,
        colorSoftBg: item.color.softBg,
        colorBorder: item.color.border,
        items: [],
      };
      map.set(key, grupo);
    }
    grupo.items.push(item);
  }

  return Array.from(map.values());
});

watch(
  () => [props.registroId, props.categoria.id] as const,
  ([regId, catId]) => {
    if (regId > 0) cargarRelacionesDeRegistro(regId, catId);
  },
  { immediate: true },
);

function confirmarDesvincular(item: RelacionEnriquecida) {
  const avisoHistorial = item.tipo?.guardar_historial
    ? " El cierre quedará registrado en el historial."
    : "";

  confirm.require({
    message: `¿Desvincular "${item.contraparteLabel}" de "${item.tipo?.nombre ?? "esta relación"}"?${avisoHistorial}`,
    header: "Confirmar desvinculación",
    acceptLabel: "Desvincular",
    rejectLabel: "Cancelar",
    acceptClass: "p-button-danger",
    accept: () => eliminarRelacion(item.relacion),
  });
}
</script>

<template>
  <div
    class="rounded-lg border border-surface-200 bg-surface-50 p-3 dark:border-surface-800 dark:bg-surface-950/60"
  >
    <!-- Cabecera del expandible -->
    <div class="mb-2.5 flex flex-wrap items-center justify-between gap-2">
      <div
        class="flex items-center gap-2 text-xs font-semibold uppercase tracking-wide text-surface-600 dark:text-surface-400"
      >
        <Link2 :size="14" class="text-primary" />
        <span>Relaciones activas ({{ relaciones.length }})</span>
      </div>

      <div class="flex items-center gap-1.5">
        <Button
          type="button"
          severity="secondary"
          text
          rounded
          size="small"
          aria-label="Refrescar relaciones"
          v-tooltip.top="'Refrescar'"
          :disabled="cargando"
          @click="cargarRelacionesDeRegistro(registroId, categoria.id, true)"
        >
          <template #icon>
            <RefreshCw size="1em" :class="{ 'animate-spin': cargando }" />
          </template>
        </Button>

        <Button
          type="button"
          label="Gestionar / Vincular"
          severity="secondary"
          outlined
          size="small"
          @click="emit('openDrawer')"
        >
          <template #icon><Plus size="1em" /></template>
        </Button>
      </div>
    </div>

    <!-- Cargando -->
    <div
      v-if="cargando && relaciones.length === 0"
      class="flex items-center justify-center gap-2 py-4 text-xs text-surface-500"
    >
      <Loader :size="16" class="animate-spin text-primary" />
      <span>Cargando relaciones…</span>
    </div>

    <!-- Sin relaciones -->
    <p
      v-else-if="grupos.length === 0"
      class="py-3 text-center text-xs italic text-surface-500"
    >
      Este registro aún no tiene vínculos activos.
    </p>

    <!-- Listado agrupado compacto -->
    <div v-else class="grid grid-cols-1 gap-2.5 md:grid-cols-2">
      <div
        v-for="grupo in grupos"
        :key="grupo.key"
        class="rounded-md border border-surface-200 bg-surface-0 p-2.5 dark:border-surface-800 dark:bg-surface-900"
        :style="{ borderLeft: `3px solid ${grupo.colorAccent}` }"
      >
        <div class="mb-2 flex items-center justify-between gap-2">
          <span
            class="inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-xs font-semibold"
            :style="{
              backgroundColor: grupo.colorSoftBg,
              color: grupo.colorAccent,
              border: `1px solid ${grupo.colorBorder}`,
            }"
          >
            {{ grupo.nombre }}
          </span>

          <Tag
            v-if="grupo.cardinalidad"
            :value="grupo.cardinalidad"
            :severity="
              CARDINALIDAD_SEVERITY[
                grupo.cardinalidad as keyof typeof CARDINALIDAD_SEVERITY
              ]
            "
            class="font-mono! text-[11px]!"
          />
        </div>

        <ul
          class="flex flex-col divide-y divide-surface-100 dark:divide-surface-800"
        >
          <li
            v-for="item in grupo.items"
            :key="item.relacion.id"
            class="flex items-center justify-between gap-2 py-1.5 first:pt-0 last:pb-0"
          >
            <div class="flex min-w-0 items-center gap-2">
              <ArrowRight
                v-if="item.sentido === 'saliente'"
                :size="13"
                class="shrink-0 text-surface-400"
                v-tooltip.top="'Relación saliente (este registro es origen)'"
              />
              <ArrowLeft
                v-else
                :size="13"
                class="shrink-0 text-surface-400"
                v-tooltip.top="'Relación entrante (este registro es destino)'"
              />

              <DynamicIcon
                v-if="item.contraparteCategoria"
                :name="item.contraparteCategoria.icono"
                class="shrink-0 text-surface-500"
              />

              <div class="flex min-w-0 flex-col">
                <span class="truncate text-xs font-medium">
                  {{ item.contraparteLabel }}
                </span>
                <span class="text-[11px] text-surface-500">
                  {{ item.contraparteCategoria?.nombre ?? "Registro" }} ·
                  {{ formatearFechaHora(item.relacion.fecha_hora_creacion) }}
                </span>
              </div>
            </div>

            <Button
              type="button"
              severity="danger"
              text
              rounded
              size="small"
              aria-label="Desvincular"
              v-tooltip.top="'Desvincular'"
              :disabled="guardando"
              @click="confirmarDesvincular(item)"
            >
              <template #icon><Unlink size="1em" /></template>
            </Button>
          </li>
        </ul>
      </div>
    </div>
  </div>
</template>
