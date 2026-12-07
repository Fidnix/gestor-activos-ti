<script setup lang="ts">
import { useDarkMode } from "@/composables/useDakMode";
import { useCategorias } from "@/features/categoria/useCategoria";
import { Moon, Sun } from "@lucide/vue";
import {
  ScrollArea,
  ScrollAreaContent,
  ScrollAreaHandle,
  ScrollAreaScrollbar,
} from "primevue";
import { onMounted, ref } from "vue";
import { useRoute } from "vue-router";

const categoriasOpen = ref(true);
const route = useRoute();
const { categorias, cargarCategorias } = useCategorias();
const { isDark, toggleDarkMode } = useDarkMode();

const isCategoriasActive = () => route.path === "/categorias";
const isRegistroActive = (id: number) =>
  route.path === `/categorias/${id}/registros`;

onMounted(() => cargarCategorias());
</script>

<template>
  <aside
    class="w-64 shrink-0 h-screen flex flex-col border-r border-surface-200 dark:border-surface-800 bg-surface-0 dark:bg-surface-900 select-none"
  >
    <!-- Cabecera -->
    <div
      class="h-14 px-4 flex items-center border-b border-surface-200 dark:border-surface-800"
    >
      <span
        class="font-bold text-base tracking-tight text-surface-900 dark:text-surface-0"
      >
        Gestor de Inventario
      </span>
    </div>

    <!-- Navegación -->
    <nav class="flex-1 overflow-y-auto px-3 py-3 flex flex-col gap-1">
      <!-- Dashboard -->
      <RouterLink
        to="/"
        class="flex items-center gap-3 px-3 py-2 rounded-lg text-sm font-medium transition-colors"
        :class="
          route.path === '/'
            ? 'bg-primary-50 text-primary-700 dark:bg-primary-950/50 dark:text-primary-300'
            : 'text-surface-700 dark:text-surface-300 hover:bg-surface-100 dark:hover:bg-surface-800'
        "
      >
        <i class="pi pi-home text-sm" />
        <span>Dashboard</span>
      </RouterLink>

      <!-- Categorías (enlace + desplegable independiente) -->
      <div class="flex flex-col gap-1">
        <div
          class="flex items-center justify-between rounded-lg transition-colors"
          :class="
            isCategoriasActive()
              ? 'bg-primary-50 text-primary-700 dark:bg-primary-950/50 dark:text-primary-300'
              : 'text-surface-700 dark:text-surface-300 hover:bg-surface-100 dark:hover:bg-surface-800'
          "
        >
          <RouterLink
            to="/categorias"
            class="flex items-center gap-3 px-3 py-2 flex-1 text-sm font-medium"
          >
            <i class="pi pi-folder text-sm" />
            <span>Categorías</span>
          </RouterLink>

          <button
            type="button"
            aria-label="Desplegar categorías"
            class="p-2 mr-1 rounded-md hover:bg-surface-200/70 dark:hover:bg-surface-700 cursor-pointer flex items-center justify-center"
            @click="categoriasOpen = !categoriasOpen"
          >
            <i
              class="pi pi-chevron-right text-xs transition-transform duration-200"
              :class="{ 'rotate-90': categoriasOpen }"
            />
          </button>
        </div>

        <!-- Sublista de Categorías -->
        <ScrollArea
          v-show="categoriasOpen"
          class="overflow-scroll shrink-0 flex-1 min-h-32"
          variant="hover"
        >
          <ScrollAreaViewport class="h-full w-full">
            <ScrollAreaContent>
              <RouterLink
                v-for="cat in categorias"
                :key="cat.id"
                :to="`/categorias/${cat.id}/registros`"
                class="flex items-center gap-2.5 px-3 py-1.5 rounded-lg text-sm transition-colors"
                :class="
                  isRegistroActive(cat.id)
                    ? 'bg-primary-50 text-primary-700 font-medium dark:bg-primary-950/50 dark:text-primary-300'
                    : 'text-surface-600 dark:text-surface-400 hover:bg-surface-100 dark:hover:bg-surface-800 hover:text-surface-900 dark:hover:text-surface-100'
                "
              >
                <i
                  class="text-xs shrink-0"
                  :class="cat.tipo === 'P' ? 'pi pi-users' : 'pi pi-box'"
                />
                <span class="truncate">{{ cat.nombre }}</span>
              </RouterLink>
            </ScrollAreaContent>
          </ScrollAreaViewport>
          <ScrollAreaScrollbar orientation="vertical">
            <ScrollAreaHandle />
          </ScrollAreaScrollbar>
        </ScrollArea>
      </div>

      <div class="my-1.5 border-t border-surface-200 dark:border-surface-800" />

      <!-- Generar documentos -->
      <RouterLink
        to="/formatos"
        class="flex items-center gap-3 px-3 py-2 rounded-lg text-sm font-medium transition-colors"
        :class="
          route.path.startsWith('/formatos')
            ? 'bg-primary-50 text-primary-700 dark:bg-primary-950/50 dark:text-primary-300'
            : 'text-surface-700 dark:text-surface-300 hover:bg-surface-100 dark:hover:bg-surface-800'
        "
      >
        <i class="pi pi-file-export text-sm" />
        <span>Generar documentos</span>
      </RouterLink>

      <!-- Historial -->
      <RouterLink
        to="/historial"
        class="flex items-center gap-3 px-3 py-2 rounded-lg text-sm font-medium transition-colors"
        :class="
          route.path.startsWith('/historial')
            ? 'bg-primary-50 text-primary-700 dark:bg-primary-950/50 dark:text-primary-300'
            : 'text-surface-700 dark:text-surface-300 hover:bg-surface-100 dark:hover:bg-surface-800'
        "
      >
        <i class="pi pi-history text-sm" />
        <span>Historial</span>
      </RouterLink>

      <Button
        type="button"
        severity="secondary"
        text
        rounded
        size="small"
        :aria-label="isDark ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'"
        v-tooltip.bottom="isDark ? 'Modo claro' : 'Modo oscuro'"
        class="px-3 flex gap-2 items-center hover:bg-surface-100 dark:hover:bg-surface-800 rounded-lg py-2"
        @click="toggleDarkMode()"
      >
        <Sun v-if="isDark" class="text-amber-400" size="1em" />
        <Moon v-else size="1em" />
        <span
          class="text-sm font-medium text-surface-700 dark:text-surface-300 transition-colors"
          >Toggle Dark Mode</span
        >
      </Button>
    </nav>
  </aside>
</template>
