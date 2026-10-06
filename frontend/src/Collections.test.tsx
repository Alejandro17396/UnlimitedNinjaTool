import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { beforeEach, expect, it, vi } from "vitest";
import { AddToCollectionButton } from "./AddToCollection";
import { Collections } from "./Collections";
import type {
  CandidateEntity,
  Collection,
  CollectionDomain,
  CollectionMember,
  CollectionMemberInput,
  StagePolicy,
} from "./collectionsApi";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
vi.mock("./Media", () => ({
  Media: ({ name }: { name: string }) => <span>{name} portrait</span>,
}));

const ALL: StagePolicy = { type: "ALL_REGISTERED_STAGES" };
const exact = (stage: string): StagePolicy => ({ type: "EXACT_STAGE", stage });
const member = (over: Partial<CollectionMember>): CollectionMember => ({
  content_id: "equipment_set:izanami",
  name: "Izanami",
  portrait_id: null,
  stage_policy: ALL,
  registered_stages: ["BASE", "R1", "R2"],
  usable_stages: ["BASE", "R1", "R2"],
  status: "USABLE",
  issue: null,
  candidate_count: 18,
  ...over,
});
const candidates: Record<CollectionDomain, CandidateEntity[]> = {
  NINJA: [
    {
      content_id: "ninja:natsu",
      name: "Natsu Dragneel",
      portrait_id: "p1",
      detail: "Assaulter · Ninjutsu",
      role_code: "ASSAULTER",
      combat_type_code: "NINJUTSU",
      stages: [],
    },
    {
      content_id: "ninja:nezuko",
      name: "Kamado Nezuko",
      portrait_id: null,
      detail: "Support · Taijutsu",
      role_code: "SUPPORT",
      combat_type_code: "TAIJUTSU",
      stages: [],
    },
  ],
  EQUIPMENT: [
    {
      content_id: "equipment_set:izanami",
      name: "Izanami",
      portrait_id: null,
      detail: "6 pieces",
      role_code: null,
      combat_type_code: null,
      stages: ["BASE", "R1", "R2"],
    },
    {
      content_id: "equipment_set:iron_will",
      name: "Iron Will",
      portrait_id: null,
      detail: "6 pieces",
      role_code: null,
      combat_type_code: null,
      stages: ["BASE", "R2"],
    },
  ],
  ACCESSORY: [],
};

let store: Collection[] = [];
let nextId = 10;
const withCounts = (c: Collection): Collection => ({
  ...c,
  member_count: c.members.length,
  usable_count: c.members.filter((m) => m.status === "USABLE").length,
});
const calls = (command: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === command);
const mutate = (id: number, change: (c: Collection) => void) => {
  const found = store.find((c) => c.id === id)!;
  change(found);
  Object.assign(found, withCounts(found));
  // IPC responses are independent serialized values, never aliases of stored state.
  return structuredClone(found);
};
beforeEach(() => {
  vi.mocked(invoke).mockReset();
  store = [
    withCounts({
      id: 1,
      domain: "EQUIPMENT",
      name: "Current",
      created_at: "2026-10-05T10:00:00Z",
      updated_at: "2026-10-05T10:00:00Z",
      member_count: 0,
      usable_count: 0,
      members: [
        member({}),
        member({
          content_id: "equipment_set:ghost",
          name: null,
          stage_policy: ALL,
          registered_stages: [],
          usable_stages: [],
          status: "MISSING",
          issue: "This Equipment set is not in the current catalogue",
          candidate_count: 0,
        }),
      ],
    }),
    withCounts({
      id: 2,
      domain: "NINJA",
      name: "Tank",
      created_at: "2026-10-05T10:00:00Z",
      updated_at: "2026-10-05T10:00:00Z",
      member_count: 0,
      usable_count: 0,
      members: [],
    }),
  ];
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const a = (args ?? {}) as Record<string, unknown>;
    switch (command) {
      case "list_collections":
        return structuredClone(store.filter((c) => c.domain === a.domain));
      case "list_collection_candidates":
        return candidates[a.domain as CollectionDomain];
      case "create_collection": {
        if (
          store.some(
            (c) =>
              c.domain === a.domain &&
              c.name.toLowerCase() === String(a.name).toLowerCase(),
          )
        )
          throw {
            code: "DUPLICATE_NAME",
            message: "A Collection with this name exists",
          };
        const created = withCounts({
          id: nextId++,
          domain: a.domain as CollectionDomain,
          name: String(a.name),
          created_at: "now",
          updated_at: "now",
          member_count: 0,
          usable_count: 0,
          members: [],
        });
        store.push(created);
        return created;
      }
      case "rename_collection":
        return mutate(a.id as number, (c) => (c.name = String(a.name)));
      case "delete_collection":
        store = store.filter((c) => c.id !== a.id);
        return undefined;
      case "add_collection_member": {
        const input = a.member as CollectionMemberInput;
        const all = Object.values(candidates).flat();
        const entity = all.find((e) => e.content_id === input.content_id)!;
        return mutate(a.id as number, (c) =>
          c.members.push(
            member({
              content_id: input.content_id,
              name: entity.name,
              stage_policy: input.stage_policy ?? null,
              registered_stages: entity.stages,
              usable_stages: entity.stages,
            }),
          ),
        );
      }
      case "set_collection_member_policy":
        return mutate(a.id as number, (c) => {
          c.members.find((m) => m.content_id === a.contentId)!.stage_policy =
            a.stagePolicy as StagePolicy;
        });
      case "remove_collection_member":
        return mutate(a.id as number, (c) => {
          c.members = c.members.filter((m) => m.content_id !== a.contentId);
        });
    }
    throw new Error(String(command));
  });
});

