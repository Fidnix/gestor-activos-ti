<script setup lang="ts">
import { computed } from "vue";
import { useRoute } from "vue-router";
import Breadcrumb from "primevue/breadcrumb";

interface CrumbItem {
  label: string;
  route?: string;
}

const route = useRoute();
const home = { icon: "pi pi-home", route: "/" };

const crumbs = computed<CrumbItem[]>(() =>
  route.matched
    .flatMap((m, idx) => {
      const isLast = idx === route.matched.length - 1;
      const meta = m.meta as { title?: string; dynamicTitle?: string };
      const label = isLast ? (meta.dynamicTitle ?? meta.title) : meta.title;

      return label ? (isLast ? { label } : { label, route: m.path }) : [];
    })
    .filter((item): item is CrumbItem => item !== null),
);

const currentTitle = computed(
  () => crumbs.value[crumbs.value.length - 1]?.label,
);
</script>

<template>
  <header v-if="crumbs.length > 0" class="mb-6">
    <Breadcrumb
      :home="home"
      :model="crumbs"
      class="mb-2 p-0! bg-transparent! text-sm"
    >
      <template #item="{ item, props }">
        <RouterLink
          v-if="item.route"
          v-slot="{ href, navigate }"
          :to="item.route"
          custom
        >
          <a
            :href="href"
            v-bind="props.action"
            class="text-surface-500 hover:text-surface-900 dark:text-surface-400 dark:hover:text-surface-0 transition-colors"
            @click="navigate"
          >
            <span v-if="item.icon" :class="item.icon" />
            <span v-if="item.label">{{ item.label }}</span>
          </a>
        </RouterLink>
        <span v-else class="font-medium text-surface-900 dark:text-surface-0">
          {{ item.label }}
        </span>
      </template>

      <template #separator>
        <i class="pi pi-angle-right text-xs text-surface-400" />
      </template>
    </Breadcrumb>

    <h1
      v-if="currentTitle"
      class="text-2xl font-semibold tracking-tight text-surface-900 dark:text-surface-0 m-0"
    >
      {{ currentTitle }}
    </h1>
  </header>
</template>
