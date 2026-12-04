<script setup lang="ts">
import AppSidebar from "@/components/layout/AppSidebar.vue";
</script>

<template>
  <div
    class="flex min-h-screen bg-surface-50 dark:bg-surface-950 text-surface-900 dark:text-surface-50"
  >
    <AppSidebar />

    <main class="flex-1 p-6 overflow-y-auto">
      <RouterView />
    </main>
  </div>
</template>
