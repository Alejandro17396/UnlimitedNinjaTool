import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { invoke } from "@tauri-apps/api/core";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SemanticOptions, SemanticResult } from "./api";
import { Collections } from "./Collections";
import type {
  CandidateEntity,
  Collection,
  CollectionDomain,
  CollectionMember,
  CollectionMemberInput,
  StagePolicy,
} from "./collectionsApi";
import { useFilterSession } from "./libraryFilters";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (id: string) => id,
}));
vi.mock("./Media", () => ({
  Media: ({ name }: { name: string }) => <span>{name} portrait</span>,
}));

// Collections is a three-zone editor (Collections | Members | Available catalogue) whose lists
// are paged, never unbounded. Paging is presentation only: membership, the stage policy and the
// filters keep their meaning whichever page anything is on.

const ALL: StagePolicy = { type: "ALL_REGISTERED_STAGES" };
const pad = (n: number) => String(n).padStart(2, "0");
const setId = (n: number) => `equipment_set:s${pad(n)}`;
const setName = (n: number) => `Set ${pad(n)}`;
const member = (n: number): CollectionMember => ({
  content_id: setId(n),
  name: setName(n),
  portrait_id: null,
  stage_policy: ALL,
  registered_stages: ["BASE", "R1"],
  usable_stages: ["BASE", "R1"],
  status: "USABLE",
  issue: null,
  candidate_count: 3,
});
const sets: CandidateEntity[] = Array.from({ length: 30 }, (_, i) => ({
  content_id: setId(i + 1),
  name: setName(i + 1),
  portrait_id: null,
  detail: "6 pieces",
  role_code: null,
  combat_type_code: null,
  stages: ["BASE", "R1"],
}));
const ninjas: CandidateEntity[] = Array.from({ length: 12 }, (_, i) => ({
  content_id: `ninja:n${pad(i + 1)}`,
  name: `Ninja ${pad(i + 1)}`,
  portrait_id: null,
  detail: i % 2 ? "Support · Genjutsu" : "Assaulter · Taijutsu",
  role_code: i % 2 ? "SUPPORT" : "ASSAULTER",
  combat_type_code: i % 2 ? "GENJUTSU" : "TAIJUTSU",
  stages: [],
}));
const options: SemanticOptions = {
  scopes: [
    {
      id: "6",
      label: "6-piece",
      short_label: "6-piece",
      unit: "set",
      aggregation: true,
      projection: false,
    },
  ],
  stages: [{ stage: "BASE", label: "BASE" }],
  stats: [
    {
      stat_id: "stat:attack",
      label: "Attack",
      kinds: [{ id: "ADD_FLAT|ADDITIVE", label: "Flat", unit: "" }],
    },
  ],
};

let store: Collection[] = [];
let matchingIds: number[] = [];
const calls = (name: string) =>
  vi.mocked(invoke).mock.calls.filter((c) => c[0] === name);
const counted = (c: Collection): Collection => ({
  ...c,
  member_count: c.members.length,
  usable_count: c.members.length,
});
const collection = (
  id: number,
  domain: CollectionDomain,
  name: string,
  members: CollectionMember[] = [],
) =>
  counted({
    id,
    domain,
    name,
    created_at: "",
    updated_at: "",
    member_count: 0,
    usable_count: 0,
    members,
  });

beforeEach(() => {
  matchingIds = [];
  store = [];
  vi.mocked(invoke).mockReset();
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const a = (args ?? {}) as Record<string, unknown>;
    switch (command) {
      case "list_collections":
        return structuredClone(store.filter((c) => c.domain === a.domain));
      case "list_collection_candidates":
        return a.domain === "NINJA" ? ninjas : sets;
      case "get_equipment_semantic_options":
        return options;
      case "filter_equipment_sets":
        return {
          scope: "6",
          aggregation: "CUMULATIVE",
          evaluated_sets: sets.length,
          matches: matchingIds.map((n) => ({
            set_id: setId(n),
            set_name: setName(n),
            stages: [
              {
                stage: "BASE",
                stage_label: "BASE",
                criteria: [],
                ignored_effects: 0,
              },
            ],
          })),
        } satisfies SemanticResult;
      case "add_collection_member": {
        const input = a.member as CollectionMemberInput;
        const found = store.find((c) => c.id === a.id)!;
        const n = Number(input.content_id.slice(-2));
        found.members.push({
          ...member(n),
          content_id: input.content_id,
          name: input.content_id.startsWith("ninja:")
            ? `Ninja ${pad(n)}`
            : setName(n),
          stage_policy: input.stage_policy ?? null,
        });
        Object.assign(found, counted(found));
        return structuredClone(found);
      }
      case "remove_collection_member": {
        const found = store.find((c) => c.id === a.id)!;
        found.members = found.members.filter(
          (m) => m.content_id !== a.contentId,
        );
        Object.assign(found, counted(found));
        return structuredClone(found);
      }
    }
    throw new Error(String(command));
  });
});

