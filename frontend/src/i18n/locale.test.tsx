import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { en } from "./en";
import { es } from "./es";
import { preservedEnglishKeys } from "./preserved";
import {
  initializeLocale,
  locale,
  LOCALE_STORAGE_KEY,
  setLocale,
  t,
  tf,
  useLocale,
  useUiTextState,
  type MessageKey,
} from "./index";

beforeEach(() => {
  localStorage.clear();
  setLocale("en");
});
afterEach(() => {
  vi.restoreAllMocks();
  setLocale("en");
  localStorage.clear();
});
const placeholders = (value: string) =>
  [...value.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort();

it("covers every existing resource with Spanish or an explicit preserved English key", () => {
  expect([...Object.keys(es), ...preservedEnglishKeys].sort()).toEqual(
    Object.keys(en).sort(),
  );
  for (const [key, value] of Object.entries(es)) {
    expect(placeholders(value), key).toEqual(
      placeholders(en[key as MessageKey]),
    );
    expect(value.trim(), key).not.toBe("");
  }
});
it("preserves game terms and formatting resources in Spanish", () => {
  for (const key of preservedEnglishKeys)
    expect(t(key, "es"), key).toBe(en[key]);
  expect(t("abFamilyAgility", "es")).toBe("Agilidad");
  expect(
    tf(
      "maximumFindFor",
      { stat: "CC Resistance", kind: "Percentage points" },
      "es",
    ),
  ).toBe("Buscar máximo de CC Resistance · Percentage points");
});
it("keeps English byte-for-byte across a Spanish round trip", () => {
  const keys = Object.keys(en) as MessageKey[];
  const before = keys.map((key) => t(key));
  setLocale("es");
  expect(t("sfMatchAll")).toBe("Cumplir todos");
  setLocale("en");
  expect(keys.map((key) => t(key))).toEqual(before);
});
it("restores a valid UI preference and falls back to English for an unknown one", () => {
  localStorage.setItem(LOCALE_STORAGE_KEY, "es");
  initializeLocale();
  expect(locale).toBe("es");
  expect(document.documentElement.lang).toBe("es");
  localStorage.setItem(LOCALE_STORAGE_KEY, "unknown");
  initializeLocale();
  expect(locale).toBe("en");
  expect(document.documentElement.lang).toBe("en");
});
it("still switches when preference storage is unavailable", () => {
  vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
    throw new Error("disabled");
  });
  vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
    throw new Error("disabled");
  });
  setLocale("es");
  expect(t("next")).toBe("Siguiente");
  initializeLocale();
  expect(locale).toBe("en");
});
it("retranslates an existing stored notice without rerunning the action or changing its name", () => {
  const work = vi.fn();
  function Harness() {
    useLocale();
    const [notice, setNotice] = useUiTextState();
    return (
      <>
        <button
          onClick={() => {
            work();
            setNotice(() => tf("svSavedNotice", { name: "Attack / Agility" }));
          }}
        >
          save
        </button>
        <output>{notice}</output>
      </>
    );
  }
  render(<Harness />);
  act(() => screen.getByRole("button", { name: "save" }).click());
  expect(screen.getByText("Saved “Attack / Agility”.")).toBeInTheDocument();
  act(() => setLocale("es"));
  expect(screen.getByText("Se guardó «Attack / Agility».")).toBeInTheDocument();
  act(() => setLocale("en"));
  expect(screen.getByText("Saved “Attack / Agility”.")).toBeInTheDocument();
  expect(work).toHaveBeenCalledTimes(1);
});
