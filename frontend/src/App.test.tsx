import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import type { Detail, Evaluation } from "./api";
vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => `http://catalogue-asset.localhost/${id}`,
}));
const mockInvoke = vi.mocked(invoke);
const natsu = { id: "ninja:natsu_dragneel", name: "Natsu Dragneel" };
const detail: Detail = {
  ...natsu,
  sections: [
    {
      label: "Talent",
      value: null,
      children: [{ label: "name", value: "Dragon Force", children: [] }],
    },
  ],
  assets: [],
  player: {
    variants: [],
    facts: [],
    prose: [
      { heading: "Talent", name: "Dragon Force", original: null, note: null },
    ],
    pieces: [],
    bonuses: [],
    effects: [],
  },
};
beforeEach(() => {
  mockInvoke.mockReset();
  mockInvoke.mockImplementation(async (command) => {
    if (command === "list_ninjas")
      return [natsu, { id: "ninja:nezuko", name: "Nezuko" }];
    if (command === "get_ninja") return detail;
    if (command === "list_equipment_sets")
      return [{ id: "equipment_set:yin_yang", name: "Yin-Yang" }];
    if (command === "list_accessory_sets")
      return [{ id: "accessory_set:senju", name: "Senju" }];
    return {
      id: "set",
      name: "Selected set",
      sections: [
        { label: "Pieces", value: null, children: [] },
        { label: "Bonuses", value: 38, children: [] },
      ],
      assets: [],
      player: {
        ...detail.player,
        prose: [],
        pieces: [],
        bonuses: [],
        effects: [],
      },
    };
  });
});
describe("catalogue UI and Tauri boundary", () => {
  it("searches names and opens a detail through IPC", async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    await user.type(screen.getByRole("searchbox"), "NATSU");
    expect(
      screen.queryByRole("button", { name: /Nezuko/ }),
    ).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: /Natsu Dragneel/ }));
    expect(await screen.findByText("Dragon Force")).toBeInTheDocument();
    expect(mockInvoke).toHaveBeenCalledWith("get_ninja", { id: natsu.id });
    expect(
      screen.getAllByRole("img", { name: /Natsu Dragneel.*Image unavailable/ }),
    ).toHaveLength(2);
  });
  it("navigates both set categories and invokes their detail commands", async () => {
    const user = userEvent.setup();
    render(<App />);
    for (const [category, name, command, id] of [
      ["Equipment", "Yin-Yang", "get_equipment_set", "equipment_set:yin_yang"],
      ["Accessories", "Senju", "get_accessory_set", "accessory_set:senju"],
    ]) {
      await user.click(
        within(screen.getByRole("navigation")).getByRole("button", {
          name: new RegExp(category),
        }),
      );
      await user.click(
        await screen.findByRole("button", { name: new RegExp(name) }),
      );
      expect(
        await screen.findByRole("heading", { name: "Selected set" }),
      ).toBeInTheDocument();
      expect(mockInvoke).toHaveBeenCalledWith(command, { id });
    }
  });
  it("keeps a neutral footer without a milestone label", async () => {
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    expect(document.querySelector("aside footer")).toHaveTextContent(
      /^Persistent catalogue$/,
    );
  });
  it("shows empty search results", async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    await user.type(screen.getByRole("searchbox"), "absent");
    expect(
      screen.getByText("No entities match your search."),
    ).toBeInTheDocument();
  });
  it.each(["DATABASE_UNAVAILABLE", "INVALID_DATA"])(
    "renders %s and retries without a crash",
    async (code) => {
      mockInvoke.mockRejectedValueOnce({ code, message: "Test failure" });
      const user = userEvent.setup();
      render(<App />);
      expect(await screen.findByRole("alert")).toHaveTextContent(
        "Test failure",
      );
      await user.click(screen.getByRole("button", { name: "Retry" }));
      expect(
        await screen.findByRole("button", { name: /Natsu Dragneel/ }),
      ).toBeInTheDocument();
    },
  );
  it("renders not found from a detail command", async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    mockInvoke.mockRejectedValueOnce({
      code: "NOT_FOUND",
      message: "Missing ID",
    });
    await user.click(screen.getByRole("button", { name: /Natsu Dragneel/ }));
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Entity not found",
    );
  });
  it("ignores a stale detail response after a new selection", async () => {
    const user = userEvent.setup();
    render(<App />);
    await screen.findByRole("button", { name: /Natsu Dragneel/ });
    let resolve!: (value: Detail) => void;
    mockInvoke.mockImplementationOnce(
      () =>
        new Promise<Detail>((r) => {
          resolve = r;
        }),
    );
    await user.click(screen.getByRole("button", { name: /Natsu Dragneel/ }));
    mockInvoke.mockResolvedValueOnce({
      ...detail,
      name: "Nezuko",
      sections: [],
    });
    await user.click(screen.getByRole("button", { name: /Nezuko/ }));
    await screen.findByRole("heading", { name: "Nezuko" });
    resolve(detail);
    await waitFor(() =>
      expect(
        screen.queryByRole("heading", { name: "Natsu Dragneel" }),
      ).not.toBeInTheDocument(),
    );
  });
  it("renders the received ledger verbatim without computing game values", async () => {
    const result: Evaluation = {
      case_id: "reference:test",
      assertion_failures: [],
      sections: [],
      ledger: [
        {
          source_id: "source",
          source_actor_id: "caster",
          source_effect_id: "effect:test",
          source_piece_id: null,
          actor_id: "ally",
          stat_id: "stat:speed",
          operation: "ADD_PERCENT_POINTS",
          value: 123.456,
          stacking_rule: "ADD",
          cap_policy: "CAN_EXCEED_CAP",
        },
      ],
    };
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole("button", { name: /Static Evaluator/ }));
    mockInvoke.mockResolvedValueOnce(result);
    await user.click(screen.getByRole("button", { name: "Run evaluation" }));
    expect(await screen.findByRole("table")).toHaveTextContent("123.456");
    expect(screen.getByRole("table")).toHaveTextContent("CAN_EXCEED_CAP");
    expect(mockInvoke).toHaveBeenCalledWith("evaluate_demo");
  });
  it("allows retry after evaluator failure", async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByRole("button", { name: /Static Evaluator/ }));
    mockInvoke.mockRejectedValueOnce({
      code: "INVALID_DATA",
      message: "Invalid case",
    });
    await user.click(screen.getByRole("button", { name: "Run evaluation" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Invalid case");
    expect(
      screen.getByRole("button", { name: "Run evaluation" }),
    ).toBeEnabled();
  });
});
