/** Collections / Generation Pools texts. They are spread into the English resources. */
export const collections = {
  // View.
  Collections: "Collections",
  coEyebrow: "LIBRARY / GENERATION POOLS",
  coIntro:
    "A Collection is a list you keep of the Ninjas, Equipment sets or Accessory sets that may take part in Generator searches. It is not a Saved Loadout: it holds no build, no pieces and no quantities.",
  coNotice:
    "A Collection only restricts the candidates a Generator starts from. Criteria, compositions, scopes and every other filter still apply to them, and a search keeps the candidates it started with even if you edit the Collection afterwards.",
  coDomains: "Collection domain",
  coDomainNINJA: "Ninjas",
  coDomainEQUIPMENT: "Equipment",
  coDomainACCESSORY: "Accessories",
  coList: "Collections",
  coListLabel: "Collection list",
  coListEmpty: "No Collections of this kind yet",
  coListEmptyHint:
    "Create one, then add members from here or from the Library. Generators keep working with All while there are none.",
  coUnavailable:
    "Collections could not be read. The Generators still work with All.",
  coNew: "New Collection",
  coNewTitle: "New Collection",
  coNewIntro:
    "The name must be different from the other Collections of the same kind; capitalization does not count.",
  coCreate: "Create",
  coRename: "Rename",
  coRenameTitle: "Rename Collection",
  coDelete: "Delete",
  coDeleteTitle: "Delete Collection",
  coDeleteBody:
    "Delete “{name}”? Its {count} memberships are removed. Searches that already started keep the candidates they started with. This cannot be undone.",
  coUsable: "{usable}/{total} usable",
  coUsableTitle:
    "Members the current catalogue can use / members saved in the Collection",
  coNoSelection: "Select a Collection to see its members",
  coMembers: "Members",
  coMembersEmpty: "This Collection has no members",
  coRemoveMember: "Remove {name}",
  coRemove: "Remove",
  coPolicy: "Stages of {name}",
  coPolicyAll: "All registered stages",
  coPolicyExact: "Only {stage}",
  coPolicyHint:
    "Equipment and Accessories join as whole sets. “Only R1” means exactly that stage, not that one and the earlier ones.",
  coAddShort: "Add",
  coErrPoolEmpty: "Nothing to search",
  coErrDuplicate: "Name already used",
  coErrInvalid: "The Collection cannot be changed",
  coMissingMember: "Not in the current catalogue",
  coStatusUSABLE: "Usable",
  coStatusMISSING: "Not in the catalogue",
  coStatusSTAGE_UNAVAILABLE: "Stage not registered",
  coStatusNO_CANDIDATES: "No usable piece",
  coKeptNote:
    "Members the catalogue cannot use are kept and ignored by searches; they are used again as soon as a catalogue can resolve them.",
  coCandidatesCount: "{count} candidates",
  coAdd: "Add members",
  coAddSearch: "Search the catalogue",
  coAddButton: "Add {name}",
  coAddStage: "Stages for {name}",
  coAlreadyMember: "Member",
  coNoMatches: "Nothing matches",
  // Add to Collection (Library and Builder surfaces).
  coAddTo: "Add to Collection",
  coAddToSet: "Add set to Collection",
  coAddToTitle: "Add {name} to a Collection",
  coAddToSetNote:
    "The whole set joins the Collection, with the stages you choose, not only this piece. It is not equipped and not saved as a loadout.",
  coAddToNinjaNote:
    "The Ninja joins the Collection. Role, Awakening and Nature stay search settings.",
  coAddToClose: "Close",
  coAddToNone: "No Collections of this kind yet. Create the first one below.",
  coAddToNew: "New Collection name",
  coAddToCreate: "Create and add",
  coAddToIn: "In this Collection",
  coAddToNotIn: "Not in this Collection",
  coAddToRemove: "Remove from {name}",
  coAddToAdd: "Add to {name}",
  coAddToStages: "Stages",
  // Candidate Source selector (Generators).
  coSource: "Candidate source",
  coWholeCatalogue: "the whole catalogue",
  coSourceAll: "All {noun}",
  coSourceCollection: "Collection: {name}",
  coSourceUsable: "{usable}/{total} members usable",
  coSourceCandidates: "{count} candidates",
  coSourceUnusable: "{count} not usable",
  coSourceBlocked:
    "Nothing can be searched from this source: no member of the Collection is usable with the current catalogue.",
  coSourceGone:
    "This Collection no longer exists. Choose another source; nothing is replaced for you.",
  coSourceUseAll: "Use All",
  coSourceLoading: "Reading the Collection…",
  coSourceListFailed:
    "Collections are unavailable; only All can be searched for now.",
  coFrozenPool: "Searched in: {label}",
  coFrozenPoolUsable: "{usable}/{total} members usable when it started",
  coFrozenNote:
    "The candidates were fixed when this search started; changing the Collection does not change it.",
  coNounEquipment: "Equipment",
  coNounAccessories: "Accessories",
  coNounNinjas: "Ninjas",
  coCandidateNinjas: "Ninja source",
  coRole: "Role",
  coRoleAll: "Any role",
  coManual: "Restrict to a manual selection",
  coManualEmpty: "Nothing is selected: there is nothing to search.",
  coManualOutside:
    "{count} selected Ninjas are outside the source or the role and are ignored.",
  coIntersection:
    "Candidates are the Ninjas that satisfy the source, the role and the manual selection together.",
};
