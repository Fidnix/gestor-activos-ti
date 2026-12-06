import type { z } from "zod";

export interface FormErrorItem {
  path: string;
  label: string;
  message: string;
}

function unwrapSchema(schema: any): any {
  let current = schema;
  while (current) {
    if (current._def?.schema) {
      current = current._def.schema; // Zod v3 ZodEffects (.refine / .superRefine)
    } else if (typeof current.unwrap === "function") {
      current = current.unwrap(); // Optional / Nullable
    } else if (current._def?.innerType) {
      current = current._def.innerType; // Default / Catch
    } else {
      break;
    }
  }
  return current;
}

function resolvePathLabel(rootSchema: z.ZodTypeAny, rawPath: string): string {
  if (!rawPath) return "Formulario";

  const segments = rawPath
    .replace(/\[(\d+)\]/g, ".$1")
    .split(".")
    .filter(Boolean);

  let current: any = rootSchema;
  const labels: string[] = [];

  for (const seg of segments) {
    const unwrapped = unwrapSchema(current);

    if (/^\d+$/.test(seg)) {
      const idx = Number(seg) + 1;
      if (labels.length > 0) {
        labels[labels.length - 1] = `${labels[labels.length - 1]} #${idx}`;
      }
      current = unwrapped?.element ?? unwrapped?._def?.type;
      continue;
    }

    const next = unwrapped?.shape?.[seg];
    if (next) {
      labels.push(next.description ?? seg);
      current = next;
    } else {
      labels.push(seg);
      current = null;
    }
  }

  return labels.join(" → ") || rawPath;
}

export function formatFormErrors(
  errors: Record<string, string | undefined>,
  schema: z.ZodTypeAny,
): FormErrorItem[] {
  return Object.entries(errors)
    .filter((entry): entry is [string, string] => Boolean(entry[1]))
    .map(([path, message]) => ({
      path,
      label: resolvePathLabel(schema, path),
      message,
    }));
}
