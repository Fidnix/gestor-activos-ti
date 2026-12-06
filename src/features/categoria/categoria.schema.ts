import type {
  ActualizarCampoFormularioInput_Deserialize,
  ActualizarCategoriaInput_Deserialize,
  CampoFormulario_Serialize,
  Categoria,
  CrearCampoFormularioInput_Deserialize,
  CrearCategoriaInput_Deserialize,
  TipoInput,
} from "@/bindings";
import { z } from "zod";

export const TIPO_INPUT_LABELS: Record<TipoInput, string> = {
  T: "Texto",
  A: "Área de texto",
  I: "Entero",
  F: "Decimal",
  C: "Moneda",
  D: "Fecha",
  H: "Hora",
  S: "Selección única",
  M: "Selección múltiple",
  B: "Booleano",
};

export const TIPO_INPUT_OPTIONS = Object.entries(TIPO_INPUT_LABELS).map(
  ([value, label]) => ({ value: value as TipoInput, label }),
);

export const TIPO_CATEGORIA_OPTIONS = [
  { label: "Participante", value: "P" as const },
  { label: "Componente", value: "C" as const },
];

export const emptyToNull = (raw: string): string | null => {
  const trimmed = raw.trim();
  return trimmed.length > 0 ? trimmed : null;
};

// --- Esquemas Zod con .describe() ---

export const OpcionFormSchema = z.object({
  _key: z.string(),
  id: z.number().nullable(),
  label: z
    .string()
    .trim()
    .min(1, "La etiqueta no puede estar vacía")
    .describe("Etiqueta"),
});

export const CampoFormSchema = z
  .object({
    _key: z.string(),
    id: z.number().nullable(),
    nombre_campo: z
      .string()
      .trim()
      .min(1, "Es obligatorio")
      .describe("Nombre del campo"),
    tipo_input: z
      .enum(["T", "A", "I", "F", "C", "D", "H", "S", "M", "B"])
      .describe("Tipo de dato"),
    es_obligatorio: z.boolean().describe("Campo obligatorio"),
    valor_defecto: z.string().describe("Valor por defecto"),
    help_tool: z.string().describe("Texto de ayuda"),
    descripcion: z.string().describe("Descripción"),
    regexp_formato: z
      .string()
      .refine((val) => {
        if (!val.trim()) return true;
        try {
          new RegExp(val);
          return true;
        } catch {
          return false;
        }
      }, "Expresión regular inválida")
      .describe("Formato RegExp"),
    opciones: z.array(OpcionFormSchema).describe("Opciones"),
    auto_opciones: z.boolean().describe("Opciones automáticas"),
    unidades: z.string().describe("Unidades"),
    currency: z
      .string()
      .trim()
      .refine(
        (val) => val === "" || /^[A-Za-z]{3}$/.test(val),
        "Debe ser un código ISO de 3 letras (ej. PEN, USD)",
      )
      .describe("Moneda"),
    auto_date: z.boolean().describe("Fecha automática"),
    auto_time: z.boolean().describe("Hora automática"),
    orden_tabla: z.number().int().min(0).describe("Orden"),
  })
  .superRefine((val, ctx) => {
    if (val.tipo_input === "S" || val.tipo_input === "M") {
      if (val.opciones.length === 0 && !val.auto_opciones) {
        ctx.addIssue({
          code: "custom",
          path: ["opciones"],
          message: "Agrega al menos una opción",
        });
      }

      const vistos = new Set<string>();
      val.opciones.forEach((op, idx) => {
        const norm = op.label.trim().toLowerCase();
        if (norm && vistos.has(norm)) {
          ctx.addIssue({
            code: "custom",
            path: ["opciones", idx, "label"],
            message: `La opción "${op.label.trim()}" está duplicada`,
          });
        }
        vistos.add(norm);
      });
    }

    if (val.tipo_input === "C" && !val.currency.trim()) {
      ctx.addIssue({
        code: "custom",
        path: ["currency"],
        message: "Es obligatoria para campos de tipo Moneda",
      });
    }
  });

export const CategoriaFormSchema = z
  .object({
    icono: z.string().trim().min(1, "Es obligatorio").describe("Ícono"),
    nombre: z
      .string()
      .trim()
      .min(1, "Es obligatorio")
      .describe("Nombre de la categoría"),
    tipo: z.enum(["P", "C"]).describe("Tipo de categoría"),
    registrar_fechas: z.boolean().describe("Registrar fechas"),
    campos: z
      .array(CampoFormSchema)
      .min(1, "Agrega al menos un campo al formulario")
      .describe("Campos del formulario"),
  })
  .superRefine((val, ctx) => {
    const vistos = new Set<string>();
    val.campos.forEach((campo, idx) => {
      const norm = campo.nombre_campo.trim().toLowerCase();
      if (norm && vistos.has(norm)) {
        ctx.addIssue({
          code: "custom",
          path: ["campos", idx, "nombre_campo"],
          message: `Ya existe otro campo llamado "${campo.nombre_campo.trim()}"`,
        });
      }
      vistos.add(norm);
    });
  });

