import { locale } from "./i18n";

/** Presentation only; the single activation proc and CC application remain in the Rust DTO. */
export function ccChanceText(
  value: string,
  language: "en" | "es" = locale,
): string {
  if (language !== "es") return value;
  return value.replace(
    /^Direct application · (\d+(?:\.\d+)?)% chance of additional attempt per skill use$/,
    "Aplicación directa · $1% de probabilidad de un intento adicional por uso de la habilidad",
  );
}
