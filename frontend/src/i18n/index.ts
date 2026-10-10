import { useCallback, useState, useSyncExternalStore } from "react";
import { en } from "./en";
import { es } from "./es";
export type Locale = "en" | "es";
export type MessageKey = keyof typeof en;
const resources: Record<Locale, Partial<Record<MessageKey, string>>> = {
  en,
  es,
};
export const LOCALE_STORAGE_KEY = "unlimited-ninja.ui-language";
export let locale: Locale = "en";
const listeners = new Set<() => void>();
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
};
export function useLocale(): Locale {
  return useSyncExternalStore(
    subscribe,
    () => locale,
    () => "en",
  );
}
/** UI preference only: never part of a catalogue, query, draft or engine request. */
export function setLocale(language: Locale): void {
  if (language !== "en" && language !== "es") return;
  try {
    localStorage.setItem(LOCALE_STORAGE_KEY, language);
  } catch {
    /* Storage can be unavailable. */
  }
  if (typeof document !== "undefined") document.documentElement.lang = language;
  if (language === locale) return;
  locale = language;
  listeners.forEach((listener) => listener());
}
/** Called once by the desktop entry point, before React renders. */
export function initializeLocale(): void {
  let saved: string | null = null;
  try {
    saved = localStorage.getItem(LOCALE_STORAGE_KEY);
  } catch {
    /* Default to English. */
  }
  setLocale(saved === "es" ? "es" : "en");
}
/** A stored UI message can keep its key/values in a closure instead of freezing its language. */
export type UiText = string | (() => string);
export const resolveUiText = (message: UiText): string =>
  typeof message === "function" ? message() : message;
export function useUiTextState(): [string, (message: UiText) => void] {
  const [message, setMessage] = useState<UiText>("");
  const set = useCallback((next: UiText) => setMessage(() => next), []);
  return [resolveUiText(message), set];
}
export function t(key: MessageKey, language: Locale = locale): string {
  return resources[language][key] ?? en[key];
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
