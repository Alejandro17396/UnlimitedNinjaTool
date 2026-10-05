/** Formation Builder (M11) texts. They are spread into the English resources. */
export const formation = {
  // View and page.
  FormationBuilder: "Formation Builder",
  fbEyebrow: "BUILDER / FORMATION",
  fbIntro:
    "Compose up to four Ninjas, each with its own Nature, Awakening, Equipment and Accessories, and read what every member receives from the whole Formation. A temporary workspace you can save as a document.",
  fbNotice:
    "Static contributions only, evaluated for the whole Formation together. The Main is informative and takes no part; MEMBER 1-4 is order, not a position. Triggers, chance, random or ranked targets, enemies and every unknown formula stay pending.",
  fbEmpty: "This Formation has no Ninjas",
  fbEmptyHint:
    "Add a Ninja from the catalogue or from a Saved Ninja Build to start. A Formation can have one to four Ninjas and any gear; nothing has to be complete.",
  fbFormationIssues: "Formation issues",
  // Strip.
  fbStrip: "Formation",
  fbMain: "Main",
  fbMainLocked: "Locked",
  fbMainNote:
    "Informative. Not a member: it has no build, creates no actor and is neither a source nor a recipient. It reserves an Assaulter place.",
  fbMemberN: "MEMBER {n}",
  fbMemberLoading: "Loading Ninja…",
  fbMemberGear: "Equipment {equipped}/6 · Accessories {accessories}/8",
  fbMemberEvaluating: "Evaluating…",
  fbSelectMember: "Member {n}: {name}",
  fbMoveEarlier: "Move {name} earlier",
  fbMoveLater: "Move {name} later",
  fbMoveEarlierTip: "Order only: positions are not mechanical",
  fbMoveLaterTip: "Order only: positions are not mechanical",
  fbRemoveLabel: "Remove {name}",
  fbAdd: "Add Ninja",
  fbAddSlot: "+ Add Ninja",
  fbReplaceNinja: "Replace Ninja",
  // Where a Ninja comes from.
  fbSourceAddTitle: "Add a Ninja",
  fbSourceAddHint:
    "Choose where it comes from. From the catalogue it starts with no Nature, no awakening and no gear; from a Saved Ninja Build it is a complete copy and stays unlinked.",
  fbSourceReplaceTitle: "Replace {name}",
  fbSourceReplaceHint:
    "Choose the Ninja that takes its place. Nothing is replaced until you confirm, and you can save the current Ninja first.",
  fbFromCatalogue: "From catalogue",
  fbFromSaved: "From Saved Ninja Build",
  fbPickerTitle: "Saved Ninja Builds",
  fbPickerClose: "Close saved Ninja Builds",
  fbPickerHint:
    "Pick one to add a complete copy of it. The saved build is never changed by editing the Formation.",
  fbPickerAdd: "Add",
  fbPickerAddLabel: "Add {name}",
  // Capacity, replacement and protection.
  fbCannotAddTitle: "{name} cannot be added",
  fbReplaceCandidates:
    "It would fit if one of these members left. Nothing is removed until you choose one:",
  fbReplaceNamed: "Replace {name}…",
  fbNoCandidates:
    "No replacement would make it valid. Check the reasons above.",
  fbReplaceTitle: "Replace {name}?",
  fbReplaceBody:
    "This destroys the Ninja's whole configuration in this Formation: Nature, Awakening, Equipment and Accessories.",
  fbReplaceWithout: "Replace without saving",
  fbReplaceSave: "Save Ninja Build and replace",
  fbRemoveTitle: "Remove {name}?",
  fbRemoveBody:
    "This removes the Ninja and its whole configuration from this Formation: Nature, Awakening, Equipment and Accessories.",
  fbRemoveWithout: "Remove without saving",
  fbRemoveSave: "Save Ninja Build and remove",
  fbSaveNinjaTitle: "Save Ninja Build",
  fbSaveNinjaIntro:
    "Saves {name} as an individual Saved Ninja Build. It does not save the Formation.",
  fbSavedNinjaNotice: "Saved Ninja Build “{name}”.",
  fbSavedOnlyNotice:
    "Saved Ninja Build “{name}”, but the Formation changed meanwhile, so nothing was replaced or removed.",
  fbStaleNotice:
    "The Formation changed while that was being checked, so nothing was changed. Try again.",
  fbUnchangedNotice: "That is the same build; nothing changed.",
  // Formation as a document.
  fbUntitled: "Untitled Formation",
  fbUnsaved: "Unsaved changes",
  fbNew: "New",
  fbOpen: "Saved Formations",
  fbSave: "Save",
  fbSaveAs: "Save As",
  fbSaveNewHint: "Asks for a name and creates a Saved Formation",
  fbSaveTitle: "Save Formation",
  fbSaveIntro:
    "Saves the whole Formation, every member by value. It does not create Saved Ninja Builds.",
  fbSaveAsTitle: "Save Formation as",
  fbSaveAsIntro:
    "Creates another Saved Formation and leaves the original as it is.",
  fbSavedNotice: "Saved Formation “{name}”.",
  fbCreatedNotice: "Created Saved Formation “{name}”.",
  fbSavedElsewhereNotice:
    "Saved Formation “{name}”, but you had already moved to another Formation, so this one is unchanged.",
  fbUseSaveAs: "Use Save As to create a new Saved Formation.",
  fbBoundDeleted:
    "The Saved Formation this one was saved from was deleted. Your work is kept here; use Save As to create a new one.",
  fbNewTitle: "Start a new Formation?",
  fbNewBody:
    "This Formation has changes that were not saved. Starting a new one discards them.",
  fbNewConfirm: "Discard and start new",
  fbLoadTitle: "Replace the current Formation?",
  fbLoadBody:
    "Loading “{name}” replaces this Formation, which has changes that were not saved.",
  fbLoadConfirm: "Replace",
  fbLoadStale:
    "The workspace changed since this Formation was read. Close this and load it again.",
  fbLoadedNotice: "Loaded “{name}” into the Formation Builder.",
  fbDrawerTitle: "Saved Formations",
  fbDrawerClose: "Close Saved Formations",
  fbSearch: "Search saved Formations",
  fbSearchPlaceholder: "Search by Formation or Ninja name",
  fbLoading: "Loading saved Formations...",
  fbSavedEmpty: "No Saved Formations yet.",
  fbNoMatches: "No Saved Formations match your search.",
  fbCurrent: "Open",
  fbLoad: "Load",
  fbLoadLabel: "Load {name}",
  fbMembersOne: "1 Ninja",
  fbMembersMany: "{count} Ninjas",
  fbRenameTitle: "Rename Saved Formation",
  fbDuplicateTitle: "Duplicate Saved Formation",
  fbDeleteBody:
    "Deletes only this Saved Formation. Saved Ninja Builds and Saved Loadouts are never touched, and neither is the Formation open in the workspace.",
  fbAttentionNote:
    "Something it refers to is gone or no longer fits the rules, so it cannot be loaded. It is kept as it was saved; you can still rename, duplicate or delete it.",
  fbAttentionLoadable:
    "It can still be loaded; the points below are reported there.",
  // Errors.
  fbErrInvalid: "The Formation is not valid",
  fbErrMember: "That member is not in the Formation",
  fbShowTechnical: "Show the engine's result",
  // Shared results (a Ninja that is one member among others).
  fbOwn: "Own",
  fbColFrom: "From",
  fbFormationGroup: "Formation · allies",
  fbAllyPending: "Pending effects of allies",
  fbAllyPendingNote:
    "An ally's effect aimed at allies whose selector could choose this Ninja. It is pending: nothing says this Ninja receives it.",
  fbContextHint:
    "Effects that were not applied statically, with the reason: triggers, chance, random or ranked targets, enemies, selections of only some allies, Normal Attack and Skill actions. Nothing is simulated.",
  fbLedgerHint:
    "Every contribution this Ninja receives with who it comes from and its origin: Ninja, Equipment or Accessories. A piece that needs attention is marked where it appears.",
  fbImmunitiesFromAllies: "{count} from allies",
  fbNatureNoOwnEffect:
    "No effect of this Ninja selects targets by Nature. An ally's effect or gear may still choose this Ninja by its Nature.",
} as const;
