<script setup lang="ts">
import { shallowRef, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { Loader } from "@lucide/vue";
import { Button } from "primevue";
import { commands, type Categoria, type TipoRelacion } from "@/bindings";
import { useTiposRelacion } from "@/features/relaciones/useTiposRelacion";
import TipoRelacionForm from "@/features/relaciones/TipoRelacionForm.vue";

definePage({
  meta: {
    title: "Editar tipo de relación",
  },
});

const route = useRoute("/relaciones/[id]/editar");
const router = useRouter();
const { cargarTipoRelacionPorId, cargandoDetalle } = useTiposRelacion();

const payload = shallowRef<{
  tipoRelacion: TipoRelacion;
  categorias: Categoria[];
} | null>(null);

let reqSeq = 0;

watch(
  () => route.params.id,
  async (rawId) => {
    payload.value = null;
    const id = Number(rawId);
    if (!rawId || Number.isNaN(id)) return;

    const seq = ++reqSeq;
    const [tipoRelacion, categorias] = await Promise.all([
      cargarTipoRelacionPorId(id),
      commands.obtenerCategorias(null),
    ]);

    if (seq === reqSeq && tipoRelacion) {
      payload.value = { tipoRelacion, categorias };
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
    <span class="text-sm text-surface-500">Cargando tipo de relación…</span>
  </div>

  <TipoRelacionForm
    v-else-if="payload"
    :key="payload.tipoRelacion.id"
    mode="editar"
    :initial-data="payload.tipoRelacion"
    :categorias="payload.categorias"
    @success="router.push('/relaciones')"
    @cancel="router.push('/relaciones')"
  />

  <div v-else class="flex flex-col items-center justify-center gap-3 py-16">
    <p class="text-sm text-surface-500">
      No se encontró el tipo de relación solicitado.
    </p>
    <Button
      label="Volver a tipos de relación"
      severity="secondary"
      outlined
      size="small"
      @click="router.push('/relaciones')"
    />
  </div>
</template>
