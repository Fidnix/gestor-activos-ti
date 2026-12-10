<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useRouter } from "vue-router";
import {
  ArrowLeft,
  ArrowRight,
  Link2,
  Loader,
  Plus,
  RefreshCw,
  Settings2,
  Unlink,
} from "@lucide/vue";
import {
  Button,
  Divider,
  Drawer,
  Message,
  Select,
  Tag,
  useConfirm,
} from "primevue";
import type { CampoFormulario_Serialize, Categoria } from "@/bindings";
import DynamicIcon from "@/components/DynamicIcon.vue";
import { formatearFechaHora } from "@/features/historial/historial.helpers";
import {
  FIELD_KEY,
  formatValorCelda,
  type RegistroRow,
} from "@/features/registros/registro.helpers";
import { CARDINALIDAD_SEVERITY } from "../tipoRelacion.schema";
import {
  formatearResumenRegistro,
  useRelaciones,
  type OpcionTipoVinculacion,
  type RelacionEnriquecida,
} from "../useRelaciones";

const props = defineProps<{
  registro: RegistroRow | null;
  categoria: Categoria;
  campos: CampoFormulario_Serialize[];
}>();

const emit = defineEmits<{
  close: [];
}>();

const router = useRouter();
const confirm = useConfirm();

const {
  cargandoPorRegistro,
  registrosPorCategoria,
  guardando,
  cargarRelacionesDeRegistro,
  asegurarRegistrosCategoria,
  obtenerOpcionesVinculacion,
  obtenerRelacionesEnriquecidas,
  crearRelacion,
  eliminarRelacion,
} = useRelaciones();

const tipoSeleccionadoKey = ref<string | null>(null);
const contraparteId = ref<number | null>(null);

const visible = computed({
  get: () => props.registro !== null,
  set: (v) => {
    if (!v) emit("close");
  },
});

const cargando = computed(() =>
  props.registro
    ? Boolean(cargandoPorRegistro.value[props.registro.id])
    : false,
);

const resumenCampos = computed(() => {
  if (!props.registro) return [];
  return props.campos
    .map((c) => ({
      id: c.id,
      nombre: c.nombre_campo,
      valor: formatValorCelda(c, props.registro![FIELD_KEY(c.id)]),
    }))
    .filter((item) => item.valor.trim() !== "")
    .slice(0, 4);
});

const opcionesTipo = computed<OpcionTipoVinculacion[]>(() =>
  obtenerOpcionesVinculacion(props.categoria.id),
);

const opcionActiva = computed(
  () =>
    opcionesTipo.value.find((o) => o.key === tipoSeleccionadoKey.value) ?? null,
);

const relacionesActivas = computed(() =>
  props.registro ? obtenerRelacionesEnriquecidas(props.registro.id) : [],
);

// Registros candidatos de la categoría contraparte (excluyendo el propio registro y ya vinculados)
const candidatosContraparte = computed(() => {
  if (!opcionActiva.value || !props.registro) return [];

  const regs =
    registrosPorCategoria.value[opcionActiva.value.categoriaContraparteId] ??
    [];

  const yaVinculados = new Set(
    relacionesActivas.value
      .filter(
        (r) =>
          r.relacion.tipo_relacion_id === opcionActiva.value!.tipo.id &&
          r.sentido === opcionActiva.value!.sentido,
      )
      .map((r) => r.contraparteId),
  );

  return regs
    .filter((r) => r.id !== props.registro!.id && !yaVinculados.has(r.id))
    .map((r) => ({
      id: r.id,
      label: formatearResumenRegistro(r),
    }));
});

watch(
  () => props.registro?.id ?? null,
  async (regId) => {
    tipoSeleccionadoKey.value = null;
    contraparteId.value = null;
    if (regId && regId > 0) {
      await cargarRelacionesDeRegistro(regId, props.categoria.id);
      if (opcionesTipo.value.length > 0 && !tipoSeleccionadoKey.value) {
        tipoSeleccionadoKey.value = opcionesTipo.value[0]!.key;
      }
    }
  },
  { immediate: true },
);

