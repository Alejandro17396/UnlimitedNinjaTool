import type {
  ComparisonResponse,
  CoverageTerms,
  FormationVisualMember,
} from "./comparisonApi";
import { ComparisonPagination } from "./ComparisonPagination";
import { Disclosure, SourceRules, statName } from "./FormationBreakdown";
import { pairNames } from "./comparisonPresentation";
import { t } from "./i18n";
import { displayLabel } from "./i18n/presentation";

const reasons = {
  RANKING_SELECTOR: "fcRankPending",
  RANDOM_SELECTOR: "fcRandomPending",
  QUANTITY_SELECTION: "fcQuantityPending",
  ACTION_NOT_EVALUATED_STATICALLY: "cmpRecordedOnly",
  UNSUPPORTED_STAT_ACTION: "fcUnsupportedAction",
  CALCULATION_SUPPORT_NONE: "fcUnsupportedAction",
  UNSUPPORTED_EXTENSION: "fcUnsupportedAction",
  RESOLUTION_TIMING: "fcTimingPending",
  SCENARIO_LIFETIME: "fcLifetimePending",
  SCENARIO_OR_UNSUPPORTED_CONDITION: "fcConditionPending",
  CHANCE: "fcChancePending",
  CONDITIONS: "condition",
  CONDITIONAL: "condition",
} as const;
export const reasonText = (reason: string) =>
  reason in reasons
    ? t(reasons[reason as keyof typeof reasons])
    : displayLabel(
        reason.toUpperCase() === reason
          ? reason
              .toLowerCase()
              .replaceAll("_", " ")
              .replace(/\b\w/g, (c) => c.toUpperCase())
          : reason,
      );

export function FormationPending({ result }: { result: ComparisonResponse }) {
  const names = pairNames(result.a!, result.b!);
  return (
    <div className="comparison-columns">
      {(["a", "b"] as const).map((side) => {
        const item = result[side]!,
          context = item.formation!;
        const pending = new Map<string, Set<string>>();
        function collect(terms: CoverageTerms["pending"]) {
          for (const { contribution_ref, restrictions } of terms) {
            const why = restrictions.filter(
              (r) => r !== "raw enemy target; no certified allied basis",
            );
            if (!why.length) continue;
            const set = pending.get(contribution_ref) ?? new Set<string>();
            for (const reason of why) set.add(reason);
            pending.set(contribution_ref, set);
          }
        }
        const coverage = result.formation?.coverage;
        for (const group of [
          ...(coverage?.allies ?? []),
          ...(coverage?.enemies ?? []),
        ])
          collect(group[side].pending);
        for (const member of context.applied) collect(member.qualified_terms);
        const actions = context.source_registry.flatMap((o) =>
          o.terms.flatMap((term) => {
            const why = pending.get(term.contribution_ref);
            if (!why) return [];
            const m = (item.metadata.members as FormationVisualMember[]).find(
              (m) => m.member_id === o.source_member_id,
            );
            const raw = term.raw_action;
            return [
              {
                ref: term.contribution_ref,
                name: m?.name ?? o.source_actor.character_id,
                action: raw.stat_id
                  ? statName(String(raw.stat_id), result.stat_labels)
                  : displayLabel(
                      String(
                        raw.mechanic_id ?? raw.status_id ?? raw.type,
                      ).replaceAll("_", " "),
                    ),
                why: [...why],
                o,
                term,
              },
            ];
          }),
        );
        return (
          <section key={side}>
            <Disclosure
              label={
                names[side] +
                " · " +
                t("fcPendingActions") +
                " (" +
                actions.length +
                ")"
              }
            >
              <ComparisonPagination
                items={actions}
                reset={item.selection.captured_at}
                label={t("fcPendingActions")}
              >
                {(page) =>
                  page.map((p) => (
                    <article key={p.ref} className="fc-source">
                      <b>
                        {p.name} · {p.action}
                      </b>
                      <span>{p.why.map(reasonText).join(" · ")}</span>
                      <Disclosure label={t("cmpRules")}>
                        <SourceRules
                          item={item}
                          labels={result.stat_labels}
                          source={{
                            occurrence_ref: p.o.occurrence_ref,
                            contribution_ref: p.ref,
                            source_member_id: p.o.source_member_id,
                            ability: p.o.ability,
                            target: p.o.effect.target,
                            original_action: p.term.raw_action,
                            projection: p.term.projection,
                            effect: p.o.effect,
                          }}
                        />
                      </Disclosure>
                    </article>
                  ))
                }
              </ComparisonPagination>
            </Disclosure>
          </section>
        );
      })}
    </div>
  );
}
