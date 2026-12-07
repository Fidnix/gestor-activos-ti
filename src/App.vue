<script setup lang="ts">
import AppSidebar from "@/components/layout/AppSidebar.vue";
import AppHeader from "@/components/layout/AppHeader.vue";
import { ConfirmDialog, Toast } from "primevue";
</script>

<template>
  <div
    class="flex h-screen overflow-hidden bg-surface-50 dark:bg-surface-950 text-surface-900 dark:text-surface-50"
  >
    <AppSidebar class="shrink-0" />

    <main class="flex-1 flex flex-col min-w-0 overflow-hidden">
      <div class="shrink-0 px-6 pt-6">
        <AppHeader />
      </div>
      <div class="flex-1 overflow-y-auto px-6 pb-6">
        <RouterView />
      </div>
    </main>
  </div>

  <Toast />
  <ConfirmDialog />
</template>
