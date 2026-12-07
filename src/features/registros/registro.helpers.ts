import { FilterService } from "primevue/api";
import type {
  CampoFormulario_Serialize,
  Registro_Serialize,
  ValorSql,
} from "@/bindings";

/** Soporta todos los tipos de ValorSql (incluyendo string[]) más Date para DatePicker */
export type ValorCelda = ValorSql | Date;

export interface RegistroRow {
  id: number;
  categoria_id: number;
  fecha_hora_creacion: string | null;
  fecha_hora_actualizacion: string | null;
  [colKey: string]: unknown;
}

export const FIELD_KEY = (campoId: number) => `campo_${campoId}`;

export const ARRAY_OVERLAPS_FILTER = "array_overlaps";

let customFiltersRegistered = false;

function registerCustomFilters(): void {
  if (customFiltersRegistered) return;
  FilterService.register(
    ARRAY_OVERLAPS_FILTER,
    (value: unknown, filter: unknown): boolean => {
      if (!Array.isArray(filter) || filter.length === 0) return true;
      if (!Array.isArray(value)) return false;
      const set = new Set(value.map((v) => String(v).toLowerCase()));
      return filter.some((f) => set.has(String(f).toLowerCase()));
    },
  );
  customFiltersRegistered = true;
}

registerCustomFilters();

export function parseLocalIsoDate(raw: unknown): Date | null {
  if (raw instanceof Date) return Number.isNaN(raw.getTime()) ? null : raw;
  if (typeof raw !== "string" || !raw.trim()) return null;
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(raw.trim());
  if (!match) return null;
  const [, y, m, d] = match;
  return new Date(Number(y), Number(m) - 1, Number(d));
}

export function formatLocalIsoDate(date: Date): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

