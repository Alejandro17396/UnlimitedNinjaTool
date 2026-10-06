import { invoke } from "@tauri-apps/api/core";

/**
 * Collections / Generation Pools. A Collection is the user's persistent choice of which Ninjas,
 * Equipment sets or Accessory sets may take part in Generator searches. It is NOT a Saved Loadout
 * (a concrete build) and holds no pieces or quantities: for Equipment and Accessories the unit is
 * the SET, with a stage policy. Rust resolves every Collection against the current catalogue and
 * freezes the pool a search used; these are only shapes and calls.
 */
export type CollectionDomain = "NINJA" | "EQUIPMENT" | "ACCESSORY";

/**
 * Which stages of a set a membership allows. `EXACT_STAGE` is exactly that stage (never "up to"
 * it); `ALL_REGISTERED_STAGES` is every stage the catalogue registers for the set today.
 */
export type StagePolicy =
  { type: "ALL_REGISTERED_STAGES" } | { type: "EXACT_STAGE"; stage: string };

export interface CollectionMemberInput {
  content_id: string;
  /** Absent for a Ninja; always present for a set. */
  stage_policy?: StagePolicy | null;
}
/** `USABLE`, or why the current catalogue cannot use the saved member. */
export type MemberStatus =
  "USABLE" | "MISSING" | "ARCHIVED" | "STAGE_UNAVAILABLE" | "NO_CANDIDATES";
export interface CollectionMember {
  content_id: string;
  /** The name the current catalogue gives it; null when it is not there. */
  name: string | null;
  portrait_id: string | null;
  stage_policy: StagePolicy | null;
  registered_stages: string[];
  usable_stages: string[];
  status: MemberStatus;
  issue: string | null;
  candidate_count: number;
}
export interface Collection {
  id: number;
  domain: CollectionDomain;
  name: string;
  created_at: string;
  updated_at: string;
  member_count: number;
  /** Members the current catalogue can use: the `8` of `8/10`. */
  usable_count: number;
  members: CollectionMember[];
}
/** What a Collection of the domain can contain today. */
export interface CandidateEntity {
  content_id: string;
  name: string;
  portrait_id: string | null;
  detail: string;
  /** Typed Role / Combat Type of a Ninja (the picker's simple filters); null for sets. */
  role_code: string | null;
  combat_type_code: string | null;
  /** Registered stages in progression order (empty for Ninjas). */
  stages: string[];
}

/** Where a search takes its candidates from. `All` is the default and the behaviour as ever. */
export type CandidateSource =
  { type: "ALL" } | { type: "COLLECTION"; id: number };
export const ALL_SOURCE: CandidateSource = { type: "ALL" };
export const sameSource = (a: CandidateSource, b: CandidateSource) =>
  a.type === b.type &&
  (a.type !== "COLLECTION" || (b.type === "COLLECTION" && a.id === b.id));

export interface UnusableMember {
  content_id: string;
  name: string | null;
  reason: string;
}
/** What a source resolves to; for a frozen search it is only presentation. */
export interface SourceInfo {
  kind: "ALL" | "COLLECTION" | "FROZEN";
  collection_id: number | null;
  collection_name: string | null;
  label: string;
  members_total: number;
  members_usable: number;
  unusable: UnusableMember[];
  /** The Ninjas or sets that take part. */
  entities: string[];
  entity_count: number;
  candidate_count: number;
  /** Ways to divide the six Equipment slots between the sets of the pool (Equipment only). */
  compositions: number[][];
}
/** The pool a search froze: send `frozen` back with every later request of that search. */
export type FrozenPool =
  | { type: "ALL" }
  | { type: "SETS"; sets: { set_id: string; stages: string[] }[] };
export interface ResolvedPool {
  frozen: FrozenPool;
  info: SourceInfo;
}
/** The pool a Maximum is calculated over (externally tagged, as Rust reads it). */
export type MaximumPool =
  "ALL" | { COLLECTION: { id: number } } | { FROZEN: { pool: FrozenPool } };
export const maximumPoolOf = (source: CandidateSource): MaximumPool =>
  source.type === "COLLECTION" ? { COLLECTION: { id: source.id } } : "ALL";

/** Whether a described source can be searched at all (otherwise Generate stays blocked). */
export const searchable = (info: SourceInfo | undefined) =>
  !!info && info.candidate_count > 0 && info.members_usable > 0;

export const collectionsApi = {
  list: (domain?: CollectionDomain) =>
    invoke<Collection[]>("list_collections", { domain: domain ?? null }),
  get: (id: number) => invoke<Collection>("get_collection", { id }),
  create: (domain: CollectionDomain, name: string) =>
    invoke<Collection>("create_collection", { domain, name }),
  rename: (id: number, name: string) =>
    invoke<Collection>("rename_collection", { id, name }),
  remove: (id: number) => invoke<void>("delete_collection", { id }),
  addMember: (id: number, member: CollectionMemberInput) =>
    invoke<Collection>("add_collection_member", { id, member }),
  setPolicy: (id: number, contentId: string, policy: StagePolicy) =>
    invoke<Collection>("set_collection_member_policy", {
      id,
      contentId,
      stagePolicy: policy,
    }),
  removeMember: (id: number, contentId: string) =>
    invoke<Collection>("remove_collection_member", { id, contentId }),
  candidates: (domain: CollectionDomain) =>
    invoke<CandidateEntity[]>("list_collection_candidates", { domain }),
  describe: (domain: CollectionDomain, source: CandidateSource) =>
    invoke<SourceInfo>("describe_candidate_source", { domain, source }),
};
