<script setup lang="ts">
import { computed } from "vue";
import { CATEGORY_ICONS } from "@/lib/category-icons";

const props = defineProps<{
  name?: string;
}>();

const iconClass = computed(() =>
  props.name && CATEGORY_ICONS[props.name]
    ? CATEGORY_ICONS[props.name].icon
    : "pi pi-folder",
);
</script>

<template>
  <i :class="iconClass" aria-hidden="true" />
</template>
