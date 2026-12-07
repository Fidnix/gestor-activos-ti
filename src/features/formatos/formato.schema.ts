import { z } from "zod";
import type {
  ActualizarFormatoInput_Deserialize,
  CrearFormatoInput_Deserialize,
  EtiquetaMapeo_Deserialize,
  FormatoExportacion_Serialize,
  ParametroMapeo_Deserialize,
  TipoFormato,
} from "@/bindings";

export const TIPO_FORMATO_OPTIONS: { value: TipoFormato; label: string }[] = [
  { value: "docx", label: "Word (.docx)" },
  { value: "xlsx", label: "Excel (.xlsx)" },
  { value: "csv", label: "CSV (.csv)" },
  { value: "json", label: "JSON (.json)" },
];

export const TIPO_PARAMETRO_OPTIONS = [
  { value: "Select" as const, label: "Selección (Registro)" },
  { value: "Date" as const, label: "Fecha" },
  { value: "Text" as const, label: "Texto" },
];

export const requierePlantilla = (tipo: TipoFormato): boolean =>
  tipo === "docx" || tipo === "xlsx";

export const toViewName = (nombre: string): string =>
  "v_" +
  nombre
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_|_$/g, "");

// --- Esquemas Zod con .describe() ---

export const ParametroMapeoFormSchema = z.discriminatedUnion("tipo_input", [
  z.object({
    _key: z.string(),
    tipo_input: z.literal("Select"),
    token: z
      .string()
      .trim()
      .min(1, "El token es obligatorio")
      .regex(/^\$[a-zA-Z0-9_]+$/, "Debe iniciar con $ (ej. $id)")
      .describe("Token"),
    categoria_id: z
      .number()
      .int()
      .positive("Selecciona una categoría")
      .describe("Categoría"),
  }),
  z.object({
    _key: z.string(),
    tipo_input: z.literal("Date"),
    token: z
      .string()
      .trim()
      .min(1, "El token es obligatorio")
      .regex(/^\$[a-zA-Z0-9_]+$/, "Debe iniciar con $ (ej. $fecha)")
      .describe("Token"),
    default_now: z.boolean().describe("Fecha actual por defecto"),
  }),
  z.object({
    _key: z.string(),
    tipo_input: z.literal("Text"),
    token: z
      .string()
      .trim()
      .min(1, "El token es obligatorio")
      .regex(/^\$[a-zA-Z0-9_]+$/, "Debe iniciar con $ (ej. $codigo)")
      .describe("Token"),
    default_value: z.string().nullable().describe("Valor por defecto"),
  }),
]);

export const EtiquetaMapeoFormSchema = z.object({
  _key: z.string(),
  token: z
    .string()
    .trim()
    .min(1, "La columna SQL es obligatoria")
    .describe("Columna SQL"),
  tag: z
    .string()
    .trim()
    .min(1, "La etiqueta de salida es obligatoria")
    .describe("Etiqueta"),
  es_lista: z.boolean().describe("Repetir / Lista"),
});

export const FormatoFormSchema = z
  .object({
    nombre: z
      .string()
      .trim()
      .min(1, "Es obligatorio")
      .describe("Nombre del formato"),
    tipo_formato: z
      .enum(["docx", "xlsx", "csv", "json"])
      .describe("Tipo de formato"),
    nombre_formato: z
      .string()
      .trim()
      .min(1, "Es obligatorio")
      .describe("Patrón de nombre de archivo"),
    ruta_archivo: z.string().nullable().describe("Archivo preformateado"),
    consulta_sql: z
      .string()
      .trim()
      .min(1, "Es obligatoria")
      .refine(
        (sql) => /^(select|with)\b/i.test(sql.trim()),
        "La consulta debe iniciar con SELECT o WITH",
      )
      .describe("Consulta SQL"),
    generar_multiples_archivos: z
      .boolean()
      .describe("Generar múltiples archivos"),
    mapeo_parametros: z
      .array(ParametroMapeoFormSchema)
      .describe("Parámetros del SQL"),
    mapeo_etiquetas: z
      .array(EtiquetaMapeoFormSchema)
      .describe("Salidas mapeadas"),
  })
  .superRefine((val, ctx) => {
    if (requierePlantilla(val.tipo_formato)) {
      const ruta = val.ruta_archivo?.trim() ?? "";
      if (!ruta) {
        ctx.addIssue({
          code: "custom",
          path: ["ruta_archivo"],
          message: `Debes seleccionar una plantilla .${val.tipo_formato}`,
        });
      } else if (!ruta.toLowerCase().endsWith(`.${val.tipo_formato}`)) {
        ctx.addIssue({
          code: "custom",
          path: ["ruta_archivo"],
          message: `El archivo seleccionado debe tener extensión .${val.tipo_formato}`,
        });
      }
    }

    const tokensParam = new Set<string>();
    val.mapeo_parametros.forEach((p, idx) => {
      const norm = p.token.trim().toLowerCase();
      if (norm && tokensParam.has(norm)) {
        ctx.addIssue({
          code: "custom",
          path: ["mapeo_parametros", idx, "token"],
          message: `El parámetro "${p.token.trim()}" está duplicado`,
        });
      }
      tokensParam.add(norm);
    });

    const tagsSalida = new Set<string>();
    val.mapeo_etiquetas.forEach((e, idx) => {
      const norm = e.tag.trim().toLowerCase();
      if (norm && tagsSalida.has(norm)) {
        ctx.addIssue({
          code: "custom",
          path: ["mapeo_etiquetas", idx, "tag"],
          message: `La etiqueta "${e.tag.trim()}" está duplicada`,
        });
      }
      tagsSalida.add(norm);
    });
  });

