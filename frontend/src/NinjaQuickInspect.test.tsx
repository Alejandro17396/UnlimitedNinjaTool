import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { NinjaQuickInspect } from "./NinjaQuickInspect";
import { PopoverProvider } from "./PopoverProvider";
import { setLocale } from "./i18n";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
  convertFileSrc: (s: string) => s,
}));
afterEach(() => vi.useRealTimers());
it("loads prose lazily after hover delay, cancels a passing hover and supports a pinned interactive panel", async () => {
  setLocale("en");
  vi.useFakeTimers();
  vi.mocked(invoke).mockImplementation(async (command) =>
    command === "get_ninja"
      ? {
          player: {
            prose: [
              {
                heading: "Talent",
                name: "Recorded Talent",
                original: {
                  text: "Original talent",
                  language: "en",
                  provenance: "Catalogue",
                },
                note: null,
              },
            ],
          },
        }
      : { talent: [], removed_groups: [], pending_patches: 0 },
  );
  render(
    <PopoverProvider>
      <NinjaQuickInspect
        member={{
          member_id: 3,
          name: "Ninja",
          character_id: "ninja:fixture",
          asset_id: null,
          role: "SUPPORT",
          profile: {
            character_id: "ninja:fixture",
            nature: "FIRE",
            awakening_stage: "R3",
          },
        }}
      />
    </PopoverProvider>,
  );
  const trigger = screen.getByRole("button", { name: "Inspect Ninja: Ninja" });
  fireEvent.mouseEnter(trigger);
  await act(async () => {
    vi.advanceTimersByTime(249);
  });
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.mouseLeave(trigger);
  await act(async () => {
    vi.advanceTimersByTime(500);
  });
  expect(invoke).not.toHaveBeenCalled();
  fireEvent.mouseEnter(trigger);
  await act(async () => {
    vi.advanceTimersByTime(250);
  });
  expect(screen.getByText("Original talent")).toBeVisible();
  expect(invoke).toHaveBeenCalledWith("get_resolved_ninja", {
    characterId: "ninja:fixture",
    awakeningStage: "R3",
  });
  fireEvent.click(trigger);
  fireEvent.mouseLeave(trigger);
  await act(async () => {
    vi.advanceTimersByTime(500);
  });
  expect(
    screen.getByRole("region", { name: "Inspect Ninja: Ninja" }),
  ).toBeVisible();
  fireEvent.keyDown(document, { key: "Escape" });
  expect(
    screen.queryByRole("region", { name: "Inspect Ninja: Ninja" }),
  ).toBeNull();
});