export type OpcionFormType = z.infer<typeof OpcionFormSchema>;
export type CampoFormType = z.infer<typeof CampoFormSchema>;
export type CategoriaFormType = z.infer<typeof CategoriaFormSchema>;

// --- Fábricas vacías ---

export const createEmptyCategoria = (): CategoriaFormType => ({
  icono: "folder",
  nombre: "",
  tipo: "C",
  registrar_fechas: false,
  campos: [],
});

export const createEmptyCampo = (orden: number): CampoFormType => ({
  _key: crypto.randomUUID(),
  id: null,
  nombre_campo: "",
  tipo_input: "T",
  es_obligatorio: false,
  valor_defecto: "",
  help_tool: "",
  descripcion: "",
  regexp_formato: "",
  opciones: [],
  auto_opciones: false,
  unidades: "",
  currency: "",
  auto_date: false,
  auto_time: false,
  orden_tabla: orden,
});

// --- Mappers Backend <-> Formulario ---

export const campoFromBackend = (
  c: CampoFormulario_Serialize,
): CampoFormType => ({
  _key: crypto.randomUUID(),
  id: c.id,
  nombre_campo: c.nombre_campo,
  tipo_input: c.tipo_input,
  es_obligatorio: c.es_obligatorio,
  valor_defecto: c.valor_defecto ?? "",
  help_tool: c.help_tool ?? "",
  descripcion: c.descripcion ?? "",
  regexp_formato: c.regexp_formato ?? "",
  opciones:
    c.opciones?.map((o) => ({
      _key: crypto.randomUUID(),
      id: o.id,
      label: o.label,
    })) ?? [],
  auto_opciones: c.auto_opciones,
  unidades: c.unidades ?? "",
  currency: c.currency ?? "",
  auto_date: c.auto_date,
  auto_time: c.auto_time,
  orden_tabla: c.orden_tabla,
});

export const categoriaFromBackend = (
  cat: Categoria,
  campos: CampoFormulario_Serialize[],
): CategoriaFormType => ({
  icono: cat.icono,
  nombre: cat.nombre,
  tipo: cat.tipo,
  registrar_fechas: cat.registrar_fechas,
  campos: [...campos]
    .sort((a, b) => a.orden_tabla - b.orden_tabla)
    .map(campoFromBackend),
});

function buildBaseCampoPayload(
  c: CampoFormType,
  index: number,
): CrearCampoFormularioInput_Deserialize {
  const esSelect = c.tipo_input === "S" || c.tipo_input === "M";
  const opcionesLimpias = c.opciones
    .map((o) => ({ id: o.id, label: o.label.trim() }))
    .filter((o) => o.label.length > 0);

  return {
    nombre_campo: c.nombre_campo.trim(),
    tipo_input: c.tipo_input,
    es_obligatorio: c.es_obligatorio,
    valor_defecto: emptyToNull(c.valor_defecto),
    help_tool: emptyToNull(c.help_tool),
    descripcion: emptyToNull(c.descripcion),
    regexp_formato: c.tipo_input === "T" ? emptyToNull(c.regexp_formato) : null,
    opciones: esSelect && opcionesLimpias.length > 0 ? opcionesLimpias : null,
    auto_opciones: esSelect ? c.auto_opciones : false,
    unidades:
      c.tipo_input === "I" || c.tipo_input === "F"
        ? emptyToNull(c.unidades)
        : null,
    currency:
      c.tipo_input === "C" ? emptyToNull(c.currency.toUpperCase()) : null,
    auto_date: c.tipo_input === "D" ? c.auto_date : false,
    auto_time: c.tipo_input === "H" ? c.auto_time : false,
    orden_tabla: index + 1,
  };
}

export const categoriaToCreateBackend = (
  c: CategoriaFormType,
): CrearCategoriaInput_Deserialize => ({
  icono: c.icono.trim(),
  nombre: c.nombre.trim(),
  tipo: c.tipo,
  registrar_fechas: c.registrar_fechas,
  campos: c.campos.map((campo, idx) => buildBaseCampoPayload(campo, idx)),
});

export const categoriaToUpdateBackend = (
  id: number,
  c: CategoriaFormType,
): ActualizarCategoriaInput_Deserialize => ({
  id,
  icono: c.icono.trim(),
  nombre: c.nombre.trim(),
  tipo: c.tipo,
  registrar_fechas: c.registrar_fechas,
  campos: c.campos.map(
    (campo, idx): ActualizarCampoFormularioInput_Deserialize => ({
      id: campo.id,
      ...buildBaseCampoPayload(campo, idx),
    }),
  ),
});
