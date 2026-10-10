import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, it, vi } from "vitest";
import { setLocale } from "./i18n";
import { StatMaximum } from "./StatMaximum";
import type {
  BuildCommon,
  EquipmentLoadout,
  MaximumResult,
  MaximumStatus,
} from "./api";

type Evaluation = BuildCommon & {
  equipped: {
    piece_id: string;
    set_name: string;
    name: string;
    stage: string;
  }[];
};
afterEach(() => setLocale("en"));
const empty: EquipmentLoadout = {
  weapon: null,
  armor: null,
  headband: null,
  cloak: null,
  boots: null,
  belt: null,
};
const loadout: EquipmentLoadout = {
  ...empty,
  weapon: {
    set_id: "equipment_set:a",
    piece_id: "equipment_piece:a",
    stage: "BASE",
  },
};
const objective = {
  stat_id: "stat:damage_rate",
  kind_id: "ADD_PERCENT_POINTS|ADDITIVE",
};
const response = (
  status: MaximumStatus = "EXACT",
): MaximumResult<EquipmentLoadout, Evaluation, {}> => ({
  status,
  objective,
  stat_label: "Damage Rate",
  resolved_kind: {
    operation: "ADD_PERCENT_POINTS",
    stacking_rule: "ADDITIVE",
    cap_policy: null,
  },
  kind_label: "Percentage points",
  maximum: status === "EXACT" ? { units: "120000000" } : null,
  scale: 1_000_000,
  maximum_text: status === "EXACT" ? "120%" : null,
  witness:
    status === "EXACT"
      ? {
          loadout,
          evaluation: {
            equipped: [
              {
                piece_id: "equipment_piece:a",
                name: "A weapon",
                set_name: "A",
                stage: "BASE",
              },
            ],
            previews: [],
            summary: [],
            ledger: [],
            conditional_effects: [],
            raw: {},
          },
        }
      : null,
  contributions: [
    {
      label: "A Base 2-piece bonus",
      value: "+120%",
      stat: "Damage Rate",
      raw: {
        source: {
          set_id: "equipment_set:a",
          piece_id: null,
          stage: "BASE",
          threshold: 2,
          pair: null,
        },
        effect_id: null,
        stat_id: "stat:damage_rate",
        kind: {
          operation: "ADD_PERCENT_POINTS",
          stacking_rule: "ADDITIVE",
          cap_policy: null,
        },
        amount: { units: "120000000" },
      },
    },
  ],
  pool: {
    label: "All Equipment",
    identity: "pool-a",
    candidate_count: 6,
    catalogue_revision: "test@1",
  },
  scope: {},
  scope_label: "Standard compositions",
  reason: null,
  work: { preparation_steps: 10, local_states: 10, cover_transitions: 10 },
  elapsed_ms: 1,
});
const props = (calculate = vi.fn(async () => response())) => ({
  objective,
  label: "Damage Rate",
  kindLabel: "Percentage points",
  scopeLabel: "All Equipment · Standard compositions",
  calculate,
  builderDraft: empty,
  onOpenInBuilder: vi.fn(),
});
it("runs only on request, shows the exact scope, parts and an inspectable copied witness", async () => {
  const user = userEvent.setup();
  const p = props();
  render(<StatMaximum {...p} />);
  expect(p.calculate).not.toHaveBeenCalled();
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  expect(
    await screen.findByText("Maximum in current pool: 120%"),
  ).toBeVisible();
  expect(
    screen.getByText("All Equipment · Standard compositions"),
  ).toBeVisible();
  await user.click(screen.getByText("Combination reaching this maximum"));
  expect(screen.getByText("A weapon · A · BASE")).toBeVisible();
  await user.click(screen.getByText("Relevant contributions"));
  expect(
    screen.getByText("A Base 2-piece bonus · Damage Rate: +120%"),
  ).toBeVisible();
  await user.click(
    screen.getByRole("button", { name: "Open maximum in Builder" }),
  );
  expect(p.onOpenInBuilder).toHaveBeenCalledWith(loadout);
  expect(p.onOpenInBuilder.mock.calls[0][0]).not.toBe(loadout);
});
it("switches an open maximum and its scope without recalculating or changing the objective", async () => {
  const p = props();
  render(<StatMaximum {...p} />);
  await userEvent
    .setup()
    .click(screen.getByRole("button", { name: /Find maximum for/ }));
  await screen.findByText("Maximum in current pool: 120%");
  act(() => setLocale("es"));
  expect(
    screen.getByText("Todo el equipamiento · Composiciones estándar"),
  ).toBeVisible();
  expect(
    screen.getByText("A Base Bonificación de 2 piezas · Tasa de daño: +120%"),
  ).toBeInTheDocument();
  expect(
    screen.getByRole("region", { name: "Máximo de una estadística" }),
  ).toHaveAttribute(
    "data-objective",
    "stat:damage_rate|ADD_PERCENT_POINTS|ADDITIVE",
  );
  act(() => setLocale("en"));
  expect(
    screen.getByText("All Equipment · Standard compositions"),
  ).toBeVisible();
  expect(p.calculate).toHaveBeenCalledTimes(1);
});

