import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, it, expect, vi } from "vitest";
import { DataTable, type Column } from "./DataTable";
import { Media } from "./Media";
import { RuntimeDetails } from "./RuntimeDetails";
import { invoke } from "@tauri-apps/api/core";
import { PlayerDetail } from "./PlayerDetail";
import { t } from "./i18n";
import { en } from "./i18n/en";
import type { Detail } from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => `http://catalogue-asset.localhost/${id}`,
}));
describe("player catalogue", () => {
  it("shows physical runtime paths from Tauri only in the diagnostic component", async () => {
    vi.mocked(invoke).mockResolvedValueOnce({
      database: "C:/actual/catalogue.sqlite",
      asset_root: "C:/installed/assets",
    });
    render(<RuntimeDetails />);
    expect(
      await screen.findByText("C:/actual/catalogue.sqlite"),
    ).toBeInTheDocument();
    expect(screen.getByText("C:/installed/assets")).toBeInTheDocument();
  });
  it("renders only the current page, sorts and configures columns and page size", async () => {
    const user = userEvent.setup();
    const rows = Array.from({ length: 1000 }, (_, i) => ({
      id: String(i),
      name: `Effect ${1000 - i}`,
      value: i,
    }));
    const columns: Column<(typeof rows)[0]>[] = [
      { id: "name", label: "Effect", value: (r) => r.name },
      { id: "value", label: "Value", value: (r) => r.value, visible: false },
    ];
    render(<DataTable rows={rows} columns={columns} rowId={(r) => r.id} />);
    expect(screen.getAllByRole("row")).toHaveLength(11);
    await user.click(screen.getByRole("button", { name: "Effect" }));
    expect(
      within(screen.getAllByRole("row")[1]).getByText("Effect 1"),
    ).toBeInTheDocument();
    await user.click(screen.getByText("Columns"));
    await user.click(screen.getByLabelText("Value"));
    expect(
      screen.getByRole("columnheader", { name: "Value" }),
    ).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText("Rows per page"), "25");
    expect(screen.getAllByRole("row")).toHaveLength(26);
    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.queryByText("Effect 1")).not.toBeInTheDocument();
    expect(screen.getByText("Page 2 of 40")).toBeInTheDocument();
  });
  it("renders optional breakdown only when expanded", async () => {
    const user = userEvent.setup();
    const expand = vi.fn(() => <p>Known contribution</p>);
    render(
      <DataTable
        rows={[{ id: "one" }]}
        columns={[{ id: "id", label: "Entry", value: (r) => r.id }]}
        rowId={(r) => r.id}
        expand={expand}
      />,
    );
    expect(expand).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Expand row" }));
    expect(screen.getByText("Known contribution")).toBeInTheDocument();
  });
  it("uses placeholder for absent or failed images", () => {
    const { rerender } = render(<Media name="Nezuko" />);
    expect(screen.getByRole("img")).toHaveAccessibleName(
      "Nezuko · Image unavailable",
    );
    rerender(<Media id="asset:broken" name="Natsu" />);
    fireEvent.error(screen.getByRole("img"));
    expect(screen.getByRole("img")).toHaveAccessibleName(
      "Natsu · Image unavailable",
    );
  });
  it("mounts the skill GIF only in the modal and restores the trigger on close", async () => {
    const user = userEvent.setup();
    const d: Detail = {
      id: "natsu",
      name: "Natsu",
      sections: [],
      assets: [
        {
          entity_id: "natsu",
          asset_id: "asset:gif",
          role: "SKILL_PREVIEW",
          relative_path: "preview.gif",
          media_type: "image/gif",
        },
      ],
      player: {
        variants: [],
        facts: [],
        prose: [],
        pieces: [],
        bonuses: [],
        effects: [],
      },
    };
    render(<PlayerDetail detail={d} />);
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    const button = screen.getByRole("button", { name: /Skill Preview/ });
    await user.click(button);
    expect(within(screen.getByRole("dialog")).getByRole("img")).toHaveAttribute(
      "src",
      "http://catalogue-asset.localhost/asset:gif",
    );
    await user.click(screen.getByRole("button", { name: "Close" }));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    expect(button).toHaveFocus();
  });
  it("keeps source prose verbatim and UI resources in English", () => {
    expect(Object.values(en).every((s) => s.trim().length > 0)).toBe(true);
    expect(t("overview", "en")).toBe("Overview");
    expect(t("retry")).toBe("Retry");
    const text = "Original wording: <b>not interpreted as HTML</b>.";
    render(
      <PlayerDetail
        detail={{
          id: "n",
          name: "N",
          sections: [],
          assets: [],
          player: {
            variants: [],
            facts: [],
            prose: [
              {
                heading: "Talent",
                name: "Original talent",
                original: { text, language: "en", provenance: "Test source" },
                note: null,
              },
            ],
            pieces: [],
            bonuses: [],
            effects: [],
          },
        }}
      />,
    );
    expect(screen.getByText(text)).toBeInTheDocument();
    expect(screen.getByText(text).querySelector("b")).toBeNull();
  });
});
