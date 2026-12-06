// src/lib/tauri-error.ts
import type { AppError } from "@/bindings";

export function parseTauriError(err: unknown): string {
  if (typeof err === "object" && err !== null && "message" in err) {
    return String((err as AppError).message);
  }
  if (typeof err === "string") return err;
  return "Ocurrió un error inesperado al comunicarse con el sistema.";
}
