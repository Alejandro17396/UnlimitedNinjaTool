import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { OpeningPanel } from "./OpeningPanel";
import { emptyFormation } from "./api";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

it("loads the opposing formation and drops the old order when switching back to solo", async () => {
  const formation = emptyFormation();
  const opponent = { ...emptyFormation(), next_member_id: 9 };
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "list_saved_formations")
      return [{ id: 7, name: "Tank", can_apply: true }];
    if (command === "load_saved_formation") return opponent;
    if (command !== "pvp_opening_order") throw Error(command);
    const both = Boolean((args as { opponent?: unknown }).opponent);
    return Array.from({ length: both ? 8 : 1 }, (_, index) => ({
      member_id: 1 + (index % 4),
      name: index === 0 ? "Danzo" : `Member ${index + 1}`,
      rival: index >= 4,
      pvp_speed: 61393136,
      needs_review: false,
      bonuses: [],
      speed: both ? null : 352396600.64,
    }));
  });
  render(<OpeningPanel formation={formation} />);
  fireEvent.click(screen.getByRole("button", { name: "Speed with passives" }));
  expect(await screen.findByText("352,396,600.64")).toBeInTheDocument();
  await screen.findByRole("option", { name: "Tank" });
  fireEvent.change(screen.getByLabelText("Opposing formation"), {
    target: { value: "7" },
  });
  expect(
    await screen.findByText("Partial order. Some speeds are unknown."),
  ).toBeInTheDocument();
  expect(invoke).toHaveBeenCalledWith("pvp_opening_order", {
    formation,
    opponent,
  });
  expect(screen.getAllByRole("article")).toHaveLength(4);
  expect(screen.queryByText("Member 5")).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "Next" }));
  expect(screen.getByText("Member 8")).toBeVisible();
  expect(screen.queryByText("Danzo")).toBeNull();
  fireEvent.change(screen.getByLabelText("Opposing formation"), {
    target: { value: "" },
  });
  await waitFor(() =>
    expect(screen.getByText("352,396,600.64")).toBeInTheDocument(),
  );
  expect(
    screen.queryByText("Partial order. Some speeds are unknown."),
  ).toBeNull();
  expect(screen.getByText("Danzo")).toBeVisible();
});
