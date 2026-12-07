<script setup lang="ts">
import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import { ArrowLeft, Compass, FolderOpen, Home } from "@lucide/vue";
import { Button, Divider, Tag } from "primevue";

definePage({
  meta: {
    title: "Página no encontrada",
  },
});

const route = useRoute();
const router = useRouter();

const rutaIntentada = computed(() => route.fullPath);

function volverAtras() {
  if (window.history.length > 1) {
    router.back();
  } else {
    router.push("/");
  }
}
</script>

<template>
  <div class="flex min-h-[calc(100vh-10rem)] items-center justify-center p-4">
    <div
      class="w-full max-w-lg rounded-2xl border border-surface-200 bg-surface-0 p-8 text-center shadow-sm dark:border-surface-800 dark:bg-surface-900"
    >
      <!-- Ícono central con halo de acento -->
      <div class="mb-5 flex justify-center">
        <div
          class="flex h-16 w-16 items-center justify-center rounded-2xl border border-primary/20 bg-primary/10 text-primary"
        >
          <Compass :size="32" :stroke-width="1.75" />
        </div>
      </div>

      <!-- Badge de código de estado -->
      <div class="mb-3 flex justify-center">
        <Tag value="Error 404" severity="secondary" rounded />
      </div>

      <!-- Título y descripción -->
      <h1
        class="text-2xl font-semibold tracking-tight text-surface-900 dark:text-surface-0"
      >
        Recurso no encontrado
      </h1>

      <p class="mt-2 text-sm text-surface-600 dark:text-surface-400">
        La vista que intentas abrir no existe, fue movida o el identificador ya
        no está disponible.
      </p>

      <!-- Ruta intentada en formato monospace -->
      <div
        class="mt-5 inline-flex max-w-full items-center rounded-lg border border-surface-200 bg-surface-50 px-3 py-1.5 font-mono text-xs text-surface-600 dark:border-surface-800 dark:bg-surface-950 dark:text-surface-400"
      >
        <span class="truncate">{{ rutaIntentada }}</span>
      </div>

      <Divider class="my-6" />

      <!-- Acciones principales -->
      <div class="flex flex-wrap items-center justify-center gap-2.5">
        <Button
          label="Volver atrás"
          severity="secondary"
          outlined
          size="small"
          @click="volverAtras"
        >
          <ArrowLeft size="1em" />
        </Button>

        <Button as="router-link" to="/" label="Ir al inicio" size="small">
          <Home size="1em" />
        </Button>

        <Button
          as="router-link"
          to="/categorias"
          label="Ver categorías"
          severity="secondary"
          text
          size="small"
        >
          <FolderOpen size="1em" />
        </Button>
      </div>
    </div>
  </div>
</template>
