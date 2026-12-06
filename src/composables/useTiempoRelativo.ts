import { computed, onUnmounted, ref, watch, type Ref } from "vue";

const rtf = new Intl.RelativeTimeFormat(navigator.language || "es", {
  numeric: "auto",
  style: "long",
});

const UNIDADES: { unidad: Intl.RelativeTimeFormatUnit; segundos: number }[] = [
  { unidad: "day", segundos: 86400 },
  { unidad: "hour", segundos: 3600 },
  { unidad: "minute", segundos: 60 },
  { unidad: "second", segundos: 1 },
];

export function useTiempoRelativo(
  fecha: Ref<Date | null>,
  intervaloMs = 10000,
) {
  const ahora = ref(Date.now());
  let timer: ReturnType<typeof setInterval> | null = null;

  const detener = () => {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
  };

  // Reinicia el reloj cada vez que cambia la fecha de última actualización
  watch(
    fecha,
    (nuevaFecha) => {
      detener();
      if (!nuevaFecha) return;
      ahora.value = Date.now();
      timer = setInterval(() => {
        ahora.value = Date.now();
      }, intervaloMs);
    },
    { immediate: true },
  );

  onUnmounted(detener);

  const textoRelativo = computed(() => {
    if (!fecha.value) return "";

    const diffSegundos = Math.floor(
      (fecha.value.getTime() - ahora.value) / 1000,
    );
    if (Math.abs(diffSegundos) < 5) {
      return rtf.format(0, "second"); // "ahora" / "now"
    }

    for (const { unidad, segundos } of UNIDADES) {
      if (Math.abs(diffSegundos) >= segundos) {
        const valor = Math.trunc(diffSegundos / segundos);
        return rtf.format(valor, unidad);
      }
    }

    return rtf.format(0, "second");
  });

  return { textoRelativo };
}