export function getCurrentTimeHHMM(): string {
  const now = new Date();
  return `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;
}

function parseCellFromBackend(
  campo: CampoFormulario_Serialize,
  raw: ValorSql | undefined,
): ValorCelda {
  if (raw === null || raw === undefined) {
    return campo.tipo_input === "M" ? [] : null;
  }

  switch (campo.tipo_input) {
    case "D":
      return parseLocalIsoDate(raw);
    case "B":
      if (typeof raw === "boolean") return raw;
      return ["true", "1", "si", "sí"].includes(String(raw).toLowerCase());
    case "M":
      if (Array.isArray(raw)) return raw.map(String);
      if (typeof raw === "string") {
        const trimmed = raw.trim();
        if (!trimmed) return [];
        if (trimmed.startsWith("[")) {
          try {
            const parsed = JSON.parse(trimmed);
            if (Array.isArray(parsed)) return parsed.map(String);
          } catch {
            // Cae al split por comas
          }
        }
        return trimmed
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean);
      }
      return [];
    case "I":
    case "F":
    case "C": {
      const n = Number(raw);
      return Number.isFinite(n) ? n : null;
    }
    default:
      return String(raw);
  }
}

export function registroToRow(
  registro: Registro_Serialize,
  campos: CampoFormulario_Serialize[],
): RegistroRow {
  const row: RegistroRow = {
    id: registro.id,
    categoria_id: registro.categoria_id,
    fecha_hora_creacion: registro.fecha_hora_creacion,
    fecha_hora_actualizacion: registro.fecha_hora_actualizacion,
  };

  for (const campo of campos) {
    row[FIELD_KEY(campo.id)] = parseCellFromBackend(
      campo,
      registro.json_values[campo.nombre_campo],
    );
  }

  return row;
}

export function createDraftRow(
  categoriaId: number,
  campos: CampoFormulario_Serialize[],
): RegistroRow {
  const row: RegistroRow = {
    id: -1,
    categoria_id: categoriaId,
    fecha_hora_creacion: null,
    fecha_hora_actualizacion: null,
  };

  for (const campo of campos) {
    const key = FIELD_KEY(campo.id);
    if (campo.tipo_input === "D" && campo.auto_date) {
      row[key] = new Date();
    } else if (campo.tipo_input === "H" && campo.auto_time) {
      row[key] = getCurrentTimeHHMM();
    } else if (campo.tipo_input === "B") {
      row[key] = campo.valor_defecto
        ? ["true", "1", "si", "sí"].includes(campo.valor_defecto.toLowerCase())
        : false;
    } else if (campo.valor_defecto) {
      row[key] = parseCellFromBackend(campo, campo.valor_defecto);
    } else {
      row[key] = campo.tipo_input === "M" ? [] : null;
    }
  }

  return row;
}

export function rowToJsonValues(
  row: RegistroRow,
  campos: CampoFormulario_Serialize[],
): Record<string, ValorSql> {
  const json: Record<string, ValorSql> = {};

  for (const campo of campos) {
    const val = row[FIELD_KEY(campo.id)];

    if (val === null || val === undefined || val === "") {
      json[campo.nombre_campo] = null;
      continue;
    }

    switch (campo.tipo_input) {
      case "D":
        json[campo.nombre_campo] =
          val instanceof Date ? formatLocalIsoDate(val) : String(val);
        break;
      case "I":
        json[campo.nombre_campo] = Math.trunc(Number(val));
        break;
      case "F":
      case "C":
        json[campo.nombre_campo] = Number(val);
        break;
      case "B":
        json[campo.nombre_campo] = Boolean(val);
        break;
      case "M": {
        const list = Array.isArray(val) ? val.map(String) : [];
        json[campo.nombre_campo] = list.length > 0 ? list : null;
        break;
      }
      default:
        json[campo.nombre_campo] = String(val).trim() || null;
    }
  }

  return json;
}

/** Validación ligera de UX antes de invocar a Rust */
export function validarFilaRegistro(
  row: RegistroRow,
  campos: CampoFormulario_Serialize[],
): string[] {
  const errores: string[] = [];

  for (const campo of campos) {
    const val = row[FIELD_KEY(campo.id)];
    const vacio =
      val === null ||
      val === undefined ||
      (typeof val === "string" && val.trim() === "") ||
      (Array.isArray(val) && val.length === 0);

    if (campo.es_obligatorio && vacio) {
      errores.push(`"${campo.nombre_campo}" es obligatorio.`);
      continue;
    }

    if (!vacio && campo.tipo_input === "T" && campo.regexp_formato) {
      try {
        const re = new RegExp(campo.regexp_formato);
        if (!re.test(String(val))) {
          errores.push(
            `"${campo.nombre_campo}" no cumple el formato (${campo.regexp_formato}).`,
          );
        }
      } catch {
        // Ignora regex mal formada
      }
    }
  }

  return errores;
}

export function formatValorCelda(
  campo: CampoFormulario_Serialize,
  val: unknown,
): string {
  if (val === null || val === undefined || val === "") return "";

  switch (campo.tipo_input) {
    case "B":
      return val ? "Sí" : "No";
    case "D":
      return val instanceof Date ? formatLocalIsoDate(val) : String(val);
    case "M":
      return Array.isArray(val) ? val.join(", ") : String(val);
    case "C": {
      const n = Number(val);
      if (!Number.isFinite(n)) return String(val);
      try {
        return new Intl.NumberFormat("es-PE", {
          style: "currency",
          currency: campo.currency || "PEN",
        }).format(n);
      } catch {
        return `${campo.currency ?? ""} ${n.toFixed(2)}`.trim();
      }
    }
    case "I":
    case "F": {
      const n = Number(val);
      if (!Number.isFinite(n)) return String(val);
      return campo.unidades ? `${n} ${campo.unidades}` : String(n);
    }
    default:
      return String(val);
  }
}

export function formatearRegistrosParaCopiar(
  rows: RegistroRow[],
  campos: CampoFormulario_Serialize[],
  registrarFechas: boolean,
): string {
  const headers = [
    "ID",
    ...campos.map((c) => c.nombre_campo),
    ...(registrarFechas ? ["Creado", "Actualizado"] : []),
  ];

  const lines = rows.map((row) => {
    const cols = [
      String(row.id),
      ...campos.map((c) =>
        formatValorCelda(c, row[FIELD_KEY(c.id)]).replace(/\t|\r?\n/g, " "),
      ),
      ...(registrarFechas
        ? [row.fecha_hora_creacion ?? "", row.fecha_hora_actualizacion ?? ""]
        : []),
    ];
    return cols.join("\t");
  });

  return [headers.join("\t"), ...lines].join("\n");
}
