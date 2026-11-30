import {
  emptyFormation,
  type FormationMember,
  type ManualFormation,
} from "./api";
import type { NinjaTab } from "./NinjaBuildEditor";

/**
 * The Formation workspace the app holds for the session (it survives navigating to another view,
 * not a restart). Nothing in it is a mechanic: the Formation is a document of builds, and every
 * rule, number and issue about it comes from Rust.
 */
export interface FormationSession {
  formation: ManualFormation;
  /** The selected member, by identity: never by position, which can change or be reused. */
  selected: number | null;
  /** The open editor tab of each member. */
  tabs: Record<number, NinjaTab>;
  /**
   * The document epoch. A new one starts with every New and every Load, so that a late answer that
   * belongs to another document (an evaluation, a save, a chooser) is recognised and ignored.
   */
  epoch: number;
  /** The saved document the workspace is bound to, if any. */
  document: {
    id: number | null;
    name: string | null;
    /** What was last saved or loaded, as `persistKey`; `null` for a document never saved. */
    baseline: string | null;
  };
}
export const emptyFormationSession = (): FormationSession => ({
  formation: emptyFormation(),
  selected: null,
  tabs: {},
  epoch: 1,
  document: { id: null, name: null, baseline: null },
});
export type FormationUpdate = (
  change: (s: FormationSession) => FormationSession,
) => void;

const members = (formation: ManualFormation): FormationMember[] =>
  formation.members.flatMap((m) => m ?? []);

/**
 * What a saved Formation stores: members with identity and position, builds by value. Selection,
 * tabs, choosers and the identity counter are not part of the document and never make it dirty.
 */
export const persistKey = (formation: ManualFormation) =>
  JSON.stringify(formation.members);

export function openFormationSession(
  previous: FormationSession,
  formation: ManualFormation,
  saved?: { id: number; name: string },
): FormationSession {
  const next = emptyFormationSession();
  return {
    ...next,
    epoch: previous.epoch + 1,
    formation,
    selected: formation.members.find((m) => m !== null)?.member_id ?? null,
    document: saved
      ? { id: saved.id, name: saved.name, baseline: persistKey(formation) }
      : next.document,
  };
}
/**
 * What a re-evaluation depends on: each member's identity and build, not its position. Reordering,
 * selecting, renaming and saving leave it unchanged, so none of them evaluates anything.
 */
export const mechanicalKey = (formation: ManualFormation) =>
  JSON.stringify(
    members(formation)
      .map((m) => [m.member_id, m.build] as const)
      .sort((a, b) => a[0] - b[0]),
  );
export const occupied = (formation: ManualFormation) =>
  members(formation).length;

/** The workspace differs from what was last saved or loaded (or holds work never saved). */
export function isDirty(session: FormationSession) {
  const now = persistKey(session.formation);
  return session.document.baseline === null
    ? occupied(session.formation) > 0
    : now !== session.document.baseline;
}
export const memberOf = (formation: ManualFormation, id: number | null) =>
  id === null
    ? undefined
    : formation.members.find((m) => m !== null && m.member_id === id) ||
      undefined;
export const positionOf = (formation: ManualFormation, id: number) =>
  formation.members.findIndex((m) => m !== null && m.member_id === id);
