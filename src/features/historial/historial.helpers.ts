export interface ColorRelacion {
  /** Color sólido para el marcador y acentos */
  accent: string;
  /** Fondo translúcido para badges/pills (funciona en light y dark) */
  softBg: string;
  /** Borde sutil del mismo tono */
  border: string;
}

const NEUTRAL_COLOR: ColorRelacion = {
  accent: "hsl(215 16% 47%)",
  softBg: "hsla(215, 16%, 47%, 0.14)",
  border: "hsla(215, 16%, 47%, 0.35)",
};

/**
 * Mapea un `tipo_relacion_id` de forma 100 % determinista a un color HSL.
 * Usa el ángulo áureo (137.508°) para maximizar el contraste entre IDs consecutivos.
 */
export function colorPorTipoRelacion(
  tipoRelacionId: number | null,
): ColorRelacion {
  if (tipoRelacionId === null || !Number.isFinite(tipoRelacionId)) {
    return NEUTRAL_COLOR;
  }

  // Mezcla determinista + ángulo áureo para evitar tonos repetidos
  const n = Math.abs(Math.trunc(tipoRelacionId));
  const hue = Math.round((n * 137.508) % 360);

  return {
    accent: `hsl(${hue} 68% 46%)`,
    softBg: `hsla(${hue}, 72%, 50%, 0.14)`,
    border: `hsla(${hue}, 72%, 50%, 0.35)`,
  };
}

export function formatearFechaHora(iso: string | null): string {
  if (!iso) return "En curso";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return iso;

  return new Intl.DateTimeFormat("es-PE", {
    day: "2-digit",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(d);
}

export function calcularDuracion(
  inicioIso: string,
  finIso: string | null,
): string {
  const inicio = new Date(inicioIso).getTime();
  const fin = finIso ? new Date(finIso).getTime() : Date.now();
  if (Number.isNaN(inicio) || Number.isNaN(fin) || fin < inicio) return "";

  const dias = Math.floor((fin - inicio) / (1000 * 60 * 60 * 24));
  if (dias === 0) return "Menos de 1 día";
  if (dias === 1) return "1 día";
  if (dias < 30) return `${dias} días`;

  const meses = Math.floor(dias / 30);
  const restoDias = dias % 30;
  return restoDias > 0
    ? `${meses} mes(es) y ${restoDias} d`
    : `${meses} mes(es)`;
}
