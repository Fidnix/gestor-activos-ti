<script setup lang="ts">
import { shallowRef, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { Loader } from "@lucide/vue";
import { Button } from "primevue";
import {
  commands,
  type Categoria,
  type FormatoExportacion_Serialize,
  type TipoRelacion,
} from "@/bindings";
import { useFormatos } from "@/features/formatos/useFormatos";
import FormatoForm from "@/features/formatos/FormatoForm.vue";

definePage({
  meta: {
    title: "Editar formato",
  },
});

const route = useRoute("/formatos/[id]/editar");
const router = useRouter();
const { cargarFormatoPorId, cargandoDetalle } = useFormatos();

const payload = shallowRef<{
  formato: FormatoExportacion_Serialize;
  categorias: Categoria[];
  tiposRelacion: TipoRelacion[];
} | null>(null);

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
    <span class="text-sm text-surface-500">Cargando formato…</span>
  </div>

  <FormatoForm
    v-else-if="payload"
    :key="payload.formato.id"
    mode="editar"
    :initial-data="payload.formato"
    :categorias="payload.categorias"
    :tipos-relacion="payload.tiposRelacion"
    @success="router.push('/formatos')"
    @cancel="router.push('/formatos')"
  />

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
