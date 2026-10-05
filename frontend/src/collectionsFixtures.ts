import type { ResolvedPool, SourceInfo } from "./collectionsApi";

/** What Rust answers for the whole catalogue, for tests that do not care about Collections. */
export const allInfo = (label: string): SourceInfo => ({
  kind: "ALL",
  collection_id: null,
  collection_name: null,
  label,
  members_total: 0,
  members_usable: 0,
  unusable: [],
  entities: [],
  entity_count: 0,
  candidate_count: 0,
  compositions: [],
});
export const allPool = (label = "All Equipment"): ResolvedPool => ({
  frozen: { type: "ALL" },
  info: allInfo(label),
});

export const collectionPool = (label = "Collection: Owned"): ResolvedPool => ({
  frozen: { type: "SETS", sets: [{ set_id: "set:owned", stages: ["R1"] }] },
  info: {
    ...allInfo(label),
    kind: "COLLECTION",
    collection_id: 7,
    collection_name: "Owned",
    members_total: 2,
    members_usable: 1,
    candidate_count: 6,
    entity_count: 1,
    entities: ["set:owned"],
    compositions: [[6]],
    unusable: [{ content_id: "set:missing", name: null, reason: "Missing" }],
  },
});
