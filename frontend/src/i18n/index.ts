import { en } from "./en";
export type Locale = "en";
export type MessageKey = keyof typeof en;
const resources: Record<Locale, Record<MessageKey, string>> = { en };
export const locale: Locale = "en";
/** A stored UI message can keep its key/values in a closure instead of freezing its language. */
export type UiText = string | (() => string);
export const resolveUiText = (message: UiText): string =>
  typeof message === "function" ? message() : message;
export function t(key: MessageKey, language: Locale = locale): string {
  return resources[language][key];
}
/** Fills {name} placeholders, e.g. tf("slotEmpty", { slot: "Armor" }). */
export function tf(
  key: MessageKey,
  values: Record<string, string | number>,
  language: Locale = locale,
): string {
  return t(key, language).replace(/\{(\w+)\}/g, (m, name: string) =>
    name in values ? String(values[name]) : m,
  );
}
