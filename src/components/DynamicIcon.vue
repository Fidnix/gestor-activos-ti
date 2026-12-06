<script setup lang="ts">
import { computed, type Component } from "vue";
import { Folder, icons } from "@lucide/vue";
import { toPascalCase } from "@/lib/utils";

export type PrimeSize = "small" | "normal" | "large";

const PRIME_SIZE_MAP: Record<PrimeSize, string> = {
  small: "0.875rem",
  normal: "1rem",
  large: "1.25rem",
};

const props = withDefaults(
  defineProps<{
    name?: string | null;
    size?: PrimeSize | number | string;
  }>(),
  {
    size: "1em",
  },
);

const iconMap = icons as Record<string, Component>;

const iconComponent = computed(() => {
  if (!props.name) return Folder;
  return iconMap[toPascalCase(props.name)] ?? Folder;
});

const resolvedSize = computed(() => {
  if (typeof props.size === "string" && props.size in PRIME_SIZE_MAP) {
    return PRIME_SIZE_MAP[props.size as PrimeSize];
  }
  return props.size;
});
</script>

<template>
  <component
    :is="iconComponent"
    :size="resolvedSize"
    class="shrink-0"
    aria-hidden="true"
  />
</template>
