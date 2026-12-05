import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { emptyFormation, type ManualFormation, type MemberSource } from "./api";
import { CombatInventory } from "./CombatInventory";
import { CombatAbilities } from "./CombatAbilities";
import {
  evaluateFormation,
  ninjas,
  optionsOf,
  replaceMember,
  startingBuild,
} from "./formationFixtures";
import { setLocale } from "./i18n";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (s: string) => s,
}));

it("uses the incoming ninja's chosen awakening and keeps browsing abilities independent of combat", async () => {
  setLocale("en");
  const formation = emptyFormation();
  const build = startingBuild(ninjas[0].id);
  build.profile.awakening_stage = "AW2";
  formation.members[0] = { member_id: 1, build };
  formation.next_member_id = 2;
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    const request = args as {
      characterId: string;
      formation: ManualFormation;
      memberId: number;
      source: MemberSource;
    };
    switch (command) {
      case "get_ninja_options":
        return optionsOf(request.characterId);
      case "evaluate_formation":
        return evaluateFormation(request.formation);
      case "replace_formation_member":
        return replaceMember(
          request.formation,
          request.memberId,
          request.source,
        );
      case "get_equipment_builder_options":
      case "get_accessory_builder_options":
        return { pieces: [], sets: [] };
      case "get_ninja":
        return {
          player: {
            prose: [
              ["Talent", "", "Base talent"],
              ["Talent Awakening", "AW1", "Offensive talent"],
              ["Talent Awakening", "AW2", "Defensive talent"],
              ["Skill", "", "Skill description"],
              ["Skill Awakening", "AW1", "Awakened skill"],
              ["Normal Attack", "", "Normal strike"],
            ].map(([heading, stage, text]) => ({
              awakening_stage: stage || undefined,
              heading,
              name: heading + " name",
              note: "Technical note",
              original: { text, language: "en", provenance: "Catalogue" },
            })),
          },
        };
      default:
        throw Error(command);
    }
  });
  const apply = vi.fn();
  const dialog = render(
    <CombatInventory
      formation={formation}
      startId={1}
      nextMemberId={2}
      catalogue={ninjas}
      rival
      onClose={() => {}}
      onApply={apply}
    />,
  );
  fireEvent.click(screen.getByRole("button", { name: "Ninja" }));
  fireEvent.click(screen.getByRole("button", { name: /Kamado Nezuko/ }));
  const picker = screen.getByRole("combobox", { name: "Awakening" });
  const useNinja = screen.getByRole("button", { name: "Use this ninja" });
  await waitFor(() => expect(picker).toBeEnabled());
  expect(picker).toHaveValue("");
  expect(useNinja).toBeDisabled();
  fireEvent.change(picker, { target: { value: "AW1" } });
  const [current, candidate] = screen
    .getByRole("dialog")
    .querySelectorAll<HTMLElement>(".ci-work > section");
  expect(await within(candidate).findByText("Offensive talent")).toBeVisible();
  expect(within(current).getByText("Base talent")).toBeVisible();
  fireEvent.click(
    within(candidate).getByRole("button", { name: "Skill · AW1" }),
  );
  expect(within(candidate).getByText("Awakened skill")).toBeVisible();
  expect(within(current).queryByText("Awakened skill")).toBeNull();
  fireEvent.click(
    within(current).getByRole("button", { name: "Change awakening" }),
  );
  fireEvent.change(
    within(current).getByRole("combobox", { name: "Awakening" }),
    { target: { value: "AW1" } },
  );
  expect(await within(current).findByText("Offensive talent")).toBeVisible();
  expect(within(candidate).getByText("Awakened skill")).toBeVisible();
  expect(screen.queryByText("Technical note")).toBeNull();
  fireEvent.click(useNinja);
  const confirm = screen.getByRole("button", { name: "Apply to combat" });
  await waitFor(() => expect(confirm).toBeEnabled());
  fireEvent.click(confirm);
  const incoming = apply.mock.calls[0][0].members[0].build.profile;
  expect(incoming).toMatchObject({
    character_id: ninjas[1].id,
    awakening_stage: "AW1",
  });
  expect(build.profile.awakening_stage).toBe("AW2");
  dialog.unmount();
  render(
    <CombatAbilities characterId={incoming.character_id} isMain={false} />,
  );
  expect(await screen.findByText("Base talent")).toBeVisible();
  for (const [label, text] of [
    ["Skill", "Skill description"],
    ["Normal attack", "Normal strike"],
    ["Talent · AW2", "Defensive talent"],
  ]) {
    fireEvent.click(screen.getByRole("button", { name: label }));
    expect(screen.getByText(text)).toBeVisible();
    expect(screen.queryByText("Base talent")).toBeNull();
  }
  expect(screen.queryByRole("combobox")).toBeNull();
  expect(screen.queryByText("Catalogue")).toBeNull();
});
