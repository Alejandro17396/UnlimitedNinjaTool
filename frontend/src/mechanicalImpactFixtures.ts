import type {
  EvidenceWitness,
  EvidenceRecipientMode,
  ImpactActor,
  ImpactMetric,
  MechanicalImpactEvidence,
  RecipientEvidence,
} from "./strategicApi";

const metrics: ImpactMetric[] = [
  "DR_AIR_DEFENSIVE",
  "FINAL_DAMAGE_DEFENSIVE",
  "ANTI_CONTROL",
  "HP_SURVIVABILITY",
  "DR_AIR_OFFENSIVE",
  "FINAL_DAMAGE_OFFENSIVE",
];
const actor = (id: string, role: string, nature: string): ImpactActor => ({
  actor_id: id,
  character_id: id,
  team: "player",
  role,
  nature,
  character_group_ids: [],
  is_main_character: false,
  active: true,
  alive: true,
});
const witness = (recipient: ImpactActor, cc: number): EvidenceWitness => ({
  context: { recipient, opponent: null },
  equivalent_recipients: [recipient],
  requirements: [
    {
      atom: 1,
      description: "All allies including self; Natures: Fire, Earth, Thunder",
    },
  ],
  metrics: metrics.map((metric) => ({
    metric,
    value: metric === "ANTI_CONTROL" ? cc : 0,
    basis: "NOMINAL_APPLICABLE_SEGMENT_POINTS",
    channel: null,
    state: "NOMINAL",
    reason: "Nominal kit contribution, not realized battle outcome.",
    parts:
      metric === "ANTI_CONTROL"
        ? [
            ...(recipient.actor_id === "ninja:madara"
              ? [
                  {
                    atom: 0,
                    component: "RECEIVED_CC_RESISTANCE",
                    signed_shift: 45,
                    restrictions: [],
                  },
                ]
              : []),
            {
              atom: 1,
              component: "RECEIVED_CC_RESISTANCE",
              signed_shift: 25,
              restrictions: [],
            },
          ]
        : [],
  })),
  attack_defense: [],
  robustness: [],
  excluded: [{ atom: 2, reason: "NOT_SIMULTANEOUS" }],
});
const recipient = (
  mode: EvidenceRecipientMode,
  w: EvidenceWitness,
): RecipientEvidence => ({
  mode,
  state: "NOMINAL",
  reason: "Independent maxima",
  witnesses: [w],
  maxima: metrics.map((metric) => ({
    metric,
    value:
      metric === "ANTI_CONTROL"
        ? w.metrics.find((m) => m.metric === metric)!.value
        : 0,
    witness_indices: [0],
    natures:
      metric === "ANTI_CONTROL"
        ? ["FIRE", "EARTH", "THUNDER"]
        : ["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"],
    nature_independent_value:
      mode === "SELF_ONLY" ? (metric === "ANTI_CONTROL" ? 45 : 0) : null,
    within_role:
      mode === "SELF_ONLY" && metric === "ANTI_CONTROL"
        ? {
            value: 70,
            role: "SUPPORT",
            rank_first: 1,
            rank_last: 1,
            total_candidates: 38,
          }
        : null,
    rank_omission_reason: "No comparable role reference",
  })),
});
export const mechanicalFixture: MechanicalImpactEvidence = {
  model_version: "ninja-impact-evidence-v1",
  catalogue: "pack@1+r9",
  source: { id: "ninja:madara", name: "Madara", kind: "NINJA" },
  stage: "AW1",
  catalogue_names: { "ninja:madara": "Madara", "ninja:neji": "Neji" },
  nature_policy: { mode: "BEST_COMPATIBLE" },
  opponent_policy: "UNSPECIFIED",
  opponent_policy_provisional: true,
  contribution_tier: "BASE",
  counted_contribution:
    "Only simultaneous STATIC/FORMATION atoms. Conditional/Event excluded even in Potential.",
  scope_note:
    "Current Profiles still uses legacy search; choose Mechanical Impact for recipient-based discovery with general opponent coverage.",
  atoms: [45, 25, 50].map((value, i) => ({
    atom: {
      provenance: {
        effect_id: `effect:${i}`,
        action_index: 0,
        source_text: `Source ${i}`,
      },
      recipients: {},
      availability: {},
      signal: {},
    },
    display: {
      axis: "CC_RES",
      axis_label: "CC Resistance",
      signal: i === 2 ? "Conditional AIR" : "CC Resistance",
      value,
      recipients: i === 1 ? "Fire / Earth / Thunder allies" : "Self",
      availability: i === 2 ? "CONDITIONAL" : i === 1 ? "FORMATION" : "STATIC",
      availability_note: i === 2 ? "Lowest HP ally" : undefined,
      unit: "Talent",
      source: `Source ${i}`,
    },
  })),
  self_evidence: recipient(
    "SELF_ONLY",
    witness(actor("ninja:madara", "SUPPORT", "FIRE"), 70),
  ),
  ally_evidence: recipient(
    "ALLIES",
    witness(actor("ninja:neji", "SUPPORT", "FIRE"), 25),
  ),
  pairs: [
    {
      mode: "SELF_AND_ALLY",
      metric: "ANTI_CONTROL",
      self_witness: 0,
      ally_witness: 0,
      reason: "Same opponent, independent values",
    },
  ],
  opponent_scenarios: [],
  not_evaluated: [],
  diagnostics: {
    elapsed_ms: 10,
    ally_resolution_ms: 5,
    catalogue_recipients: 80,
    compatible_recipients: 80,
    recipient_contexts_examined: 480,
    recipient_contexts_projected: 6,
    ally_context_groups: 2,
    opponent_contexts_examined: 0,
    opponent_scenario_groups: 0,
  },
};
