import type {
  ComparisonItem,
  Differences,
  SemanticFact,
} from "./comparisonApi";
import type { EffectRow } from "./api";
import { displayLabel } from "./i18n/presentation";
import { t } from "./i18n";
import {
  documents,
  interpretSetPercentage,
  nameOf,
  record,
  ruleEvidence,
  sameAction,
  sourceEvents,
  type Data,
  type Evidence,
  type Outcome,
} from "./combatEvidence";

export interface CombatEntry {
  text: string;
  context: string;
  evidence?: "ceRule" | "cmpRecordedOnly" | "cmpSeeSource" | "cmpConditional";
  source?: string[];
  gaps?: string[];
  parameters?: string[];
  bonus?: string;
  references?: string[];
  records?: Record<string, Data>;
}
const join = (values: (string | undefined | false)[]) =>
  [...new Set(values.filter(Boolean))].join(" · ");
const human = (s: unknown) => displayLabel(nameOf(s));
const nonempty = (s?: string) =>
  s && !["—", "None", "Not specified", "While source is active"].includes(s)
    ? displayLabel(s)
    : undefined;
const amount = (v?: number) => (v === undefined ? undefined : `${v}%`);
const field = (name: string, value?: string) =>
  value ? `${name} ${value}` : undefined;
const compact = (s: string) => s.toLowerCase().replace(/[^a-z0-9]/g, "");
function targetText(e: Evidence) {
  const {
    side,
    count,
    roles,
    natures,
    selection,
    rank,
    direction,
    includeSelf,
  } = e.target;
  const noun =
    side === "ALLY" ? "allies" : side === "ENEMY" ? "enemies" : undefined;
  const audience =
    selection === "ALL" && noun
      ? displayLabel("All " + noun)
      : selection === "RANDOM" && noun
        ? displayLabel(
            [
              count,
              "random",
              count === 1 ? (side === "ALLY" ? "ally" : "enemy") : noun,
            ]
              .filter((v) => v != null)
              .join(" "),
          )
        : join([
            selection && selection !== "ALL" && human(selection),
            count != null ? String(count) : undefined,
            human(side),
          ]);
  const base = e.targetText
    ? displayLabel(
        e.targetText.includes("_") ? nameOf(e.targetText) : e.targetText,
      )
    : audience;
  return join([
    base,
    roles && human(roles),
    natures && human(natures),
    human(e.target.sex),
    direction && human(direction),
    human(e.target.valueMode),
    rank && human(rank),
    includeSelf === true && t("ceIncludeSelf"),
    includeSelf === false && t("ceExceptSelf"),
  ]);
}
function details(e: Evidence) {
  const d = e.data,
    target = record(d.normalized_selector ?? d.target);
  const lines: string[] = [];
  const put = (key: string, v: unknown) => {
    if (v != null && typeof v !== "object")
      lines.push(join([key, typeof v === "string" ? human(v) : String(v)]));
  };
  put(t("ceTiming"), d.resolution_timing ?? d.timing ?? d.normalized_trigger);
  put(
    t("ceRemoval"),
    d.removal_policy ?? (d.cannot_be_dispelled ? "UNDISPELLABLE" : undefined),
  );
  put(
    t("ceBasis"),
    record(d.normalized_damage).basis ??
      record(d.heal_basis).type ??
      d.damage_basis ??
      d.damage_base ??
      d.basis,
  );
  put(t("ceFrequency"), d.activation_frequency ?? d.activation_scope);
  put(t("ceBasisOwner"), record(d.normalized_damage).basis_owner);
  if (d.additional_punch_attacks_can_qualify === true) lines.push(t("cePunch"));
  if (
    d.implicit_once_per_round_limit === false ||
    d.implicit_per_round_limit === false
  )
    lines.push(t("ceNoRoundLimit"));
  if (d.requires_source_alive === true || d.while_alive === true)
    lines.push(t("ceAlive"));
  if (d.threshold_percent != null || d.every_hp_loss_percent != null)
    lines.push(
      join([
        t("ceHpStep"),
        amount(Number(d.threshold_percent ?? d.every_hp_loss_percent)),
        human(d.threshold_basis ?? d.hp_loss_basis),
      ]),
    );
  if (d.healing_behavior || d.recalculation_policy)
    put(t("ceHealing"), d.healing_behavior ?? d.recalculation_policy);
  if (
    d.roll_semantics &&
    record(d.roll_semantics).independent_roll_per_eligible_target
  )
    lines.push(t("ceIndependent"));
  for (const [key, v] of [
    [
      t("ceRemoval"),
      d.debuff_selection ??
        d.cleanse_quantity ??
        d.buff_count_per_target ??
        d.buff_count ??
        d.debuff_coverage,
    ],
    [
      t("ceDamageType"),
      d.damage_type ?? record(d.normalized_damage).damage_type,
    ],
    [t("ceBasis"), typeof d.heal_basis === "string" ? d.heal_basis : undefined],
    [t("ceFrequency"), d.roll_model ?? d.roll_count],
    [t("ceSelection"), target.selection_time ?? target.wearer_eligibility],
    [t("ceTiming"), d.dot_timing],
  ] as const)
    put(key, v);
  if (d.exclude_uncleansable === true || d.excludes_uncleansable === true)
    lines.push(t("ceRemovableOnly"));
  if (d.magnitude_origin || record(d.intensity).status === "GUIDE_DEFAULT")
    put(t("ceIntensitySource"), d.magnitude_origin ?? "GUIDE_DEFAULT");
  if (target.tie_break) put(t("ceTie"), target.tie_break);
  put(t("ceEmptyPool"), target.empty_pool_behavior ?? target.empty_pool);
  const forced = record(d.forced_action);
  if (forced.action) {
    lines.push(
      join([t("ceFollowUp"), human(forced.action), human(forced.target_side)]),
    );
    if (Array.isArray(forced.offensive_modifiers))
      for (const m of forced.offensive_modifiers.map(record))
        lines.push(
          join([
            human(m.scope),
            field(
              human(m.stat_id),
              typeof m.value === "number" ? amount(m.value) : undefined,
            ),
          ]),
        );
  }
  return lines;
}
function gaps(e: Evidence) {
  const d = e.data,
    sel = record(d.normalized_selector ?? d.target),
    g: string[] = [];
  if (!e.trigger) g.push(t("ceTrigger"));
  if (
    (!e.target.side && !e.targetText && !Array.isArray(d.targets)) ||
    /UNKNOWN|UNSPECIFIED/.test(
      String(sel.status) + " " + String(sel.selector),
    ) ||
    /UNKNOWN/.test(String(d.scope_knowledge_status))
  )
    g.push(t("ceTarget"));
  if (
    e.chance == null &&
    !e.publishedPercentage &&
    !d.chance_not_applicable_reason &&
    !e.trigger?.startsWith("HP_LOSS")
  )
    g.push(t("ceChance"));
  const multipleTargets =
    (e.target.count ?? 0) > 1 ||
    (e.target.selection === "ALL" &&
      ["ENEMY", "ALLY"].includes(e.target.side ?? ""));
  if (
    e.chanceScope === "UNKNOWN" ||
    (e.chance != null && e.chance < 100 && !e.chanceScope && multipleTargets)
  )
    g.push(t("ceRollScope"));
  if (
    e.rounds == null &&
    !e.trigger?.startsWith("HP_LOSS") &&
    d.duration_status !== "WHILE_CONDITION_MET" &&
    !["INSTANT", "PERMANENT"].includes(String(record(d.lifetime).type)) &&
    e.outcomes.some((o) =>
      ["APPLY_STATUS", "MODIFY_STAT", "APPLY_DOT"].includes(o.kind),
    )
  )
    g.push(t("ceDuration"));
  if (sel.tie_break === "UNKNOWN") g.push(t("ceTie"));
  if ((sel.empty_pool_behavior ?? sel.empty_pool) === "UNKNOWN")
    g.push(t("ceEmptyPool"));
  if (d.intensity_required === true && e.outcomes.some((o) => o.value == null))
    g.push(t("ceIntensity"));
  return g;
}
function actionText(o: Outcome, e: Evidence) {
  if (!o.label || (o.kind === "DOCUMENTED" && !o.id && o.value == null))
    return e.clause;
  const coefficient =
    /DAMAGE|HEAL|STRIKE|APPLY_DOT/.test(o.kind) ||
    record(e.data.intensity).role === "DOT_DAMAGE_COEFFICIENT";
  const units = /FURY/.test(o.kind) ? String(o.value) : amount(o.value);
  const label = /STATUS|DOT/.test(o.kind)
    ? t(coefficient ? "ceCoefficient" : "ceIntensity")
    : coefficient
      ? t("ceCoefficient")
      : "";
  return join([
    !label && o.value != null
      ? `${displayLabel(o.label)} ${units}`
      : displayLabel(o.label),
    o.value != null && label ? field(label, units) : undefined,
    o.basis && human(o.basis),
  ]);
}
function conditionContext(e: Evidence, row?: EffectRow) {
  const targets = Array.isArray(e.data.targets)
    ? e.data.targets
        .map(record)
        .map((v) =>
          join([
            human(v.side),
            Array.isArray(v.chakra_natures)
              ? v.chakra_natures.map(human).join(", ")
              : undefined,
            field(
              t("ceCoefficient"),
              typeof v.coefficient_percent === "number"
                ? amount(v.coefficient_percent)
                : undefined,
            ),
          ]),
        )
        .join(" / ")
    : undefined;
  const step = e.data.threshold_percent ?? e.data.every_hp_loss_percent;
  return join([
    human(e.trigger) || nonempty(row?.trigger),
    typeof step === "number" && field(t("ceHpStep"), amount(step)),
    nonempty(
      row?.target
        ?.replace(/\b1 random enemies\b/, "1 random enemy")
        .replace(/\b1 random allies\b/, "1 random ally"),
    ) ||
      targets ||
      targetText(e),
    e.publishedPercentage &&
      `${amount(e.publishedPercentage.value)} ${t("cePublishedUnresolved")}`,
    field(
      t("ceChance"),
      e.chance != null
        ? join([
            amount(e.chance),
            e.chanceScope === "PER_TARGET"
              ? displayLabel("per target")
              : e.chanceScope === "PER_ACTIVATION"
                ? displayLabel("per activation")
                : human(e.chanceScope),
          ])
        : undefined,
    ),
    nonempty(row?.duration) ||
      (e.rounds != null
        ? displayLabel(`${e.rounds} round${e.rounds === 1 ? "" : "s"}`)
        : e.data.duration_status === "WHILE_CONDITION_MET"
          ? t("ceWhileCondition")
          : undefined),
    nonempty(row?.condition),
  ]);
}
function ruleText(row: EffectRow | undefined, o: Outcome, e: Evidence) {
  if (!row) return actionText(o, e);
  if (row.status_help || o.kind === "APPLY_STATUS")
    return join([
      displayLabel(row.effect),
      field(t("ceIntensity"), amount(row.status_help?.magnitude ?? o.value)),
    ]);
  if (o.basis && o.value != null) return actionText(o, e);
  return [displayLabel(row.effect), nonempty(row.value)]
    .filter(Boolean)
    .join(" ");
}
type Rule = {
  entry: CombatEntry;
  source: Data;
  actions: { e: Evidence; used: boolean; gaps: string[] }[];
};
function typed(f: SemanticFact, item: ComparisonItem): Rule | undefined {
  const s = record(f.semantics),
    rows = item.effect_rows[f.lineage] ?? [];
  if (
    s.trigger === "ALWAYS" &&
    !(Array.isArray(s.conditions) && s.conditions.length) &&
    (s.chance == null || s.chance === 100)
  )
    return;
  const actions = (Array.isArray(s.actions) ? s.actions : []).map((a) => {
    const e = ruleEvidence(s, record(a));
    return { e, used: false, gaps: gaps(e) };
  });
  const e = actions[0]?.e ?? ruleEvidence(s, {});
  const src =
    typeof f.source.source_text === "string" ? [f.source.source_text] : [];
  return {
    source: record(f.source.build_source),
    actions,
    entry: {
      evidence: "ceRule",
      text: actions.length
        ? actions
            .map(({ e: part }, i) =>
              join([
                ruleText(rows[i], part.outcomes[0], part),
                part.rounds !== e.rounds && nonempty(rows[i]?.duration),
              ]),
            )
            .join(" · ")
        : displayLabel(f.label),
      context: conditionContext(e, rows[0]),
      parameters: strings(actions.flatMap((a) => details(a.e))),
      source: src,
      gaps: strings(actions.flatMap((a) => a.gaps)),
      references: strings([
        typeof f.source.effect_id === "string" ? f.source.effect_id : f.lineage,
      ]),
      records: { [f.lineage]: s },
    },
  };
}
function docEntry(
  d: Evidence,
  out: Outcome[],
  scope: string,
  src: string[],
): CombatEntry {
  return {
    evidence: "cmpRecordedOnly",
    text:
      out
        .map((o) => actionText(o, d))
        .filter(Boolean)
        .join(" · ") ||
      d.clause ||
      src[0] ||
      t("cmpUnknown"),
    context: conditionContext(d),
    parameters: details(d),
    source: src,
    gaps: gaps(d),
    bonus: scope,
    references: d.locator ? [d.locator] : [],
    records: d.locator ? { [d.locator]: d.data } : undefined,
  };
}
const strings = (xs: (string | undefined)[]) => [
  ...new Set(xs.filter((v): v is string => !!v?.trim())),
];
function matchDocument(
  doc: Evidence,
  rules: Rule[],
  scope: string,
  src: string[],
) {
  const missing: Outcome[] = [];
  for (const outcome of doc.outcomes) {
    const candidates = rules.flatMap((rule) =>
      rule.actions
        .filter((a) => !a.used && sameAction(doc, outcome, a.e))
        .map((action) => ({ rule, action })),
    );
    if (candidates.length !== 1) {
      missing.push(outcome);
      continue;
    }
    const { rule, action } = candidates[0];
    action.used = true;
    action.gaps = gaps({
      ...action.e,
      data: { ...doc.data, ...action.e.data },
      chanceScope: action.e.chanceScope ?? doc.chanceScope,
      rounds: action.e.rounds ?? doc.rounds,
    });
    const n = rule.entry;
    n.gaps = strings(rule.actions.flatMap((part) => part.gaps));
    n.references = strings([...(n.references ?? []), doc.locator]);
    n.source = strings([...(n.source ?? []), ...src]);
    n.parameters = strings([...(n.parameters ?? []), ...details(doc)]);
    if (doc.locator) n.records = { ...n.records, [doc.locator]: doc.data };
    if (
      (Object.keys(doc.target) as (keyof Evidence["target"])[]).some(
        (key) => doc.target[key] != null && action.e.target[key] == null,
      )
    )
      n.parameters.push(
        join([t("cmpRecordedOnly"), t("ceTarget"), targetText(doc)]),
      );
    if (doc.rounds != null && action.e.rounds == null)
      n.parameters.push(
        join([
          t("cmpRecordedOnly"),
          t("ceDuration"),
          displayLabel(`${doc.rounds} round${doc.rounds === 1 ? "" : "s"}`),
        ]),
      );
    if (doc.chanceScope && !action.e.chanceScope)
      n.parameters.push(
        join([
          t("cmpRecordedOnly"),
          t("ceChance"),
          amount(doc.chance),
          human(doc.chanceScope),
        ]),
      );
    if (outcome.value != null && action.e.outcomes[0].value == null)
      n.parameters.push(join([t("cmpRecordedOnly"), actionText(outcome, doc)]));
    n.parameters = strings(n.parameters);
  }
  return missing.length ? docEntry(doc, missing, scope, src) : undefined;
}
function explainsProse(known: Evidence, doc: Evidence) {
  if (
    known.trigger !== doc.trigger ||
    (doc.chance != null &&
      known.chance != null &&
      doc.chance !== known.chance) ||
    (doc.rounds != null &&
      known.rounds != null &&
      doc.rounds !== known.rounds) ||
    (doc.target.side &&
      known.target.side &&
      doc.target.side !== known.target.side) ||
    (doc.target.count != null &&
      known.target.count != null &&
      doc.target.count !== known.target.count)
  )
    return false;
  const words = compact(doc.clause).replaceAll("defence", "defense");
  const aliases: Record<string, string[]> = {
    cc_free: ["immunecontrol", "immunitytocc"],
    position_interchange: ["shieldingstate"],
    heal_forbid: ["forbiddenheal"],
    DEAL_DAMAGE: ["deals", "damage", "dmg"],
    DISPEL_BUFFS: ["dispel"],
    HEAL: ["recover", "heal"],
  };
  return known.outcomes.some((o) => {
    if (
      doc.outcomes[0]?.value != null &&
      o.value != null &&
      o.value !== doc.outcomes[0].value
    )
      return false;
    const name = (o.id ?? "").split(":").pop() ?? "";
    const tokens = [
      name,
      o.label,
      String(known.data.effect_raw ?? ""),
      String(known.data.action_raw ?? ""),
      ...(aliases[name] ?? []),
      ...(aliases[o.kind] ?? []),
    ];
    if (name.endsWith("_defense")) tokens.push("defense");
    return tokens.some((token) => token && words.includes(compact(token)));
  });
}
export function setCombatEffects(
  d: Differences,
  side: "a" | "b",
  item: ComparisonItem,
): CombatEntry[] {
  const rules = d.effects.flatMap((pair) => {
    const f = pair[side],
      r = f && typed(f, item);
    return r ? [r] : [];
  });
  const documentary: CombatEntry[] = [];
  for (const difference of d.bonuses) {
    const f = difference[side],
      s = record(f?.semantics);
    if (!f || s.state !== "ACTIVE") continue;
    const bonus = record(s.active ?? s.bonus);
    const original = d.documentation?.find(
      (x) => x[side]?.lineage === f.lineage,
    )?.[side];
    const prose = record(original?.semantics),
      source = String(prose.source_text ?? bonus.source_text ?? ""),
      display = String(prose.display_text ?? "");
    const build = record(original?.source.build_source);
    const stage = s.effective_stage ?? s.stage ?? bonus.stage;
    const setId = build.set_id ?? s.set_id ?? f.source.set_id;
    const threshold =
      build.threshold ?? bonus.required_pieces ?? (s.category ? 2 : 8);
    const setName =
      Object.values(item.visual_slots ?? {}).find(
        (slot) => slot.set_id === setId,
      )?.set_name ??
      (typeof setId === "string" ? nameOf(setId.split(":").pop()) : undefined);
    const scope = join([
      s.set_id ? setName : undefined,
      displayLabel(f.label),
      s.category ? "2/2" : undefined,
      typeof stage === "string" ? stage : undefined,
    ]);
    const local = rules.filter(
      (r) =>
        r.source.set_id === setId &&
        r.source.threshold === threshold &&
        r.source.stage === stage &&
        (r.source.pair ?? null) === (s.category ?? null),
    );
    for (const rule of local) {
      rule.entry.bonus = scope;
      rule.entry.source = strings([
        ...(rule.entry.source ?? []),
        source || display,
      ]);
    }
    const parsed = documents(bonus.documented_mechanics_json);
    const { malformed } = parsed;
    const interpret = (e: Evidence) =>
      interpretSetPercentage(e, setId, threshold);
    const entries = parsed.entries.map(interpret);
    // The documentary records already own their quoted clause. Only send additional
    // original clauses (including separately parsed outcomes of a compound quote)
    // through the prose fallback. Every documentary action is reconciled below.
    const quotedClauses = new Set(
      entries.map((entry) => compact(entry.clause)),
    );
    const clauses = sourceEvents(source || display)
      .map(interpret)
      .filter((entry) => !quotedClauses.has(compact(entry.clause)));
    for (const doc of entries) {
      const src = strings([doc.clause, source || display]);
      const note = matchDocument(doc, local, scope, src);
      if (note) documentary.push(note);
    }
    for (const doc of clauses) {
      if (
        entries.some((e) => explainsProse(e, doc)) ||
        local.some((r) => r.actions.some((a) => explainsProse(a.e, doc)))
      )
        continue;
      const entry = docEntry(
        doc,
        doc.outcomes,
        scope,
        strings([doc.clause, source || display]),
      );
      if (malformed)
        entry.gaps = strings([...(entry.gaps ?? []), t("ceUnreadable")]);
      documentary.push(entry);
    }
    if (malformed)
      for (const { entry } of local)
        entry.gaps = strings([...(entry.gaps ?? []), t("ceUnreadable")]);
  }
  return [...rules.map((r) => r.entry), ...documentary];
}
