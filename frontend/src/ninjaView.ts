import type {
  BuildContribution,
  ComposedConditional,
  ComposedContribution,
  FormationEvaluation,
  NinjaBuild,
  NinjaBuildIssue,
  SummaryGroup,
} from "./api";

/**
 * What the shared Ninja editor and its results read: one Ninja's configuration and the contributions
 * it RECEIVES, as Rust computed them. The single-Ninja build and a Formation member both produce
 * it, so the editor never knows which host it is in. These adapters only rename and select; they
 * never add, compare or convert a contribution.
 */
export interface SummaryRow extends BuildContribution {
  /** Positions in `NinjaBuildView.ledger` of the contributions this row aggregates. */
  ledger_indices: number[];
  /** Formation only: the same row split by source (own first, then each ally). */
  groups?: SummaryGroup[];
}
export interface LedgerRow extends ComposedContribution {
  /** Formation only. */
  source_member_name?: string;
  scope?: "OWN" | "FORMATION";
}
export interface ViewConditional extends ComposedConditional {
  /** Formation only: the member's own pending effect, or an ally's aimed at allies. */
  scope?: "OWN" | "ALLY";
  source_member_name?: string;
}
export interface ViewImmunity {
  mechanic_id: string;
  mechanic: string;
  value: number | null;
  source: string;
  scope?: "OWN" | "FORMATION";
  source_member_name?: string;
}
export interface NinjaBuildView {
  defensive_equivalences?: NinjaBuild["defensive_equivalences"];
  /** Whether the Ninja is alone (`NINJA`) or one member among others (`FORMATION`). */
  context: "NINJA" | "FORMATION";
  status: NinjaBuild["status"];
  issues: NinjaBuildIssue[];
  ninja: NinjaBuild["ninja"];
  equipment: NinjaBuild["equipment"];
  accessories: NinjaBuild["accessories"];
  summary: SummaryRow[];
  ledger: LedgerRow[];
  conditional_effects: ViewConditional[];
  immunities: ViewImmunity[];
  unresolved_stats: NinjaBuild["unresolved_stats"];
  warnings: string[];
  /** The engine's own result, shown as it is in Technical. */
  technical?: unknown;
  /** When `technical` is not part of the answer: asks Rust for it, once the user wants it. */
  loadTechnical?: () => Promise<unknown>;
}

export function viewOfNinjaBuild(build: NinjaBuild): NinjaBuildView {
  return {
    context: "NINJA",
    defensive_equivalences: build.defensive_equivalences,
    status: build.status,
    issues: build.issues,
    ninja: build.ninja,
    equipment: build.equipment,
    accessories: build.accessories,
    summary: build.summary.map((row, i) => ({
      ...row,
      ledger_indices: build.raw?.summary?.[i]?.ledger_indices ?? [],
    })),
    ledger: build.ledger,
    conditional_effects: build.conditional_effects,
    immunities: build.immunities,
    unresolved_stats: build.unresolved_stats,
    warnings: build.warnings,
    technical: build.raw,
  };
}

/** The read result of one member of an evaluated Formation; absent until Rust answered for it. */
export function viewOfFormationMember(
  evaluation: FormationEvaluation,
  memberId: number,
  loadTechnical?: () => Promise<unknown>,
): NinjaBuildView | undefined {
  const member = evaluation.members.find((m) => m.member_id === memberId);
  if (!member) return undefined;
  const pending = (id: number, scope: "OWN" | "ALLY"): ViewConditional[] => {
    const p = evaluation.pending.find((q) => q.id === id);
    return p
      ? [
          {
            id: String(p.id),
            origin: p.origin,
            provenance: p.provenance,
            source: p.source,
            support: p.support,
            timing: p.timing,
            reasons: p.reasons,
            rows: p.rows,
            scope,
            source_member_name: p.source_member_name,
          },
        ]
      : [];
  };
  return {
    context: "FORMATION",
    status: member.status,
    issues: member.issues,
    defensive_equivalences: member.defensive_equivalences,
    ninja: member.ninja,
    equipment: member.equipment,
    accessories: member.accessories,
    summary: member.summary,
    ledger: member.ledger,
    conditional_effects: [
      ...member.own_pending.flatMap((id) => pending(id, "OWN")),
      ...member.ally_pending.flatMap((id) => pending(id, "ALLY")),
    ],
    immunities: member.immunities,
    unresolved_stats: member.unresolved_stats,
    warnings: member.warnings,
    technical: member.technical,
    loadTechnical,
  };
}
