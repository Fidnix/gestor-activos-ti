import { z } from "zod";
import type {
  ActualizarTipoRelacionInput,
  Cardinalidad,
  CrearTipoRelacionInput,
  TipoRelacion,
} from "@/bindings";

export const CARDINALIDAD_OPTIONS: {
  value: Cardinalidad;
  label: string;
  descripcion: string;
}[] = [
  {
    value: "1:1",
    label: "1:1 — Uno a uno",
    descripcion: "Cada origen se vincula con un único destino y viceversa.",
  },
  {
    value: "1:N",
    label: "1:N — Uno a muchos",
    descripcion:
      "Un origen puede tener varios destinos; cada destino solo un origen.",
  },
  {
    value: "N:1",
    label: "N:1 — Muchos a uno",
    descripcion: "Varios orígenes pueden apuntar al mismo destino.",
  },
  {
    value: "N:M",
    label: "N:M — Muchos a muchos",
    descripcion: "Sin restricción de unicidad en ninguno de los lados.",
  },
];

export const CARDINALIDAD_SEVERITY: Record<
  Cardinalidad,
  "info" | "success" | "warn" | "secondary"
> = {
  "1:1": "warn",
  "1:N": "info",
  "N:1": "success",
  "N:M": "secondary",
};

export const TipoRelacionFormSchema = z.object({
  nombre: z
    .string()
    .trim()
    .min(1, "Es obligatorio")
    .describe("Nombre de la relación"),
  categoria_origen_id: z
    .number()
    .int()
    .positive()
    .nullable()
    .refine((v) => v !== null, "Selecciona la categoría de origen")
    .describe("Categoría origen"),
  categoria_destino_id: z
    .number()
    .int()
    .positive()
    .nullable()
    .refine((v) => v !== null, "Selecciona la categoría de destino")
    .describe("Categoría destino"),
  cardinalidad: z.enum(["1:1", "1:N", "N:1", "N:M"]).describe("Cardinalidad"),
  guardar_historial: z.boolean().describe("Guardar historial"),
});

export type TipoRelacionFormType = z.input<typeof TipoRelacionFormSchema>;

export const createEmptyTipoRelacion = (): TipoRelacionFormType => ({
  nombre: "",
  categoria_origen_id: null,
  categoria_destino_id: null,
  cardinalidad: "N:1",
  guardar_historial: true,
});

export function tipoRelacionFromBackend(
  data: TipoRelacion,
): TipoRelacionFormType {
  return {
    nombre: data.nombre,
    categoria_origen_id: data.categoria_origen_id,
    categoria_destino_id: data.categoria_destino_id,
    cardinalidad: data.cardinalidad,
    guardar_historial: data.guardar_historial,
  };
}

export function tipoRelacionToCreateBackend(
  v: TipoRelacionFormType,
): CrearTipoRelacionInput {
  return {
    nombre: v.nombre.trim(),
    categoria_origen_id: v.categoria_origen_id!,
    categoria_destino_id: v.categoria_destino_id!,
    cardinalidad: v.cardinalidad,
    guardar_historial: v.guardar_historial,
  };
}

export function tipoRelacionToUpdateBackend(
  id: number,
  v: TipoRelacionFormType,
): ActualizarTipoRelacionInput {
  return {
    id,
    nombre: v.nombre.trim(),
    cardinalidad: v.cardinalidad,
    guardar_historial: v.guardar_historial,
  };
}
