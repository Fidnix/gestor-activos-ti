<script setup lang="ts">
import { Folder, icons, Search } from "@lucide/vue";
import type { Component } from "vue";
import { computed, ref, watch } from "vue";

import { toPascalCase } from "@/lib/utils";
import Button from "primevue/button";
import IconField from "primevue/iconfield";
import InputIcon from "primevue/inputicon";
import InputText from "primevue/inputtext";
import Popover from "primevue/popover";

const props = withDefaults(
  defineProps<{
    modelValue?: string;
    disabled?: boolean;
    defaultIcon?: string;
  }>(),
  {
    modelValue: "",
    disabled: false,
    defaultIcon: "SmilePlus",
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
}>();

const op = ref();
const search = ref("");
const limit = ref(60);

// Filtramos solo los componentes de íconos válidos de Lucide
// const excludedKeys = new Set(["icons", "createLucideIcon", "default", "Icon"]);
// const allIconNames = Object.keys(LucideIcons).filter((key) => {
//   if (
//     excludedKeys.has(key) ||
//     key.endsWith("Icon") ||
//     key.startsWith("Lucide")
//   ) {
//     return false;
//   }
//   const item = (LucideIcons as Record<string, unknown>)[key];
//   return (
//     typeof item === "function" || (typeof item === "object" && item !== null)
//   );
// });
const iconMap = icons as Record<string, Component>;

const filteredIcons = computed(() => {
  const query = search.value.trim().toLowerCase();
  if (!query) return Object.keys(iconMap);
  return Object.keys(iconMap).filter((name) =>
    name.toLowerCase().includes(query),
  );
});

const visibleIcons = computed(() => filteredIcons.value.slice(0, limit.value));

watch(search, () => {
  limit.value = 60;
});

function getIconComponent(name: string): Component | null {
  if (!name) return null;
  // return ((LucideIcons as Record<string, unknown>)[name] as Component) || null;
  return iconMap[toPascalCase(name)] ?? Folder;
}

function togglePopover(event: Event) {
  op.value.toggle(event);
}

function selectIcon(name: string) {
  emit("update:modelValue", name);
  op.value.hide();
}

function clearSelection() {
  emit("update:modelValue", "");
  op.value.hide();
}

function loadMore() {
  limit.value += 60;
}
</script>

<template>
  <div class="inline-block">
    <!-- Botón disparador (solo muestra el ícono) -->
    <Button
      type="button"
      severity="secondary"
      outlined
      @click="togglePopover"
      :aria-label="modelValue || 'Seleccionar ícono'"
      v-tooltip.top="modelValue || 'Seleccionar ícono'"
      class="h-10! w-10! p-0!"
      :disabled="disabled"
    >
      <component
        :is="getIconComponent(modelValue)"
        v-if="modelValue && getIconComponent(modelValue)"
        class="h-5 w-5 text-primary"
      />
      <component
        :is="getIconComponent(defaultIcon)"
        v-else
        class="h-5 w-5 text-surface-400"
      />
    </Button>

    <!-- Popover de PrimeVue -->
    <Popover ref="op" class="w-72">
      <div class="flex flex-col gap-2.5">
        <!-- Buscador con PrimeVue IconField + InputText -->
        <IconField>
          <InputIcon>
            <Search class="h-4 w-4" />
          </InputIcon>
          <InputText
            v-model="search"
            placeholder="Buscar ícono..."
            size="small"
            class="w-full"
            autofocus
          />
        </IconField>

        <!-- Grilla de íconos -->
        <div class="grid max-h-60 grid-cols-6 gap-1 overflow-y-auto pr-1">
          <Button
            v-for="name in visibleIcons"
            :key="name"
            type="button"
            :severity="modelValue === name ? 'primary' : 'secondary'"
            :text="modelValue !== name"
            :outlined="modelValue === name"
            @click="selectIcon(name)"
            v-tooltip.top="name"
            class="h-9! w-9! p-0!"
          >
            <component :is="getIconComponent(name)" class="h-4 w-4" />
          </Button>
        </div>

        <!-- Sin resultados -->
        <p
          v-if="filteredIcons.length === 0"
          class="py-4 text-center text-xs text-surface-400"
        >
          No se encontraron íconos para "{{ search }}"
        </p>

        <!-- Acciones inferiores: Cargar más / Limpiar -->
        <div class="flex items-center gap-1.5 pt-1">
          <Button
            v-if="visibleIcons.length < filteredIcons.length"
            type="button"
            severity="secondary"
            size="small"
            @click="loadMore"
            :label="`Cargar más (${filteredIcons.length - visibleIcons.length})`"
            class="w-full text-xs!"
          />
          <Button
            v-if="modelValue"
            type="button"
            severity="danger"
            text
            size="small"
            label="Quitar"
            @click="clearSelection"
            class="text-xs!"
          />
        </div>
      </div>
    </Popover>
  </div>
</template>
