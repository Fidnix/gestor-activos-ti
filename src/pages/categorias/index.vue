<script setup lang="ts">
import DataTable from "primevue/datatable";
import Column from "primevue/column";
import { Categoria } from "@/bindings.ts";
import CategoryIcon from "@/components/layout/CategoryIcon.vue";

const datos: Categoria[] = [
  {
    id: 1,
    icono: "folder",
    nombre: "Carpetas",
    tipo: "C",
    registrar_fechas: false,
  },
];
</script>

<template>
  <div class="w-full">
    <DataTable :value="datos" tableStyle="min-width: 50rem">
      <Column field="id" header="ID" />
      <Column field="icono" header="Icono">
        <template #body="{ data: { icono } }">
          <CategoryIcon :name="icono" />
        </template>
      </Column>
      <Column field="nombre" header="Nombre" />
      <Column field="tipo" header="Tipo" />
      <Column field="registrar_fechas" header="Registra fechas" />
    </DataTable>
  </div>
</template>
