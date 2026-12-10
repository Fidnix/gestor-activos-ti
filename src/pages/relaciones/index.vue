<script setup lang="ts">
import { onMounted } from "vue";
import { useCategorias } from "@/features/categoria/useCategoria";
import TiposRelacionTable from "@/features/relaciones/TiposRelacionTable.vue";

definePage({
  meta: {
    title: "Tipos de relación",
  },
});

const { categorias, cargarCategorias } = useCategorias();

onMounted(() => {
  if (categorias.value.length === 0) {
    cargarCategorias(null);
  }
});
</script>

<template>
  <TiposRelacionTable :categorias="categorias" />
</template>
