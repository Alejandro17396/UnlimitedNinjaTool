import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import { LOCALE_STORAGE_KEY, setLocale } from "./i18n";
import type { Detail } from "./api";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
const originalText = "Increases Attack and Agility. Grants CC Resistance.";
const detail: Detail = {
  id: "ninja:natsu",
  name: "Natsu Dragneel",
  sections: [],
  assets: [],
  player: {
    variants: [],
    facts: [{ label: "Agility", value: "100", growth: null }],
    prose: [
      {
        heading: "Talent",
        name: "Sun Organ",
        original: { text: originalText, language: "en", provenance: "source" },
        note: null,
      },
    ],
    pieces: [],
    bonuses: [],
    effects: [
      {
        id: "1",
        effect: "CC Resistance",
        value: "+30%",
        target: "Self",
        trigger: "Always",
        operation: "Add",
        stacking: "Additive",
        cap: "—",
        chance: "—",
        duration: "—",
        source: "Talent",
        condition: "—",
      },
    ],
  },
};
beforeEach(() => {
  setLocale("en");
  localStorage.clear();
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command) => {
    if (command === "list_ninjas")
      return Array.from({ length: 14 }, (_, i) => ({
        id: `ninja:${i}`,
        name: `Entry ${String(i + 1).padStart(2, "0")}`,
      }));
    if (command === "get_ninja") return detail;
    if (command === "list_equipment_sets" || command === "list_accessory_sets")
      return [];
    throw new Error(String(command));
  });
});
afterEach(() => {
  setLocale("en");
  localStorage.clear();
});

it("switches a paged catalogue and back without refetching or losing the search/page", async () => {
  const user = userEvent.setup();
  render(<App />);
  await screen.findByRole("button", { name: /Entry 01/ });
  const pages = screen.getByRole("group", { name: "Catalogue pages" });
  await user.click(within(pages).getByRole("button", { name: "Next" }));
  const calls = vi.mocked(invoke).mock.calls.length;
  await user.click(screen.getByRole("button", { name: "Español" }));
  expect(screen.getByText("Página 2 de 3")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: /Entry 07/ })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Español" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  expect(localStorage.getItem(LOCALE_STORAGE_KEY)).toBe("es");
  expect(vi.mocked(invoke).mock.calls).toHaveLength(calls);
  await user.type(screen.getByRole("searchbox"), "Entry 14");
  await user.click(screen.getByRole("button", { name: "English" }));
  expect(screen.getByRole("searchbox")).toHaveValue("Entry 14");
  expect(screen.getByText("Page 1 of 1")).toBeInTheDocument();
  expect(vi.mocked(invoke).mock.calls).toHaveLength(calls);
});

it("updates existing table headers while retaining the original game prose and table settings", async () => {
  const user = userEvent.setup();
  render(<App />);
  await user.click(await screen.findByRole("button", { name: /Entry 01/ }));
  await screen.findByText("Sun Organ");
  await user.click(screen.getByRole("button", { name: "Español" }));
  await user.click(screen.getByRole("button", { name: "Traducción fiel" }));
  const originalParagraph = document.querySelector("p.original-text");
  expect(originalParagraph).toHaveTextContent(originalText);
  expect(originalParagraph).toHaveAttribute("lang", "en");
  await user.click(screen.getByRole("button", { name: "Estadísticas" }));
  expect(screen.getByText("Agilidad")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Cerrar" }));
  await user.click(screen.getByRole("tab", { name: "Efectos estructurados" }));
  expect(
    screen.getByRole("columnheader", { name: "Estadística / Efecto" }),
  ).toBeInTheDocument();
  await user.selectOptions(
    screen.getByRole("combobox", { name: /Filas por página/ }),
    "25",
  );
  const calls = vi.mocked(invoke).mock.calls.length;
  await user.click(screen.getByRole("button", { name: "English" }));
  expect(
    screen.getByRole("tab", { name: "Structured Effects" }),
  ).toHaveAttribute("aria-selected", "true");
  expect(
    screen.getByRole("columnheader", { name: "Stat / Effect" }),
  ).toBeInTheDocument();
  expect(screen.getByRole("combobox", { name: /Rows per page/ })).toHaveValue(
    "25",
  );
  expect(screen.getByText("CC Resistance")).toBeInTheDocument();
  expect(vi.mocked(invoke).mock.calls).toHaveLength(calls);
});

it("updates a displayed error label without retrying its request or translating backend details", async () => {
  vi.mocked(invoke).mockRejectedValue({
    code: "DATABASE_UNAVAILABLE",
    message: "English diagnostic",
  });
  const user = userEvent.setup();
  render(<App />);
  await screen.findByText("Database unavailable: English diagnostic");
  const calls = vi.mocked(invoke).mock.calls.length;
  await user.click(screen.getByRole("button", { name: "Español" }));
  await waitFor(() =>
    expect(
      screen.getByText("Base de datos no disponible: English diagnostic"),
    ).toBeInTheDocument(),
  );
  expect(vi.mocked(invoke).mock.calls).toHaveLength(calls);
});