function Harness() {
  const filters = useFilterSession();
  const [shown, setShown] = useState(true);
  return (
    <>
      <button onClick={() => setShown((s) => !s)}>toggle</button>
      {shown && <Collections filters={filters} />}
    </>
  );
}
type User = ReturnType<typeof userEvent.setup>;
const region = (name: string) => within(screen.getByRole("region", { name }));
const catalogue = () => region("Available catalogue");
async function openEquipment(user: User, name = "Big") {
  render(<Harness />);
  await user.click(screen.getByRole("tab", { name: "Equipment" }));
  await user.click(
    await screen.findByRole("button", { name: new RegExp(name) }),
  );
  await screen.findByRole("heading", { name });
}
const next = (scope: ReturnType<typeof region>, group: string) =>
  userEvent.click(
    within(scope.getByRole("group", { name: group })).getByRole("button", {
      name: "Next",
    }),
  );

describe("Collections list", () => {
  it("pages the Collections, says how many there are and keeps the selected one across pages", async () => {
    store = Array.from({ length: 20 }, (_, i) =>
      collection(i + 1, "EQUIPMENT", `Pool ${pad(i + 1)}`),
    );
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(screen.getByRole("tab", { name: "Equipment" }));
    const list = () => region("Collection list");
    expect(
      await screen.findByRole("heading", { name: "Collections (20)" }),
    ).toBeVisible();
    expect(list().getAllByRole("listitem")).toHaveLength(8);
    expect(list().getByText("Page 1 of 3")).toBeVisible();
    await user.click(list().getByRole("button", { name: /Pool 02/ }));
    expect(screen.getByRole("heading", { name: "Pool 02" })).toBeVisible();
    await next(list(), "Collections pages");
    await next(list(), "Collections pages");
    expect(list().getByText("Page 3 of 3")).toBeVisible();
    expect(list().getAllByRole("listitem")).toHaveLength(4);
    // Changing page never changes what is being edited.
    expect(screen.getByRole("heading", { name: "Pool 02" })).toBeVisible();
  });
});

describe("Members", () => {
  it("pages the members, keeps its size and removes from any page", async () => {
    store = [
      collection(
        1,
        "EQUIPMENT",
        "Big",
        Array.from({ length: 20 }, (_, i) => member(i + 1)),
      ),
    ];
    const user = userEvent.setup();
    await openEquipment(user);
    const members = () => region("Big");
    expect(
      members().getByRole("heading", { name: "Members (20)" }),
    ).toBeVisible();
    expect(members().getByText("Page 1 of 3")).toBeVisible();
    expect(members().getAllByRole("button", { name: /^Remove / })).toHaveLength(
      8,
    );
    await next(members(), "Members pages");
    await next(members(), "Members pages");
    // The last page holds four: removing the last of them gives a page less and a valid page.
    expect(members().getAllByRole("button", { name: /^Remove / })).toHaveLength(
      4,
    );
    for (const n of [17, 18, 19, 20])
      await user.click(
        members().getByRole("button", { name: `Remove ${setName(n)}` }),
      );
    await waitFor(() =>
      expect(
        members().getByRole("heading", { name: "Members (16)" }),
      ).toBeVisible(),
    );
    expect(members().getByText("Page 2 of 2")).toBeVisible();
    expect(members().getAllByRole("button", { name: /^Remove / })).toHaveLength(
      8,
    );
    expect(calls("remove_collection_member")).toHaveLength(4);
  });

  it("keeps the same list size whether it has 5 or 40 members", async () => {
    store = [
      collection(
        1,
        "EQUIPMENT",
        "Small",
        Array.from({ length: 5 }, (_, i) => member(i + 1)),
      ),
      collection(
        2,
        "EQUIPMENT",
        "Huge",
        Array.from({ length: 40 }, (_, i) => member((i % 30) + 1)).map(
          (m, i) => ({
            ...m,
            content_id: `${m.content_id}-${i}`,
          }),
        ),
      ),
    ];
    const user = userEvent.setup();
    await openEquipment(user, "Small");
    expect(
      region("Small").getAllByRole("button", { name: /^Remove / }),
    ).toHaveLength(5);
    await user.click(
      within(screen.getByRole("region", { name: "Collection list" })).getByRole(
        "button",
        {
          name: /Huge/,
        },
      ),
    );
    expect(
      await region("Huge").findByRole("heading", { name: "Members (40)" }),
    ).toBeVisible();
    expect(
      region("Huge").getAllByRole("button", { name: /^Remove / }),
    ).toHaveLength(8);
    expect(region("Huge").getByText("Page 1 of 5")).toBeVisible();
  });
});

