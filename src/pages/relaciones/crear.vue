<script setup lang="ts">
import { onMounted } from "vue";
import { useRouter } from "vue-router";
import { Loader } from "@lucide/vue";
import { useCategorias } from "@/features/categoria/useCategoria";
import TipoRelacionForm from "@/features/relaciones/TipoRelacionForm.vue";

definePage({
  meta: {
    title: "Crear tipo de relación",
  },
});

const router = useRouter();
const { categorias, cargandoLista, cargarCategorias } = useCategorias();

onMounted(() => {
  if (categorias.value.length === 0) {
    cargarCategorias(null);
  }
});
</script>

<template>
  <div
    v-if="cargandoLista && categorias.length === 0"
    class="flex flex-col items-center justify-center gap-2 py-16"
  >
    <Loader :size="32" class="animate-spin text-primary" />
    <span class="text-sm text-surface-500">Cargando categorías…</span>
  </div>

  <TipoRelacionForm
    v-else
    mode="crear"
    :categorias="categorias"
    @success="router.push('/relaciones')"
    @cancel="router.push('/relaciones')"
  />
</template>
