<script setup lang="ts">
import { ref } from "vue";
import { Database, Link2 } from "@lucide/vue";
import { Button, Popover, Textarea } from "primevue";
import type { Cardinalidad } from "@/bindings";

export interface SqlViewOption {
  vista: string;
  label: string;
  columnas: string[];
}

export interface SqlRelacionOption {
  id: number;
  nombre: string;
  cardinalidad: Cardinalidad;
  vistaOrigen: string;
  vistaDestino: string;
  labelOrigen: string;
  labelDestino: string;
}

const props = withDefaults(
  defineProps<{
    views?: SqlViewOption[];
    relaciones?: SqlRelacionOption[];
    disabled?: boolean;
  }>(),
  {
    views: () => [],
    relaciones: () => [],
    disabled: false,
  },
);

const model = defineModel<string>({ required: true });

const viewsPopover = ref<InstanceType<typeof Popover> | null>(null);
const relsPopover = ref<InstanceType<typeof Popover> | null>(null);

function appendSnippet(snippet: string) {
  const actual = model.value.trimEnd();
  model.value = actual ? `${actual}\n${snippet}` : snippet;
}

function insertarVista(v: SqlViewOption) {
  const cols = v.columnas.length > 0 ? v.columnas.join(", ") : "*";
  const snippet = model.value.trim()
    ? v.vista
    : `SELECT ${cols}\nFROM ${v.vista}`;
  appendSnippet(snippet);
  viewsPopover.value?.hide();
}

function insertarJoin(rel: SqlRelacionOption) {
  const snippet =
    `JOIN Relaciones r_${rel.id} ON r_${rel.id}.origen_id = ${rel.vistaOrigen}.id AND r_${rel.id}.tipo_relacion_id = ${rel.id}\n` +
    `JOIN ${rel.vistaDestino} ON ${rel.vistaDestino}.id = r_${rel.id}.destino_id`;
  appendSnippet(snippet);
  relsPopover.value?.hide();
}
</script>

<template>
  <div class="flex flex-col gap-1.5">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <label for="formato-sql" class="text-sm font-medium">
        Consulta SQL *
      </label>

      <div v-if="!disabled" class="flex items-center gap-1.5">
        <Button
          v-if="props.views.length > 0"
          type="button"
          label="Vistas"
          severity="secondary"
          outlined
          size="small"
          @click="(e) => viewsPopover?.toggle(e)"
        >
          <template #icon><Database size="1em" /></template>
        </Button>

        <Button
          v-if="props.relaciones.length > 0"
          type="button"
          label="Relaciones (JOIN)"
          severity="secondary"
          outlined
          size="small"
          @click="(e) => relsPopover?.toggle(e)"
        >
          <template #icon><Link2 size="1em" /></template>
        </Button>
      </div>
    </div>

    <Textarea
      id="formato-sql"
      v-model="model"
      rows="6"
      auto-resize
      size="small"
      fluid
      :disabled="disabled"
      placeholder="SELECT * FROM v_laptops WHERE id = $id"
      class="font-mono! text-xs!"
    />

    <!-- Popover de vistas disponibles -->
    <Popover ref="viewsPopover" class="w-72">
      <div class="flex flex-col gap-1">
        <span class="px-2 py-1 text-xs font-semibold text-surface-500">
          Insertar vista SQL
        </span>
        <div class="flex max-h-56 flex-col gap-0.5 overflow-y-auto">
          <button
            v-for="v in props.views"
            :key="v.vista"
            type="button"
            class="flex flex-col rounded-md px-2 py-1.5 text-left hover:bg-surface-100 dark:hover:bg-surface-800"
            @click="insertarVista(v)"
          >
            <span class="text-sm font-medium">{{ v.label }}</span>
            <span class="font-mono text-xs text-surface-500">{{
              v.vista
            }}</span>
          </button>
        </div>
      </div>
    </Popover>

    <!-- Popover de relaciones para JOIN -->
    <Popover ref="relsPopover" class="w-80">
      <div class="flex flex-col gap-1">
        <span class="px-2 py-1 text-xs font-semibold text-surface-500">
          Insertar JOIN por relación
        </span>
        <div class="flex max-h-56 flex-col gap-0.5 overflow-y-auto">
          <button
            v-for="rel in props.relaciones"
            :key="rel.id"
            type="button"
            class="flex flex-col rounded-md px-2 py-1.5 text-left hover:bg-surface-100 dark:hover:bg-surface-800"
            @click="insertarJoin(rel)"
          >
            <span class="text-sm font-medium">
              {{ rel.nombre }}
              <span class="text-xs text-surface-500"
                >({{ rel.cardinalidad }})</span
              >
            </span>
            <span class="font-mono text-xs text-surface-500">
              {{ rel.vistaOrigen }} → {{ rel.vistaDestino }}
            </span>
          </button>
        </div>
      </div>
    </Popover>
  </div>
</template>
