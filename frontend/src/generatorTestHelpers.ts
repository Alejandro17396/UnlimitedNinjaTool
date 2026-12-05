import { screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
type User = ReturnType<typeof userEvent.setup>;
export async function panel(user: User, kind: "criteria" | "scope" | "order") {
  const opener = screen.queryByRole("button", {
    name: /^(Edit filters|Editar filtros)$/,
  });
  if (opener) await user.click(opener);
  await user.click(
    document.querySelectorAll<HTMLButtonElement>(".gx-filternav button")[
      { criteria: 0, scope: 1, order: 2 }[kind]
    ],
  );
}
export async function openOrder(user: User) {
  await panel(user, "order");
  return within(document.querySelector<HTMLElement>(".gx-order-page")!);
}
export function inspector() {
  return within(document.querySelector<HTMLElement>(".gx-inspect")!);
}
export async function openProfile(user: User, combo: number, profile: number) {
  await user.click(
    document.querySelectorAll<HTMLButtonElement>(".gx-list button")[combo],
  );
  const pager = document.querySelector<HTMLElement>(".gx-step")!;
  const current = Number(
    pager.querySelector("b")!.textContent!.split("/")[0].trim(),
  );
  for (let i = 0; i < Math.abs(current - profile - 1); i++)
    await user.click(
      within(pager).getByRole("button", {
        name: current > profile + 1 ? "Bonus profile −" : "Bonus profile +",
      }),
    );
  await waitFor(() => expect(document.querySelector(".gx-tile")).toBeTruthy());
  return inspector();
}
export async function goVariant(user: User, n: number) {
  const pager = document.querySelectorAll<HTMLElement>(".gx-step")[1];
  const current = Number(
    pager.querySelector("b")!.textContent!.split("/")[0].trim(),
  );
  for (let i = 0; i < Math.abs(n - current); i++) {
    await user.click(
      within(pager).getByRole("button", {
        name: current < n ? "Piece variant +" : "Piece variant −",
      }),
    );
    await waitFor(() =>
      expect(document.querySelector(".gx-tile")).toBeTruthy(),
    );
  }
}
export function generatorInspectorTests(
  kind: "Equipment" | "Accessory",
  fixture: {
    start: (user: User) => Promise<void>;
    useSingleThenFail: () => () => void;
    setMany: () => void;
    countReads: () => number;
    loadout: (id: number) => unknown;
  },
) {
  const eq = kind === "Equipment",
    pieces = eq ? 6 : 8,
    command = kind.toLowerCase();
  const tileCount = () =>
    expect(document.querySelectorAll(".gx-tile")).toHaveLength(pieces);
  it("shows all piece stages, criterion sources and additional stats, preserving selection across windows and combinations", async () => {
    const user = userEvent.setup();
    fixture.setMany();
    await fixture.start(user);
    const result = await openProfile(user, 1, 1);
    await goVariant(user, 8);
    const reads = fixture.countReads();
    tileCount();
    expect(await result.findByText("Speed")).toBeVisible();
    expect(
      Array.from(
        document.querySelectorAll(".gx-stage"),
        (e) => e.textContent,
      ).every((x) => /^(base|r1|r2)$/i.test(x ?? "")),
    ).toBe(true);
    await goVariant(user, 1);
    await goVariant(user, 8);
    expect(fixture.countReads()).toBe(reads);
    await user.click(result.getByRole("button", { name: "Criterion sources" }));
    expect(
      result.getByText(eq ? /Izanami 2-piece bonus/ : /Izanami Force pair/),
    ).toBeVisible();
    await user.click(
      result.getByRole("button", { name: "Bonuses and effects" }),
    );
    await user.click(result.getByRole("button", { name: "All stats" }));
    const piece = document.querySelector<HTMLButtonElement>(".gx-trigger")!;
    await user.hover(piece);
    await waitFor(() =>
      expect(document.querySelector(".builder-preview")).toBeVisible(),
    );
    await user.unhover(piece);
    await openProfile(user, 0, 0);
    await user.click(
      document.querySelectorAll<HTMLButtonElement>(".gx-list button")[1],
    );
    expect(document.querySelectorAll(".gx-step b")[0]).toHaveTextContent("2 /");
    expect(document.querySelectorAll(".gx-step b")[1]).toHaveTextContent("8 /");
  });
  it("saves the exact variant, keeps a rejected save editable, and asks before replacing the builder draft", async () => {
    const user = userEvent.setup();
    fixture.setMany();
    const mock = vi.mocked(invoke),
      original = mock.getMockImplementation()!;
    let reject = true;
    const saveCommand = "create_saved_" + command + "_loadout";
    mock.mockImplementation(async (c, args) => {
      if (c === saveCommand && reject)
        throw { code: "INVALID_NAME", message: "Name rejected" };
      return original(c, args);
    });
    await fixture.start(user);
    await openProfile(user, 0, 0);
    await goVariant(user, 3);
    await user.click(inspector().getByRole("button", { name: /Save as/ }));
    const dialog = await screen.findByRole("dialog");
    await user.type(within(dialog).getByLabelText("Name"), "Example");
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    expect(await within(dialog).findByRole("alert")).toHaveTextContent(
      "Name rejected",
    );
    reject = false;
    await user.click(within(dialog).getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(
      mock.mock.calls.filter(([cmd]) => cmd === saveCommand).at(-1)?.[1],
    ).toEqual({ name: "Example", loadout: fixture.loadout(10103) });
    const open = () =>
      user.click(
        inspector().getByRole("button", {
          name: "Open in " + kind + " Builder",
        }),
      );
    await open();
    await screen.findByRole("heading", { name: kind + " Builder" });
    expect(
      mock.mock.calls
        .filter(([cmd]) => cmd === "evaluate_" + command + "_build")
        .at(-1)?.[1],
    ).toMatchObject({ loadout: fixture.loadout(10103) });
    await user.click(screen.getByRole("button", { name: kind + " Generator" }));
    await goVariant(user, 4);
    await open();
    await user.click(
      within(await screen.findByRole("alertdialog")).getByRole("button", {
        name: "Cancel",
      }),
    );
    await open();
    await user.click(
      within(await screen.findByRole("alertdialog")).getByRole("button", {
        name: "Replace and open",
      }),
    );
    await screen.findByRole("heading", { name: kind + " Builder" });
  });
  it("uses a certified single variant directly and retries a failed multi-variant request", async () => {
    const user = userEvent.setup(),
      recover = fixture.useSingleThenFail();
    await fixture.start(user);
    await waitFor(tileCount);
    expect(fixture.countReads()).toBe(0);
    expect(
      screen.getByRole("button", { name: "Piece variant +" }),
    ).toBeDisabled();
    await user.click(
      document.querySelectorAll<HTMLButtonElement>(".gx-list button")[1],
    );
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "Variant unavailable",
    );
    recover();
    await user.click(screen.getByRole("button", { name: "Retry" }));
    await waitFor(tileCount);
    expect(fixture.countReads()).toBe(2);
  });
}