async function openEquipment(user: ReturnType<typeof userEvent.setup>) {
  render(<Collections />);
  await user.click(screen.getByRole("tab", { name: "Equipment" }));
  await user.click(await screen.findByRole("button", { name: /Current/ }));
}

it("lists the Collections of a domain with `usable/total` and keeps what the catalogue cannot use", async () => {
  const user = userEvent.setup();
  await openEquipment(user);
  // Only Equipment Collections are listed under the Equipment tab.
  expect(screen.queryByRole("button", { name: /Tank/ })).toBeNull();
  const list = screen.getByRole("region", { name: "Collection list" });
  expect(within(list).getByText("1/2 usable")).toBeVisible();
  // The saved member the catalogue lost is still there, flagged, and explained.
  expect(screen.getByText("Not in the current catalogue")).toBeVisible();
  expect(
    screen.getByText("This Equipment set is not in the current catalogue"),
  ).toBeVisible();
  expect(
    screen.getByText(/used again as soon as a catalogue can resolve/),
  ).toBeVisible();
  expect(screen.getByText("18 candidates")).toBeVisible();
});

it("creates, renames and deletes a Collection through dialogs and reports a repeated name", async () => {
  const user = userEvent.setup();
  render(<Collections />);
  await user.click(screen.getByRole("tab", { name: "Equipment" }));
  await user.click(
    await screen.findByRole("button", { name: "New Collection" }),
  );
  await user.type(screen.getByLabelText("Name"), "current");
  await user.click(screen.getByRole("button", { name: "Create" }));
  // Same name ignoring case: Rust refuses and the dialog stays open with the reason.
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Name already used",
  );
  await user.clear(screen.getByLabelText("Name"));
  await user.type(screen.getByLabelText("Name"), "Damage");
  await user.click(screen.getByRole("button", { name: "Create" }));
  expect(await screen.findByRole("heading", { name: "Damage" })).toBeVisible();
  expect(calls("create_collection").at(-1)![1]).toEqual({
    domain: "EQUIPMENT",
    name: "Damage",
  });

  await user.click(screen.getByRole("button", { name: "Rename" }));
  const field = screen.getByLabelText("Name");
  await user.clear(field);
  await user.type(field, "Damage 2");
  await user.click(screen.getAllByRole("button", { name: "Rename" }).at(-1)!);
  expect(
    await screen.findByRole("heading", { name: "Damage 2" }),
  ).toBeVisible();
  expect(calls("rename_collection").at(-1)![1]).toEqual({
    id: 10,
    name: "Damage 2",
  });

  await user.click(screen.getByRole("button", { name: "Delete" }));
  expect(screen.getByRole("alertdialog")).toHaveTextContent(
    "Searches that already started keep the candidates they started with",
  );
  await user.click(
    within(screen.getByRole("alertdialog")).getByRole("button", {
      name: "Delete",
    }),
  );
  await waitFor(() =>
    expect(screen.queryByRole("button", { name: /Damage 2/ })).toBeNull(),
  );
  expect(calls("delete_collection").at(-1)![1]).toEqual({ id: 10 });
});

