<script setup lang="ts">
import { useRoute } from "vue-router";
const route = useRoute();

definePage({
  meta: {
    title: "Hola",
  },
});
</script>

<template>
  <h1>Inicio</h1>
  <p>Ruta actual: {{ route.fullPath }}</p>
</template>
