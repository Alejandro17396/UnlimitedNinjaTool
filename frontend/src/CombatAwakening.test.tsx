import { fireEvent, render, screen, waitFor } from "@testing-library/react";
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
            prose: ["AW1", "AW2"].map((stage, i) => ({
              awakening_stage: stage,
              heading: "Talent Awakening",
              name: stage,
              note: null,
              original: {
                text: i === 0 ? "Offensive talent" : "Defensive talent",
                language: "en",
                provenance: "Catalogue",
              },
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
  expect(await screen.findByText("Offensive talent")).toBeVisible();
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
    <CombatAbilities
      characterId={incoming.character_id}
      awakeningStage={incoming.awakening_stage}
      isMain={false}
    />,
  );
  expect(await screen.findByText("Offensive talent")).toBeVisible();
  fireEvent.change(screen.getByRole("combobox"), { target: { value: "1" } });
  expect(screen.getByText("Defensive talent")).toBeVisible();
  expect(screen.getByText("Combat awakening · AW1")).toBeVisible();
});