it("adds a set with an exact stage and changes the policy later: exactly that stage, nothing implied", async () => {
  const user = userEvent.setup();
  await openEquipment(user);
  expect(
    screen.getByText(
      /“Only R1” means exactly that stage, not that one and the earlier ones/,
    ),
  ).toBeVisible();
  // Iron Will joins with the stage chosen before adding it.
  await user.selectOptions(
    screen.getByLabelText("Stages for Iron Will"),
    "E:R2",
  );
  await user.click(screen.getByRole("button", { name: "Add Iron Will" }));
  await waitFor(() => expect(calls("add_collection_member")).toHaveLength(1));
  expect(calls("add_collection_member")[0][1]).toEqual({
    id: 1,
    member: {
      content_id: "equipment_set:iron_will",
      stage_policy: { type: "EXACT_STAGE", stage: "R2" },
    },
  });
  // Changing the policy of a member is its own explicit operation.
  await user.selectOptions(
    await screen.findByLabelText("Stages of Izanami"),
    "E:R1",
  );
  await waitFor(() =>
    expect(calls("set_collection_member_policy")).toHaveLength(1),
  );
  expect(calls("set_collection_member_policy")[0][1]).toEqual({
    id: 1,
    contentId: "equipment_set:izanami",
    stagePolicy: { type: "EXACT_STAGE", stage: "R1" },
  });
  await user.click(screen.getByRole("button", { name: "Remove Izanami" }));
  await waitFor(() =>
    expect(calls("remove_collection_member")).toHaveLength(1),
  );
  expect(calls("remove_collection_member")[0][1]).toEqual({
    id: 1,
    contentId: "equipment_set:izanami",
  });
});

it("a Ninja membership carries identity only: no stage policy, no role, no awakening", async () => {
  const user = userEvent.setup();
  render(<Collections />);
  await user.click(await screen.findByRole("button", { name: /Tank/ }));
  await user.click(
    await screen.findByRole("button", { name: "Add Natsu Dragneel" }),
  );
  await waitFor(() => expect(calls("add_collection_member")).toHaveLength(1));
  expect(calls("add_collection_member")[0][1]).toEqual({
    id: 2,
    member: { content_id: "ninja:natsu", stage_policy: null },
  });
  // Once in, the candidate is marked and cannot be added twice.
  expect(await screen.findAllByText("Member")).not.toHaveLength(0);
  expect(
    screen.queryByRole("button", { name: "Add Natsu Dragneel" }),
  ).toBeNull();
});

it("Add to Collection puts the WHOLE set in, with the stage policy chosen, and is neither Equip nor Save Loadout", async () => {
  const user = userEvent.setup();
  render(
    <AddToCollectionButton
      domain="EQUIPMENT"
      contentId="equipment_set:iron_will"
      name="Iron Will"
    />,
  );
  await user.click(
    screen.getByRole("button", { name: "Add set to Collection: Iron Will" }),
  );
  const drawer = await screen.findByRole("dialog");
  expect(drawer).toHaveTextContent(
    "The whole set joins the Collection, with the stages you choose, not only this piece",
  );
  expect(drawer).toHaveTextContent(
    "It is not equipped and not saved as a loadout",
  );
  await user.selectOptions(
    within(drawer).getByLabelText("Stages for Iron Will"),
    "E:BASE",
  );
  await user.click(
    await within(drawer).findByRole("button", { name: "Add to Current" }),
  );
  await waitFor(() => expect(calls("add_collection_member")).toHaveLength(1));
  expect(calls("add_collection_member")[0][1]).toEqual({
    id: 1,
    member: {
      content_id: "equipment_set:iron_will",
      stage_policy: { type: "EXACT_STAGE", stage: "BASE" },
    },
  });
  // It now says it is in the Collection and offers to remove it.
  expect(
    await within(drawer).findByRole("button", { name: "Remove from Current" }),
  ).toBeVisible();
  // A new Collection can be created and joined in one step.
  await user.type(
    within(drawer).getByLabelText("New Collection name"),
    "Damage",
  );
  await user.click(
    within(drawer).getByRole("button", { name: "Create and add" }),
  );
  await waitFor(() => expect(calls("create_collection")).toHaveLength(1));
  expect(calls("create_collection")[0][1]).toEqual({
    domain: "EQUIPMENT",
    name: "Damage",
  });
  expect(calls("add_collection_member")).toHaveLength(2);
  // Nothing was equipped or saved.
  expect(
    vi
      .mocked(invoke)
      .mock.calls.some((c) => /saved|evaluate|equip/i.test(String(c[0]))),
  ).toBe(false);
});
