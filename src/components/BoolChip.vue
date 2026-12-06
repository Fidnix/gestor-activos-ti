<script setup lang="ts">
import { computed } from "vue";
import { Check, X } from "@lucide/vue";
import { Chip } from "primevue";

const props = defineProps<{
  value: boolean;
}>();

const config = computed(() =>
  props.value
    ? {
        label: "Sí",
        icon: Check,
        classes:
          "bg-green-50! dark:bg-green-950! text-green-700! dark:text-green-300!",
      }
    : {
        label: "No",
        icon: X,
        classes: "bg-red-50! dark:bg-red-950! text-red-700! dark:text-red-300!",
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
