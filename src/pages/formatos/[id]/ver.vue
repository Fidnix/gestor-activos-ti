<script setup lang="ts">
import { ref, shallowRef, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ArrowLeft, Loader, Pencil, Play } from "@lucide/vue";
import { Button } from "primevue";
import {
  commands,
  type Categoria,
  type FormatoExportacion_Serialize,
  type TipoRelacion,
} from "@/bindings";
import { useFormatos } from "@/features/formatos/useFormatos";
import FormatoForm from "@/features/formatos/FormatoForm.vue";
import GenerarDocumentoDialog from "@/features/formatos/components/GenerarDocumentoDialog.vue";

definePage({
  meta: {
    title: "Detalle de formato",
  },
});

const route = useRoute("/formatos/[id]/ver");
const router = useRouter();
const { cargarFormatoPorId, cargandoDetalle } = useFormatos();

const payload = shallowRef<{
  formato: FormatoExportacion_Serialize;
  categorias: Categoria[];
  tiposRelacion: TipoRelacion[];
} | null>(null);

const formatoAGenerar = ref<FormatoExportacion_Serialize | null>(null);

let reqSeq = 0;

watch(
  () => route.params.id,
  async (rawId) => {
    payload.value = null;
    const id = Number(rawId);
    if (!rawId || Number.isNaN(id)) return;

    const seq = ++reqSeq;
    const [formato, categorias, tiposRelacion] = await Promise.all([
      cargarFormatoPorId(id),
      commands.obtenerCategorias(null),
      commands.obtenerTiposRelacion(null),
    ]);

    if (seq === reqSeq && formato) {
      payload.value = { formato, categorias, tiposRelacion };
    }
  },
  { immediate: true },
);
</script>

<template>
  <div
    v-if="cargandoDetalle && !payload"
    class="flex flex-col items-center justify-center gap-2 py-16"
  >
    <Loader :size="32" class="animate-spin text-primary" />
    <span class="text-sm text-surface-500">Cargando detalle…</span>
  </div>

  <div v-else-if="payload" class="flex flex-col gap-4">
    <div class="flex max-w-4xl flex-wrap items-center justify-between gap-2">
      <Button
        label="Volver"
        severity="secondary"
        outlined
        size="small"
        @click="router.push('/formatos')"
      >
        <template #icon><ArrowLeft size="1em" /></template>
      </Button>

      <div class="flex items-center gap-2">
        <Button
          label="Editar"
          severity="secondary"
          outlined
          size="small"
          @click="router.push(`/formatos/${payload.formato.id}/editar`)"
        >
          <template #icon><Pencil size="1em" /></template>
        </Button>

        <Button
          label="Generar documento"
          size="small"
          @click="formatoAGenerar = payload.formato"
        >
          <template #icon><Play size="1em" /></template>
        </Button>
      </div>
    </div>

    <FormatoForm
      :key="payload.formato.id"
      mode="ver"
      :initial-data="payload.formato"
      :categorias="payload.categorias"
      :tipos-relacion="payload.tiposRelacion"
    />

    <GenerarDocumentoDialog
      :formato="formatoAGenerar"
      @close="formatoAGenerar = null"
    />
  </div>

  <div v-else class="flex flex-col items-center justify-center gap-3 py-16">
    <p class="text-sm text-surface-500">
      No se encontró el formato solicitado.
    </p>
    <Button
      label="Volver a formatos"
      severity="secondary"
      outlined
      size="small"
      @click="router.push('/formatos')"
    />
  </div>
</template>