describe("Available catalogue", () => {
  it("pages the whole catalogue and corrects the page when the search changes it", async () => {
    store = [collection(1, "EQUIPMENT", "Big")];
    const user = userEvent.setup();
    await openEquipment(user);
    expect(
      await screen.findByRole("heading", { name: "Available Equipment (30)" }),
    ).toBeVisible();
    expect(catalogue().getByText("Page 1 of 4")).toBeVisible();
    expect(catalogue().getAllByRole("button", { name: /^Add / })).toHaveLength(
      8,
    );
    await next(catalogue(), "Catalogue pages");
    await next(catalogue(), "Catalogue pages");
    await next(catalogue(), "Catalogue pages");
    expect(catalogue().getByText("Page 4 of 4")).toBeVisible();
    expect(catalogue().getAllByRole("button", { name: /^Add / })).toHaveLength(
      6,
    );
    // A search that leaves ten sets is a different list: back to its first page.
    await user.type(catalogue().getByRole("searchbox"), "Set 1");
    expect(
      screen.getByRole("heading", { name: "Available Equipment (10 of 30)" }),
    ).toBeVisible();
    expect(catalogue().getByText("Page 1 of 2")).toBeVisible();
    expect(catalogue().getAllByRole("button", { name: /^Add / })).toHaveLength(
      8,
    );
  });

  it("pages the filtered results, not the whole catalogue, and resets on a filter change", async () => {
    store = [collection(1, "EQUIPMENT", "Big")];
    matchingIds = Array.from({ length: 17 }, (_, i) => i + 1);
    const user = userEvent.setup();
    await openEquipment(user);
    await next(catalogue(), "Catalogue pages");
    await next(catalogue(), "Catalogue pages");
    expect(catalogue().getByText("Page 3 of 4")).toBeVisible();
    await user.click(
      catalogue().getByRole("button", { name: "Advanced filters" }),
    );
    await user.type(await screen.findByLabelText("Value 1"), "5");
    await user.click(screen.getByRole("button", { name: "Apply" }));
    // 17 of 30 results: three pages, shown from the first one.
    expect(
      await screen.findByRole("heading", {
        name: "Available Equipment (17 of 30)",
      }),
    ).toBeVisible();
    expect(catalogue().getByText("Page 1 of 3")).toBeVisible();
    await next(catalogue(), "Catalogue pages");
    await next(catalogue(), "Catalogue pages");
    expect(catalogue().getAllByRole("button", { name: /^Add / })).toHaveLength(
      1,
    );
    // Clearing the filters brings every set back, again from the first page.
    await user.click(
      catalogue().getByRole("button", { name: /^Clear all filters/ }),
    );
    expect(
      await screen.findByRole("heading", { name: "Available Equipment (30)" }),
    ).toBeVisible();
    expect(catalogue().getByText("Page 1 of 4")).toBeVisible();
  });
});

