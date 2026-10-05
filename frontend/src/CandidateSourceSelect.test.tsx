import { act, render, screen, waitFor } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, expect, it, vi } from "vitest";
import { CandidateSourceSelect, sourceReady } from "./CandidateSourceSelect";
import { collectionPool } from "./collectionsFixtures";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
beforeEach(() => {
  vi.mocked(invoke).mockReset();
});

it("keeps All usable even when reading Collections fails", async () => {
  vi.mocked(invoke).mockRejectedValue(new Error("Unavailable"));
  const report = vi.fn();
  render(
    <CandidateSourceSelect
      domain="EQUIPMENT"
      noun="Equipment"
      value={{ type: "ALL" }}
      onChange={vi.fn()}
      onResolved={report}
    />,
  );
  await screen.findByText(/Collections are unavailable/);
  expect(report).toHaveBeenLastCalledWith({
    source: { type: "ALL" },
    ready: true,
  });
  expect(vi.mocked(invoke).mock.calls.map(([command]) => command)).toEqual([
    "list_collections",
  ]);
});

it.each(["empty", "deleted"])(
  "blocks a %s Collection without changing its source",
  async (kind) => {
    const change = vi.fn();
    const report = vi.fn();
    vi.mocked(invoke).mockImplementation(async (command) => {
      if (command === "list_collections") return [];
      if (kind === "deleted")
        throw { code: "NOT_FOUND", message: "Collection 7 does not exist" };
      return {
        ...collectionPool().info,
        members_usable: 0,
        candidate_count: 0,
      };
    });
    render(
      <CandidateSourceSelect
        domain="EQUIPMENT"
        noun="Equipment"
        value={{ type: "COLLECTION", id: 7 }}
        onChange={change}
        onResolved={report}
      />,
    );
    await screen.findByRole("alert");
    expect(screen.getByRole("combobox")).toHaveValue("C:7");
    expect(
      sourceReady(report.mock.calls.at(-1)![0], { type: "COLLECTION", id: 7 }),
    ).toBe(false);
    expect(change).not.toHaveBeenCalled();
  },
);

it("ignores a late description of the previous source and reports partial availability", async () => {
  let release!: (value: unknown) => void;
  const report = vi.fn();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "list_collections") return [];
    const id = (args as { source: { id: number } }).source.id;
    return id === 7
      ? new Promise((resolve) => {
          release = resolve;
        })
      : collectionPool().info;
  });
  const props = {
    domain: "EQUIPMENT" as const,
    noun: "Equipment",
    onChange: vi.fn(),
    onResolved: report,
  };
  const { rerender } = render(
    <CandidateSourceSelect {...props} value={{ type: "COLLECTION", id: 7 }} />,
  );
  rerender(
    <CandidateSourceSelect {...props} value={{ type: "COLLECTION", id: 8 }} />,
  );
  await screen.findByText(/1\/2 members usable/);
  await act(async () =>
    release({ ...collectionPool().info, candidate_count: 0 }),
  );
  await waitFor(() =>
    expect(report).toHaveBeenLastCalledWith(
      expect.objectContaining({
        source: { type: "COLLECTION", id: 8 },
        ready: true,
      }),
    ),
  );
  expect(screen.getByTestId("source-summary")).toHaveTextContent(
    "6 candidates",
  );
});
