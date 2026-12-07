<script setup lang="ts">
import { onMounted, shallowRef } from "vue";
import { useRouter } from "vue-router";
import { Loader } from "@lucide/vue";
import { commands, type Categoria, type TipoRelacion } from "@/bindings";
import FormatoForm from "@/features/formatos/FormatoForm.vue";

definePage({
  meta: {
    title: "Crear formato de exportación",
  },
});

const router = useRouter();
const cargando = shallowRef(true);
const categorias = shallowRef<Categoria[]>([]);
const tiposRelacion = shallowRef<TipoRelacion[]>([]);

onMounted(async () => {
  try {
    const [cats, rels] = await Promise.all([
      commands.obtenerCategorias(null),
      commands.obtenerTiposRelacion(null),
    ]);
    categorias.value = cats;
    tiposRelacion.value = rels;
  } finally {
    cargando.value = false;
  }
});
</script>

<template>
  <div
    v-if="cargando"
    class="flex flex-col items-center justify-center gap-2 py-16"
  >
    <Loader :size="32" class="animate-spin text-primary" />
    <span class="text-sm text-surface-500">Cargando esquema disponible…</span>
  </div>

  <FormatoForm
    v-else
    mode="crear"
    :categorias="categorias"
    :tipos-relacion="tiposRelacion"
    @success="router.push('/formatos')"
    @cancel="router.push('/formatos')"
  />
</template>
