<script setup lang="ts">
import { computed } from "vue";
import { Box, Users } from "@lucide/vue";
import { Chip } from "primevue";
import type { TipoCategoria } from "@/bindings";

const props = defineProps<{
  tipo: TipoCategoria;
}>();

const config = computed(() =>
  props.tipo === "P"
    ? {
        label: "Participantes",
        icon: Users,
        classes:
          "bg-blue-50! dark:bg-blue-950! text-blue-700! dark:text-blue-300!",
      }
    : {
        label: "Componentes",
        icon: Box,
        classes:
          "bg-amber-50! dark:bg-amber-950! text-amber-700! dark:text-amber-300!",
      },
);
</script>

<template>
  <Chip :label="config.label" :class="config.classes">
    <template #icon>
      <component :is="config.icon" size="1em" />
    </template>
  </Chip>
</template>