it.each([
  "NO_VALID_LOADOUT",
  "NO_COMPATIBLE_CONTRIBUTION",
  "UNSUPPORTED_OBJECTIVE",
  "WORK_LIMIT_EXCEEDED",
] as const)("never displays a certified number for %s", async (status) => {
  const user = userEvent.setup();
  render(<StatMaximum {...props(vi.fn(async () => response(status)))} />);
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  await waitFor(() =>
    expect(screen.getByRole("status")).not.toHaveTextContent(
      "Finding the exact",
    ),
  );
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  expect(
    screen.queryByRole("button", { name: "Open maximum in Builder" }),
  ).not.toBeInTheDocument();
});
it("requires the existing Builder confirmation before replacing a different draft", async () => {
  const user = userEvent.setup();
  const p = props();
  render(
    <StatMaximum
      {...p}
      builderDraft={{
        ...loadout,
        weapon: { ...loadout.weapon!, piece_id: "equipment_piece:other" },
      }}
    />,
  );
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  await screen.findByText("Maximum in current pool: 120%");
  await user.click(
    screen.getByRole("button", { name: "Open maximum in Builder" }),
  );
  expect(p.onOpenInBuilder).not.toHaveBeenCalled();
  expect(screen.getByRole("alertdialog")).toBeVisible();
  await user.click(
    screen.getByRole("alertdialog").querySelector("button.primary")!,
  );
  expect(p.onOpenInBuilder).toHaveBeenCalledWith(loadout);
});
it("invalidates completed and in-flight results when its context identity changes", async () => {
  let resolve!: (r: ReturnType<typeof response>) => void;
  const calculate = vi.fn(
    () =>
      new Promise<ReturnType<typeof response>>((r) => {
        resolve = r;
      }),
  );
  const p = props(calculate);
  const { rerender } = render(<StatMaximum key="pool-a" {...p} />);
  const user = userEvent.setup();
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  rerender(<StatMaximum key="pool-b" {...p} />);
  expect(
    screen.queryByRole("region", { name: "Single-stat maximum" }),
  ).not.toBeInTheDocument();
  await act(async () => resolve(response()));
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  expect(calculate).toHaveBeenCalledTimes(1);
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  await act(async () => resolve(response()));
  expect(screen.getByText("Maximum in current pool: 120%")).toBeVisible();
  rerender(<StatMaximum key="new-objective" {...p} />);
  expect(
    screen.queryByText(/Maximum in current pool:/),
  ).not.toBeInTheDocument();
  expect(calculate).toHaveBeenCalledTimes(2);
});
it("handles a transport error and permits a manual retry", async () => {
  const calculate = vi
    .fn()
    .mockRejectedValueOnce({ code: "INVALID_DATA", message: "failed" })
    .mockResolvedValue(response());
  const user = userEvent.setup();
  render(<StatMaximum {...props(calculate)} />);
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  await screen.findByRole("alert");
  await user.click(screen.getByRole("button", { name: /Find maximum for/ }));
  expect(
    await screen.findByText("Maximum in current pool: 120%"),
  ).toBeVisible();
});