watch(opcionActiva, (op) => {
  contraparteId.value = null;
  if (op) {
    asegurarRegistrosCategoria(op.categoriaContraparteId);
  }
});

async function handleVincular() {
  if (!props.registro || !opcionActiva.value || !contraparteId.value) return;

  const { tipo, sentido } = opcionActiva.value;
  const origen_id =
    sentido === "saliente" ? props.registro.id : contraparteId.value;
  const destino_id =
    sentido === "saliente" ? contraparteId.value : props.registro.id;

  const creada = await crearRelacion({
    tipo_relacion_id: tipo.id,
    origen_id,
    destino_id,
  });

  if (creada) {
    contraparteId.value = null;
  }
}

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

function irAConfigurarRelaciones() {
  emit("close");
  router.push("/relaciones/crear");
}
</script>

<template>
  <Drawer v-model:visible="visible" position="right" class="w-full! max-w-xl!">
    <template #header>
      <div class="flex min-w-0 items-center gap-2.5">
        <div
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary"
        >
          <DynamicIcon :name="categoria.icono" />
        </div>
        <div class="flex min-w-0 flex-col">
          <span class="truncate text-sm font-semibold">
            {{ categoria.nombre }}
            <span v-if="registro" class="font-mono text-primary">
              #{{ String(registro.id).padStart(3, "0") }}
            </span>
          </span>
          <span class="text-xs text-surface-500">
            Detalle y gestión de relaciones
          </span>
        </div>
      </div>
    </template>

    <div v-if="registro" class="flex flex-col gap-5">
      <!-- Resumen rápido del registro -->
      <section
        v-if="resumenCampos.length > 0"
        class="grid grid-cols-2 gap-2.5 rounded-lg border border-surface-200 bg-surface-50 p-3 dark:border-surface-800 dark:bg-surface-950"
      >
        <div
          v-for="campo in resumenCampos"
          :key="campo.id"
          class="flex min-w-0 flex-col"
        >
          <span class="text-[11px] text-surface-500">{{ campo.nombre }}</span>
          <span class="truncate text-xs font-medium">{{ campo.valor }}</span>
        </div>
      </section>

      <!-- Formulario de vinculación rápida -->
      <section
        class="flex flex-col gap-3 rounded-lg border border-surface-200 bg-surface-0 p-4 dark:border-surface-800 dark:bg-surface-900"
      >
        <div class="flex items-center justify-between gap-2">
          <span class="flex items-center gap-1.5 text-sm font-semibold">
            <Link2 :size="15" class="text-primary" />
            Nueva vinculación
          </span>

          <Tag
            v-if="opcionActiva"
            :value="opcionActiva.tipo.cardinalidad"
            :severity="CARDINALIDAD_SEVERITY[opcionActiva.tipo.cardinalidad]"
            class="font-mono!"
          />
        </div>

        <Message
          v-if="!cargando && opcionesTipo.length === 0"
          severity="secondary"
          size="small"
        >
          <div class="flex flex-col gap-2 text-xs">
            <span>
              No hay tipos de relación configurados para
              <strong>{{ categoria.nombre }}</strong>.
            </span>
            <div>
              <Button
                type="button"
                label="Crear tipo de relación"
                severity="secondary"
                outlined
                size="small"
                @click="irAConfigurarRelaciones"
              >
                <template #icon><Settings2 size="1em" /></template>
              </Button>
            </div>
          </div>
        </Message>

        <template v-else>
          <div class="flex flex-col gap-1">
            <label
              class="text-xs font-medium text-surface-600 dark:text-surface-400"
            >
              Tipo de relación
            </label>
            <Select
              v-model="tipoSeleccionadoKey"
              :options="opcionesTipo"
              option-label="label"
              option-value="key"
              placeholder="Selecciona una relación..."
              size="small"
              fluid
            >
              <template #option="{ option }">
                <div class="flex items-center justify-between gap-2 text-xs">
                  <div class="flex items-center gap-2">
                    <span
                      class="h-2.5 w-2.5 shrink-0 rounded-full"
                      :style="{ backgroundColor: option.color.accent }"
                    />
                    <span>{{ option.label }}</span>
                  </div>
                  <span class="font-mono text-surface-500">
                    {{ option.tipo.cardinalidad }}
                  </span>
                </div>
              </template>
            </Select>
          </div>

          <div v-if="opcionActiva" class="flex flex-col gap-1">
            <label
              class="text-xs font-medium text-surface-600 dark:text-surface-400"
            >
              {{
                opcionActiva.categoriaContraparte?.nombre ??
                "Registro a vincular"
              }}
            </label>
            <Select
              v-model="contraparteId"
              :options="candidatosContraparte"
              option-label="label"
              option-value="id"
              placeholder="Buscar registro..."
              filter
              show-clear
              size="small"
              fluid
              empty-message="No hay registros disponibles para vincular"
            />
          </div>

          <div class="flex justify-end">
            <Button
              type="button"
              label="Vincular"
              size="small"
              :loading="guardando"
              :disabled="!opcionActiva || !contraparteId"
              @click="handleVincular"
            >
              <template #icon><Plus size="1em" /></template>
            </Button>
          </div>
        </template>
      </section>

      <Divider class="my-0!" />

      <!-- Vínculos activos -->
      <section class="flex flex-col gap-2.5">
        <div class="flex items-center justify-between gap-2">
          <span class="text-sm font-semibold">
            Vínculos activos ({{ relacionesActivas.length }})
          </span>

          <Button
            type="button"
            severity="secondary"
            text
            rounded
            size="small"
            aria-label="Refrescar"
            v-tooltip.top="'Refrescar'"
            :disabled="cargando"
            @click="cargarRelacionesDeRegistro(registro.id, categoria.id, true)"
          >
            <template #icon>
              <RefreshCw size="1em" :class="{ 'animate-spin': cargando }" />
            </template>
          </Button>
        </div>

        <div
          v-if="cargando && relacionesActivas.length === 0"
          class="flex items-center justify-center gap-2 py-6 text-xs text-surface-500"
        >
          <Loader :size="18" class="animate-spin text-primary" />
          <span>Cargando vínculos…</span>
        </div>

        <p
          v-else-if="relacionesActivas.length === 0"
          class="rounded-lg border border-dashed border-surface-300 py-6 text-center text-xs text-surface-500 dark:border-surface-700"
        >
          No hay relaciones activas para este registro.
        </p>

        <ul v-else class="flex flex-col gap-2">
          <li
            v-for="item in relacionesActivas"
            :key="item.relacion.id"
            class="flex items-center justify-between gap-2 rounded-lg border border-surface-200 bg-surface-0 p-3 dark:border-surface-800 dark:bg-surface-900"
            :style="{ borderLeft: `3px solid ${item.color.accent}` }"
          >
            <div class="flex min-w-0 flex-col gap-1">
              <div class="flex flex-wrap items-center gap-1.5">
                <span
                  class="rounded-full px-2 py-0.5 text-[11px] font-semibold"
                  :style="{
                    backgroundColor: item.color.softBg,
                    color: item.color.accent,
                    border: `1px solid ${item.color.border}`,
                  }"
                >
                  {{
                    item.tipo?.nombre ??
                    `Relación #${item.relacion.tipo_relacion_id}`
                  }}
                </span>

                <span
                  class="inline-flex items-center gap-1 text-[11px] text-surface-500"
                >
                  <ArrowRight v-if="item.sentido === 'saliente'" :size="12" />
                  <ArrowLeft v-else :size="12" />
                  {{ item.contraparteCategoria?.nombre ?? "Registro" }}
                </span>
              </div>

              <span class="truncate text-sm font-medium">
                {{ item.contraparteLabel }}
              </span>

              <span class="text-[11px] text-surface-500">
                Vinculado el
                {{ formatearFechaHora(item.relacion.fecha_hora_creacion) }}
              </span>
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
      </section>

      <!-- Aquí integraremos el historial del registro en el siguiente paso -->
    </div>
  </Drawer>
</template>
