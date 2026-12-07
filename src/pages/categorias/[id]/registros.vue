<script setup lang="ts">
import { shallowRef, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { Loader } from "@lucide/vue";
import { Button } from "primevue";
import type { CampoFormulario_Serialize, Categoria } from "@/bindings";
import { useCategorias } from "@/features/categoria/useCategoria";
import RegistrosTable from "@/features/registros/RegistrosTable.vue";

definePage({
  meta: {
    title: "Registros",
  },
});

const route = useRoute("/categorias/[id]/registros");
const router = useRouter();
const { cargarCategoriaConCampos, cargandoDetalle } = useCategorias();

const datosCategoria = shallowRef<{
  categoria: Categoria;
  campos: CampoFormulario_Serialize[];
} | null>(null);

let requestSeq = 0;

async function cargarEsquema(id: number) {
  const seq = ++requestSeq;
  const res = await cargarCategoriaConCampos(id);
  if (seq === requestSeq) {
    datosCategoria.value = res;
  }
}

watch(
  () => route.params.id,
  (id) => {
    datosCategoria.value = null;
    const catId = Number(id);
    if (!id || Number.isNaN(catId)) return;
    cargarEsquema(catId);
  },
  { immediate: true },
);
</script>

<template>
  <div
    v-if="cargandoDetalle && !datosCategoria"
    class="flex flex-col items-center justify-center gap-2 py-16"
  >
    <Loader :size="36" class="animate-spin text-primary" />
    <span class="text-sm text-surface-500">Cargando esquema de categoría…</span>
  </div>

  <RegistrosTable
    v-else-if="datosCategoria"
    :categoria="datosCategoria.categoria"
    :campos="datosCategoria.campos"
    @campos-actualizados="cargarEsquema(datosCategoria.categoria.id)"
  />

  <div v-else class="flex flex-col items-center justify-center gap-3 py-16">
    <p class="text-sm text-surface-500">No se encontró la categoría.</p>
    <Button
      label="Volver a categorías"
      severity="secondary"
      outlined
      size="small"
      @click="router.push('/categorias')"
    />
  </div>
</template>