export type ParametroMapeoForm = z.infer<typeof ParametroMapeoFormSchema>;
export type EtiquetaMapeoForm = z.infer<typeof EtiquetaMapeoFormSchema>;
export type FormatoFormType = z.infer<typeof FormatoFormSchema>;

// --- Fábricas vacías ---

export const createEmptyFormato = (): FormatoFormType => ({
  nombre: "",
  tipo_formato: "docx",
  nombre_formato: "",
  ruta_archivo: null,
  consulta_sql: "",
  generar_multiples_archivos: false,
  mapeo_parametros: [],
  mapeo_etiquetas: [],
});

// --- Mappers Backend <-> Formulario ---

export function formatoFromBackend(
  data: FormatoExportacion_Serialize,
): FormatoFormType {
  return {
    nombre: data.nombre,
    tipo_formato: data.tipo_formato,
    nombre_formato: data.nombre_formato,
    ruta_archivo: data.ruta_archivo ?? null,
    consulta_sql: data.consulta_sql,
    generar_multiples_archivos: data.generar_multiples_archivos,
    mapeo_parametros: data.mapeo_parametros.map((p): ParametroMapeoForm => {
      if (p.tipo_input === "Select") {
        return {
          _key: crypto.randomUUID(),
          tipo_input: "Select",
          token: p.token,
          categoria_id: p.categoria_id,
        };
      }
      if (p.tipo_input === "Date") {
        return {
          _key: crypto.randomUUID(),
          tipo_input: "Date",
          token: p.token,
          default_now: p.default_now,
        };
      }
      return {
        _key: crypto.randomUUID(),
        tipo_input: "Text",
        token: p.token,
        default_value: p.default_value ?? null,
      };
    }),
    mapeo_etiquetas: data.mapeo_etiquetas.map((e) => ({
      _key: crypto.randomUUID(),
      token: e.token,
      tag: e.tag,
      es_lista: e.es_lista,
    })),
  };
}

function mapParametrosToBackend(
  items: ParametroMapeoForm[],
): ParametroMapeo_Deserialize[] {
  return items.map((p) => {
    const token = p.token.trim();
    if (p.tipo_input === "Select") {
      return { tipo_input: "Select", token, categoria_id: p.categoria_id };
    }
    if (p.tipo_input === "Date") {
      return { tipo_input: "Date", token, default_now: p.default_now };
    }
    return {
      tipo_input: "Text",
      token,
      default_value: p.default_value?.trim() || null,
    };
  });
}

function mapEtiquetasToBackend(
  items: EtiquetaMapeoForm[],
  tipoFormato: TipoFormato,
  generarMultiples: boolean,
): EtiquetaMapeo_Deserialize[] {
  return items.map((e) => ({
    token: e.token.trim(),
    tag: e.tag.trim(),
    es_lista:
      tipoFormato === "csv" || generarMultiples ? false : Boolean(e.es_lista),
  }));
}

export function formatoToCreateBackend(
  v: FormatoFormType,
): CrearFormatoInput_Deserialize {
  return {
    nombre: v.nombre.trim(),
    tipo_formato: v.tipo_formato,
    nombre_formato: v.nombre_formato.trim(),
    ruta_archivo: requierePlantilla(v.tipo_formato)
      ? v.ruta_archivo?.trim() || null
      : null,
    consulta_sql: v.consulta_sql.trim(),
    generar_multiples_archivos: v.generar_multiples_archivos,
    mapeo_parametros: mapParametrosToBackend(v.mapeo_parametros),
    mapeo_etiquetas: mapEtiquetasToBackend(
      v.mapeo_etiquetas,
      v.tipo_formato,
      v.generar_multiples_archivos,
    ),
  };
}

export function formatoToUpdateBackend(
  id: number,
  v: FormatoFormType,
): ActualizarFormatoInput_Deserialize {
  return {
    id,
    ...formatoToCreateBackend(v),
  };
}
