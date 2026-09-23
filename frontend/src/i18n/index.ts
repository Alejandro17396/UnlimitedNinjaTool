import { en } from "./en";
export type Locale = "en";
export type MessageKey = keyof typeof en;
const resources: Record<Locale, Record<MessageKey, string>> = { en };
export const locale: Locale = "en";
export function t(key: MessageKey, language: Locale = locale): string {
  return resources[language][key];
}
