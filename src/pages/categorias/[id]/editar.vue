<script setup lang="ts">
import type { CampoFormulario_Serialize, Categoria } from "@/bindings";
import CategoriaForm from "@/features/categoria/CategoriaForm.vue";
import { useCategorias } from "@/features/categoria/useCategoria";
import { LoaderCircle } from "@lucide/vue";
import { Button } from "primevue";
import { shallowRef, watch } from "vue";
import { useRoute, useRouter } from "vue-router";

definePage({
  meta: {
    title: "Editar categoría",
  },
});

const route = useRoute("/categorias/[id]/editar");
const router = useRouter();
const { cargarCategoriaConCampos, cargandoDetalle } = useCategorias();

const initialData = shallowRef<{
  categoria: Categoria;
  campos: CampoFormulario_Serialize[];
} | null>(null);

let requestSeq = 0;

watch(
  () => route.params.id,
  async (id) => {
    const seq = ++requestSeq;
    initialData.value = null;

    const rawId = Array.isArray(id) ? id[0] : id;
    const categoriaId = Number(rawId);

    if (!rawId || Number.isNaN(categoriaId)) return;

    const data = await cargarCategoriaConCampos(categoriaId);
    if (seq === requestSeq) {
      initialData.value = data;
    }
  },
  { immediate: true },
);

function volverAlListado() {
  router.push("/categorias");
}
</script>

<template>
  <div
    v-if="cargandoDetalle"
    class="flex flex-col items-center justify-center gap-2 py-16"
  >
    <LoaderCircle :size="36" class="animate-spin text-primary" />
    <span class="text-sm text-surface-500">Cargando categoría…</span>
  </div>

  <CategoriaForm
    v-else-if="initialData"
    mode="editar"
    :initial-data="initialData"
    @success="volverAlListado"
    @cancel="volverAlListado"
  />

  <div v-else class="flex flex-col items-center justify-center gap-3 py-16">
    <p class="text-sm text-surface-500">
      No se encontró la categoría solicitada.
    </p>
    <Button
      label="Volver al listado"
      severity="secondary"
      outlined
      size="small"
      @click="volverAlListado"
    />
  </div>
</template>