describe("catalogue and members stay in sync", () => {
  it("Add on a later catalogue page joins the Collection, stays listed as Member and Add returns on removal", async () => {
    store = [
      collection(
        1,
        "EQUIPMENT",
        "Big",
        Array.from({ length: 8 }, (_, i) => member(i + 1)),
      ),
    ];
    const user = userEvent.setup();
    await openEquipment(user);
    const members = () => region("Big");
    expect(
      members().getByRole("heading", { name: "Members (8)" }),
    ).toBeVisible();
    expect(members().queryByText("Page 1 of 2")).toBeNull();
    // Page 2 of the catalogue holds Set 09..16: Set 09 is added to the Collection.
    await next(catalogue(), "Catalogue pages");
    await user.selectOptions(
      catalogue().getByLabelText("Stages for Set 09"),
      "E:R1",
    );
    await user.click(catalogue().getByRole("button", { name: "Add Set 09" }));
    await waitFor(() =>
      expect(
        members().getByRole("heading", { name: "Members (9)" }),
      ).toBeVisible(),
    );
    expect(calls("add_collection_member")[0][1]).toEqual({
      id: 1,
      member: {
        content_id: setId(9),
        stage_policy: { type: "EXACT_STAGE", stage: "R1" },
      },
    });
    // The member list now needs a second page; the catalogue stays where it was.
    expect(members().getByText("Page 1 of 2")).toBeVisible();
    expect(catalogue().getByText("Page 2 of 4")).toBeVisible();
    expect(
      catalogue().queryByRole("button", { name: "Add Set 09" }),
    ).toBeNull();
    expect(catalogue().getAllByText("Member")).toHaveLength(1);
    // Removing it from its own page (the second) makes it addable again, on whatever page it is.
    await next(members(), "Members pages");
    await user.click(members().getByRole("button", { name: "Remove Set 09" }));
    await waitFor(() =>
      expect(
        catalogue().getByRole("button", { name: "Add Set 09" }),
      ).toBeVisible(),
    );
    expect(
      members().getByRole("heading", { name: "Members (8)" }),
    ).toBeVisible();
    expect(members().queryByText(/Page \d of \d/)).toBeNull();
  });

  it("keeps the catalogue search, filters and page when another Collection is selected", async () => {
    store = [
      collection(1, "EQUIPMENT", "Big"),
      collection(2, "EQUIPMENT", "Other", [member(3)]),
    ];
    const user = userEvent.setup();
    await openEquipment(user);
    await next(catalogue(), "Catalogue pages");
    await user.click(
      within(screen.getByRole("region", { name: "Collection list" })).getByRole(
        "button",
        {
          name: /Other/,
        },
      ),
    );
    await screen.findByRole("heading", { name: "Other" });
    expect(catalogue().getByText("Page 2 of 4")).toBeVisible();
    // Membership follows the selected Collection.
    await user.click(catalogue().getByRole("button", { name: "Previous" }));
    expect(catalogue().getAllByText("Member")).toHaveLength(1);
  });
});

describe("the same editor for Ninjas", () => {
  it("shows Collections, Members and the Ninja catalogue with its Role filter and paging", async () => {
    store = [collection(5, "NINJA", "Tank")];
    const user = userEvent.setup();
    render(<Harness />);
    await user.click(await screen.findByRole("button", { name: /Tank/ }));
    await screen.findByRole("heading", { name: "Available Ninjas (12)" });
    expect(catalogue().getByText("Page 1 of 2")).toBeVisible();
    await user.selectOptions(catalogue().getByLabelText("Role"), "SUPPORT");
    expect(
      screen.getByRole("heading", { name: "Available Ninjas (6 of 12)" }),
    ).toBeVisible();
    expect(catalogue().queryByText(/Page \d of \d/)).toBeNull();
    await user.click(catalogue().getByRole("button", { name: "Add Ninja 02" }));
    await waitFor(() =>
      expect(
        region("Tank").getByRole("heading", { name: "Members (1)" }),
      ).toBeVisible(),
    );
    expect(calls("add_collection_member")[0][1]).toEqual({
      id: 5,
      member: { content_id: "ninja:n02", stage_policy: null },
    });
  });
});
