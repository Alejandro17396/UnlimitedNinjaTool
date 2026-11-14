import { useEffect, useId, useRef, useState, type ReactNode } from "react";
import { errorMessage, type Category } from "./api";
import { t, tf, type MessageKey, useUiTextState } from "./i18n";
import { Media } from "./Media";
import { Pager } from "./Pager";
import { MechanicalImpact } from "./MechanicalImpact";
import {
  ControlFilters,
  ControlSummary,
  controlHelp,
  controlText,
} from "./ControlDiscovery";
import type { ControlQuery, ControlReport } from "./controlTypes";
import type { MechanicalRequest } from "./mechanicalApi";
import type { GearKind, GearSession } from "./gearApi";
import {
  strategicApi,
  type AtomView,
  type Band,
  type CarrierView,
  type ContributionView,
  type DiscoveryCard,
  type DiscoveryOptions,
  type DiscoveryResponse,
  type EntityKind,
  type Explanation,
  type Lens,
  type ProfileView,
  type StageChoice,
  type StrategicProfile,
  type Tier,
  type NinjaRoleFilter,
} from "./strategicApi";

/**
 * Guided Discovery: "what serves what I am looking for?" for players who do not know every stat.
 * Profiles are dynamic queries of Rust's Strategic Signals Engine over the catalogue; nothing is
 * stored, nothing is a Collection, and nothing is scored here: the view only asks and presents.
 * Advanced Filters in the Library remain the precise tool.
 */
export interface DiscoverySession {
  mechanical?: MechanicalRequest;
  gear?: Partial<Record<GearKind, GearSession>>;
  control?: ControlQuery;
  profiles: StrategicProfile[];
  /** Null until the engine's defaults are known. */
  minBand: Band | null;
  tier: Tier | null;
  stage: StageChoice | null;
  /** Null = every point of view. */
  lens: Lens | null;
  kind: EntityKind;
  role: NinjaRoleFilter;
  page: number;
  selected: { id: string; stage: string } | null;
  response?: DiscoveryResponse;
  /** The request `response` answers (navigating away and back reuses it). */
  answered?: string;
}
export const emptyDiscoverySession = (): DiscoverySession => ({
  profiles: [],
  minBand: null,
  tier: null,
  stage: null,
  lens: null,
  kind: "NINJA",
  role: "ALL",
  page: 0,
  selected: null,
});

const pageSize = 8;
let optionsRequest: Promise<DiscoveryOptions> | undefined;
function loadOptions() {
  optionsRequest ??= strategicApi.options().catch((e) => {
    optionsRequest = undefined;
    throw e;
  });
  return optionsRequest;
}

const key = (prefix: string, code: string) => `${prefix}${code}` as MessageKey;
const bandLabel = (band: Band) => t(key("dscBand_", band));
const profileLabel = (p: StrategicProfile) => t(key("dscProfile_", p));
const kindLabel = (k: EntityKind) => t(key("dscKind_", k));
export const kindCategory: Record<EntityKind, Category> = {
  NINJA: "Ninjas",
  EQUIPMENT: "Equipment",
  ACCESSORY: "Accessories",
};
function signed(value: number) {
  const text = Number.isInteger(value)
    ? String(value)
    : String(Math.round(value * 100) / 100);
  return value > 0 ? `+${text}` : text;
}
const percent = (fraction: number) => Math.round(fraction * 100);

function BandPill({ band, children }: { band: Band; children?: ReactNode }) {
  return (
    <span className={`gd-band gd-band-${band.toLowerCase()}`}>
      {children}
      {children ? " · " : ""}
      {bandLabel(band)}
    </span>
  );
}

/** A labelled single choice (radio group) with a help line for the chosen option. */
function Choice<T extends string>({
  label,
  help,
  value,
  options,
  onChange,
}: {
  label: string;
  help: string;
  value: T;
  options: { value: T; label: string; help: string }[];
  onChange: (value: T) => void;
}) {
  const id = useId();
  const chosen = options.find((o) => o.value === value);
  return (
    <div className="gd-choice">
      <span id={id} className="gd-choice-label" title={help}>
        {label}
      </span>
      <div role="radiogroup" aria-labelledby={id} className="gd-segmented">
        {options.map((o) => (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={o.value === value}
            title={o.help}
            onClick={() => onChange(o.value)}
          >
            {o.label}
          </button>
        ))}
      </div>
      {chosen && <small className="gd-choice-help">{chosen.help}</small>}
    </div>
  );
}

function ResultCard({
  card,
  selected,
  hybridBand,
  onWhy,
}: {
  card: DiscoveryCard;
  selected: boolean;
  hybridBand: Band;
  onWhy: () => void;
}) {
  const chosen = card.profiles.filter(
    (p) => p.selected && !(card.control && p.profile === "CONTROL"),
  );
  const others = card.profiles.filter(
    (p) =>
      !p.selected &&
      p.band !== "NONE" &&
      !(card.control && p.profile === "CONTROL"),
  );
  const formation = chosen.some((p) => p.peak_availability === "FORMATION");
  const conditional = chosen.some(
    (p) =>
      p.peak_availability === "CONDITIONAL" || p.peak_availability === "EVENT",
  );
  const shown = card.highlights.slice(0, 3);
  return (
    <li className={`gd-card${selected ? " selected" : ""}`}>
      <div className="gd-card-head">
        <Media
          id={card.portrait_id}
          name={card.entity.name}
          className="avatar"
        />
        <div className="gd-card-title">
          <strong title={card.entity.name}>{card.entity.name}</strong>
          <small>
            {[card.subtitle, card.stage].filter(Boolean).join(" · ")}
            {card.stage_source === "SAVED_BUILD" && ` · ${t("dscSavedBuild")}`}
          </small>
        </div>
        <button
          type="button"
          className="gd-why"
          aria-pressed={selected}
          aria-label={tf("dscWhyFor", { name: card.entity.name })}
          onClick={onWhy}
        >
          {t("dscWhy")}
        </button>
      </div>
      {card.control && <ControlSummary report={card.control} />}
      <ul className="gd-card-profiles" aria-label={t("dscProfiles")}>
        {chosen.map((p) => (
          <li key={p.profile}>
            <BandPill band={p.band}>{profileLabel(p.profile)}</BandPill>
            {p.shape && (
              <small title={t(key("dscShapeHelp_", p.shape))}>
                {t(key("dscShape_", p.shape))}
                {p.peak_axis ? ` · ${p.peak_axis}` : ""}
              </small>
            )}
          </li>
        ))}
      </ul>
      <div className="gd-card-tags">
        {card.hybrid && !card.control && (
          <span
            className="tag gd-hybrid"
            title={tf("dscHybridHelp", { band: bandLabel(hybridBand) })}
          >
            {tf("dscHybrid", {
              profiles: card.hybrid.profiles.map(profileLabel).join(" / "),
            })}
          </span>
        )}
        {formation && (
          <span className="tag" title={t("dscFormationHelp")}>
            {t("dscFormation")}
          </span>
        )}
        {conditional && (
          <span className="tag warn" title={t("dscConditionalHelp")}>
            {t("dscConditional")}
          </span>
        )}
        {shown.map((h) => (
          <span
            key={`${h.kind}-${h.label}`}
            className={`tag gd-${h.kind === "COUNTER" ? "counter" : "rare"}`}
            title={t(h.kind === "COUNTER" ? "dscCounterHelp" : "dscRareHelp")}
          >
            {t(h.kind === "COUNTER" ? "dscCounter" : "dscRare")}: {h.label}
          </span>
        ))}
        {card.highlights.length > shown.length && (
          <span className="tag">+{card.highlights.length - shown.length}</span>
        )}
      </div>
      {(others.length > 0 || card.not_evaluated > 0) && (
        <p className="gd-card-foot">
          {others.length > 0 && (
            <span>
              {t("dscOtherProfiles")}:{" "}
              {others
                .map((p) => `${profileLabel(p.profile)} ${bandLabel(p.band)}`)
                .join(" · ")}
            </span>
          )}
          {card.not_evaluated > 0 && (
            <span className="muted">
              {card.not_evaluated === 1
                ? t("dscNotEvaluatedCountOne")
                : tf("dscNotEvaluatedCount", { count: card.not_evaluated })}
            </span>
          )}
        </p>
      )}
    </li>
  );
}

function CurrentNotice({ response }: { response: DiscoveryResponse }) {
  const report = response.current;
  if (!report) return null;
  if (!report.kind_supported)
    return (
      <p className="notice gd-notice" role="note">
        {tf("dscCurrentUnsupported", { kind: kindLabel(response.kind) })}
      </p>
    );
  if (
    report.resolved === 0 &&
    report.ambiguous.length === 0 &&
    report.unavailable.length === 0
  )
    return (
      <p className="notice gd-notice" role="note">
        {t("dscCurrentNone")}
      </p>
    );
  const groups: [string, { name: string; stages?: string[] }[]][] = [
    [tf("dscCurrentMissing", { count: report.missing.length }), report.missing],
    [
      tf("dscCurrentAmbiguous", { count: report.ambiguous.length }),
      report.ambiguous,
    ],
    [
      tf("dscCurrentUnavailable", { count: report.unavailable.length }),
      report.unavailable,
    ],
  ];
  return (
    <div className="notice gd-notice" role="note">
      <p>{tf("dscCurrentResolved", { count: report.resolved })}</p>
      {groups
        .filter(([, names]) => names.length > 0)
        .map(([title, names]) => (
          <details key={title}>
            <summary>{title}</summary>
            <p className="muted">
              {names
                .map((n) =>
                  n.stages ? `${n.name} (${n.stages.join(", ")})` : n.name,
                )
                .join(" · ")}
            </p>
          </details>
        ))}
    </div>
  );
}

function Normalization({ c }: { c: ContributionView }) {
  const n = c.normalization;
  return (
    <details className="gd-compare">
      <summary>{t("dscComparison")}</summary>
      <ul>
        <li>
          {t("dscPopulation")}: {c.population}
        </li>
        <li>
          {tf("dscUnits", { n: n.n, universe: n.universe })} ·{" "}
          {tf("dscMedian", { median: n.median })}
        </li>
        {n.outcome === "RARE_CAPABILITY" && <li>{t("dscRareCapability")}</li>}
        {n.template && (
          <li>
            {tf("dscTemplate", {
              baseline: n.template.baseline,
              share: percent(n.template.share),
            })}
          </li>
        )}
        {n.shrunk_percentile !== undefined && (
          <li>
            {tf("dscPercentile", {
              percentile: percent(n.raw_percentile),
              shrunk: percent(n.shrunk_percentile),
            })}
          </li>
        )}
        {n.ratio_to_median !== undefined && (
          <li>
            {tf("dscRatio", {
              ratio: Math.round(n.ratio_to_median * 100) / 100,
            })}
          </li>
        )}
        {n.band_by_percentile && n.band_by_ratio && (
          <li>
            {tf("dscBandBy", {
              rank: bandLabel(n.band_by_percentile),
              size: bandLabel(n.band_by_ratio),
            })}
          </li>
        )}
        {n.outlier && <li>{t("dscOutlier")}</li>}
      </ul>
    </details>
  );
}

function Availability({
  level,
  note,
}: {
  level: ContributionView["availability"];
  note?: string;
}) {
  if (level === "STATIC") return null;
  return (
    <span className={`tag${level === "FORMATION" ? "" : " warn"}`} title={note}>
      {t(key("dscAvailability_", level))}
      {note ? ` · ${note}` : ""}
    </span>
  );
}

function Contribution({ c }: { c: ContributionView }) {
  return (
    <li className="gd-contribution">
      <div className="gd-contribution-line">
        <strong>{signed(c.value)}</strong> <span>{c.signal}</span>
        <span className="muted"> → {c.recipients}</span>
        {c.band !== "NONE" && <BandPill band={c.band} />}
        <Availability level={c.availability} note={c.availability_note} />
      </div>
      <small className="muted">{c.unit}</small>
      {c.parts.length > 1 && (
        <ul className="gd-parts" aria-label={t("dscParts")}>
          {c.parts.map((p, i) => (
            <li key={i}>
              {p.value !== undefined ? signed(p.value) : "—"} · {p.unit}
              {p.source && <q>{p.source}</q>}
            </li>
          ))}
        </ul>
      )}
      {c.parts.length === 1 && c.parts[0].source && (
        <q className="gd-source">{c.parts[0].source}</q>
      )}
      {c.alternatives > 0 && (
        <small className="muted">
          {c.alternatives === 1
            ? t("dscAlternativesOne")
            : tf("dscAlternatives", { count: c.alternatives })}
        </small>
      )}
      <Normalization c={c} />
    </li>
  );
}

function Atom({ a }: { a: AtomView }) {
  return (
    <li className="gd-contribution">
      <div className="gd-contribution-line">
        {a.value !== undefined && <strong>{signed(a.value)}</strong>}{" "}
        <span>{a.signal}</span>
        <span className="muted"> → {a.recipients}</span>
        <Availability level={a.availability} note={a.availability_note} />
      </div>
      <small className="muted">
        {a.axis_label} · {a.unit}
        {a.reason ? ` · ${a.reason}` : ""}
      </small>
      {a.source && <q className="gd-source">{a.source}</q>}
    </li>
  );
}

function Block({
  title,
  help,
  children,
  open = false,
}: {
  title: string;
  help?: string;
  children: ReactNode;
  open?: boolean;
}) {
  return (
    <details className="gd-block" open={open}>
      <summary>{title}</summary>
      {help && <p className="muted">{help}</p>}
      {children}
    </details>
  );
}

function ProfileSection({ p, open }: { p: ProfileView; open: boolean }) {
  const scored = p.axes.filter((a) => a.band !== "NONE");
  const below = p.axes.filter((a) => a.band === "NONE");
  return (
    <details className="section gd-profile" open={open}>
      <summary>
        <BandPill band={p.band}>{profileLabel(p.profile)}</BandPill>
        {p.shape && (
          <span
            className="gd-shape"
            title={t(key("dscShapeHelp_", p.shape.kind))}
          >
            {t(key("dscShape_", p.shape.kind))}
            {p.shape.axes.length > 0 && ` · ${p.shape.axes.join(", ")}`}
          </span>
        )}
        {p.breadth_lift && <small className="muted">{t("dscBreadth")}</small>}
      </summary>
      {p.profile === "CONTROL" && (
        <p className="muted">{t("dscProfileHelp_CONTROL")}</p>
      )}
      <h4>{t("dscAxes")}</h4>
      {scored.length === 0 && <p className="muted">{t("dscAxesNone")}</p>}
      {scored.map((axis) => (
        <section key={axis.axis} className="gd-axis" aria-label={axis.label}>
          <h5>
            {axis.label} <BandPill band={axis.band} />
          </h5>
          <ul>
            {axis.contributions.map((c, i) => (
              <Contribution key={i} c={c} />
            ))}
          </ul>
        </section>
      ))}
      {below.length > 0 && (
        <Block
          title={tf("dscBelowTemplate", { count: below.length })}
          help={t("dscBelowTemplateHelp")}
        >
          <ul>
            {below.flatMap((axis) =>
              axis.contributions.map((c, i) => (
                <Contribution key={`${axis.axis}-${i}`} c={c} />
              )),
            )}
          </ul>
        </Block>
      )}
      {p.channels.length > 0 && (
        <Block title={t("dscChannels")} help={t("dscChannelsHelp")}>
          <ul className="gd-channels">
            {p.channels.map((ch) => (
              <li key={ch.channel}>
                <strong>{t(key("dscChannel_", ch.channel))}</strong>{" "}
                {ch.band === "NONE" ? (
                  <span className="muted">{t("dscChannelNone")}</span>
                ) : (
                  <>
                    <BandPill band={ch.band} />{" "}
                    <span className="muted">{ch.axes.join(", ")}</span>
                  </>
                )}
                {ch.unverified.length > 0 && (
                  <small title={t("dscUnverifiedHelp")}>
                    {" "}
                    · {tf("dscUnverified", { axes: ch.unverified.join(", ") })}
                  </small>
                )}
              </li>
            ))}
          </ul>
        </Block>
      )}
      {p.rare_capabilities.length > 0 && (
        <Block
          title={`${t("dscRareCapabilities")} (${p.rare_capabilities.length})`}
          help={t("dscRareCapabilitiesHelp")}
          open
        >
          <ul>
            {p.rare_capabilities.map((c, i) => (
              <Contribution key={i} c={c} />
            ))}
          </ul>
        </Block>
      )}
      {(p.counters.length > 0 || p.categorical_counters.length > 0) && (
        <Block
          title={`${t("dscCounters")} (${p.counters.length + p.categorical_counters.length})`}
          help={t("dscCountersHelp")}
          open
        >
          <ul>
            {p.counters.map((c, i) => (
              <li key={i} className="gd-counter-item">
                <ul>
                  <Contribution c={c.contribution} />
                </ul>
                {c.coverage ? (
                  <ul className="gd-coverage" title={c.coverage.rule}>
                    {c.coverage.entries.map((e, j) => (
                      <li key={j}>
                        {tf("dscCoverage", {
                          neutralized: e.neutralized,
                          n: e.n,
                          population: e.population,
                          max: e.max_source,
                        })}
                      </li>
                    ))}
                  </ul>
                ) : (
                  <small className="muted">{t("dscNoCoverage")}</small>
                )}
              </li>
            ))}
          </ul>
          {p.categorical_counters.length > 0 && (
            <>
              <h5>{t("dscCategorical")}</h5>
              <ul>
                {p.categorical_counters.map((a, i) => (
                  <Atom key={i} a={a} />
                ))}
              </ul>
            </>
          )}
        </Block>
      )}
      {p.capabilities.length > 0 && (
        <Block
          title={`${t("dscCapabilities")} (${p.capabilities.length})`}
          help={t("dscCapabilitiesHelp")}
        >
          <ul>
            {p.capabilities.map((a, i) => (
              <Atom key={i} a={a} />
            ))}
          </ul>
        </Block>
      )}
      {p.penalties.length > 0 && (
        <Block title={`${t("dscPenalties")} (${p.penalties.length})`}>
          <ul>
            {p.penalties.map((a, i) => (
              <Atom key={i} a={a} />
            ))}
          </ul>
        </Block>
      )}
      {p.unscored.length > 0 && (
        <Block title={`${t("dscUnscored")} (${p.unscored.length})`}>
          <ul>
            {p.unscored.map((a, i) => (
              <Atom key={i} a={a} />
            ))}
          </ul>
        </Block>
      )}
    </details>
  );
}

function Carrier({ carrier, open }: { carrier: CarrierView; open: boolean }) {
  return (
    <details className="section gd-carrier" open={open}>
      <summary>{t("dscCarrier")}</summary>
      <p className="muted">{t("dscCarrierHelp")}</p>
      {carrier.totals.length === 0 && (
        <p className="muted">{t("dscCarrierNone")}</p>
      )}
      <ul>
        {carrier.totals.map((total) => (
          <li key={total.stat} className="gd-carrier-total">
            <div>
              <strong>
                {total.stat}{" "}
                {total.best_natures.length > 0
                  ? tf("dscCarrierOrBuild", {
                      guaranteed: signed(total.guaranteed),
                      best: signed(total.best),
                      natures: total.best_natures.join("/"),
                    })
                  : signed(total.best)}
              </strong>{" "}
              <small className="muted">{total.axis_label}</small>
            </div>
            <ul className="gd-parts">
              {total.parts.map((part, i) => (
                <li key={i}>
                  {signed(part.value)} · {part.recipients}
                  {part.natures.length > 0 &&
                    ` (${part.natures.join("/")})`} · {part.unit}
                  {part.band && part.band !== "NONE" && (
                    <>
                      {" "}
                      <BandPill band={part.band} />
                    </>
                  )}
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ul>
      {carrier.not_added.length > 0 && (
        <Block title={`${t("dscNotAdded")} (${carrier.not_added.length})`}>
          <ul>
            {carrier.not_added.map((n, i) => (
              <li key={i}>
                <small className="tag">
                  {t(key("dscNotAdded_", n.reason))}
                </small>
                <ul>
                  <Atom a={n.atom} />
                </ul>
              </li>
            ))}
          </ul>
        </Block>
      )}
    </details>
  );
}

function WhyPanel({
  explanation,
  control,
  focus,
  inResults,
  hybridBand,
  onClose,
  onOpenInLibrary,
}: {
  explanation: Explanation;
  control?: ControlReport;
  focus: StrategicProfile[];
  inResults: boolean;
  hybridBand: Band;
  onClose: () => void;
  onOpenInLibrary: () => void;
}) {
  const e = explanation;
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => heading.current?.focus(), [e.entity.id]);
  // Selected profiles first, then the others that have something to say.
  const ordered = [
    ...e.profiles.filter(
      (p) => focus.includes(p.profile) && !(control && p.profile === "CONTROL"),
    ),
    ...e.profiles.filter(
      (p) =>
        !focus.includes(p.profile) &&
        (p.band !== "NONE" ||
          p.rare_capabilities.length > 0 ||
          p.counters.length > 0),
    ),
  ];
  return (
    <article className="gd-why-panel" aria-label={t("dscWhy")}>
      <header className="gd-why-head">
        <Media id={e.portrait_id} name={e.entity.name} className="avatar" />
        <div>
          <span className="eyebrow">{kindLabel(e.entity.kind)}</span>
          <h2 ref={heading} tabIndex={-1}>
            {e.entity.name}
          </h2>
          <small>
            {[
              e.subtitle,
              control
                ? controlText(
                    `${e.stage} · declarative Control`,
                    `${e.stage} · Control declarativo`,
                  )
                : tf("dscViewing", {
                    stage: e.stage,
                    tier: t(key("dscTier_", e.tier)),
                    lens: t(key("dscLens_", e.lens ?? "ALL")),
                  }),
            ]
              .filter(Boolean)
              .join(" · ")}
          </small>
        </div>
        <div className="gd-why-actions">
          <button type="button" onClick={onOpenInLibrary}>
            {t("dscOpenInLibrary")}
          </button>
          <button type="button" onClick={onClose}>
            {t("dscClose")}
          </button>
        </div>
      </header>
      {!inResults && <p className="notice">{t("dscNotInResults")}</p>}
      {control && <ControlSummary report={control} details />}
      {e.mechanical_impact && !focus.includes("CONTROL") && (
        <MechanicalImpact
          key={`${e.entity.id}:${e.stage}:${e.tier}`}
          evidence={e.mechanical_impact}
        />
      )}
      {e.hybrid && !control && (
        <p>
          <span
            className="tag gd-hybrid"
            title={tf("dscHybridHelp", { band: bandLabel(hybridBand) })}
          >
            {tf("dscHybrid", {
              profiles: e.hybrid.profiles.map(profileLabel).join(" / "),
            })}
          </span>
        </p>
      )}
      {ordered.map((p) => (
        <ProfileSection
          key={p.profile}
          p={p}
          open={focus.includes(p.profile)}
        />
      ))}
      <Carrier carrier={e.carrier} open={e.lens === "CARRIER"} />
      {e.tempo.length > 0 && (
        <details className="section">
          <summary>{t("dscTempo")}</summary>
          <p className="muted">{t("dscTempoHelp")}</p>
          <ul>
            {e.tempo.map((c, i) => (
              <Contribution key={i} c={c} />
            ))}
          </ul>
        </details>
      )}
      {e.not_evaluated.length > 0 && (
        <details className="section gd-not-evaluated">
          <summary>
            {tf("dscNotEvaluated", { count: e.not_evaluated.length })}
          </summary>
          <p className="muted">{t("dscNotEvaluatedHelp")}</p>
          <ul>
            {e.not_evaluated.map((n, i) => (
              <li key={i}>
                <small className="tag">
                  {t(key("dscNotEvaluated_", n.reason))} · {n.location}
                </small>{" "}
                <q>{n.text}</q>
              </li>
            ))}
          </ul>
        </details>
      )}
      {e.outside_request > 0 && (
        <p className="muted">
          {tf("dscOutsideRequest", { count: e.outside_request })}
        </p>
      )}
    </article>
  );
}

export function GuidedDiscovery({
  session,
  update,
  onOpenInLibrary,
  onAdvancedFilters,
  hideKind = false,
}: {
  hideKind?: boolean;
  session: DiscoverySession;
  update: (patch: Partial<DiscoverySession>) => void;
  onOpenInLibrary: (category: Category, id: string) => void;
  onAdvancedFilters: (category: Category) => void;
}) {
  const [options, setOptions] = useState<DiscoveryOptions>();
  const [optionsError, setOptionsError] = useUiTextState();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useUiTextState();
  const [attempt, setAttempt] = useState(0);
  const [explanation, setExplanation] = useState<Explanation>();
  const [explainError, setExplainError] = useUiTextState();
  const [explainAttempt, setExplainAttempt] = useState(0);
  const latest = useRef("");
  const sessionRef = useRef(session);
  sessionRef.current = session;

  useEffect(() => {
    let live = true;
    loadOptions()
      .then((o) => {
        if (!live) return;
        setOptions(o);
        const s = sessionRef.current;
        if (s.minBand === null || s.tier === null || s.stage === null)
          update({
            minBand: s.minBand ?? o.default_min_band,
            tier: s.tier ?? o.default_tier,
            stage: s.stage ?? o.default_stage,
          });
      })
      .catch((e) => live && setOptionsError(() => errorMessage(e)));
    return () => {
      live = false;
    };
  }, [update, attempt]);

  const { profiles, minBand, tier, stage, lens, kind, role } = session;
  const control =
    session.control ??
    ({
      function: "ALL",
      order: "NAME",
      dealer_id: null,
      nature: null,
    } as ControlQuery);
  const controlSelected = profiles.includes("CONTROL") && kind === "NINJA";
  const ready = minBand !== null && tier !== null && stage !== null;
  const request = ready
    ? {
        profiles: [...profiles],
        min_band: minBand,
        tier,
        lens,
        stage,
        kind,
        ...(controlSelected ? { control } : {}),
        ...(kind === "NINJA" && role !== "ALL" ? { role } : {}),
      }
    : undefined;
  const requestKey = request ? JSON.stringify(request) : "";

  useEffect(() => {
    if (!request || request.profiles.length === 0) {
      latest.current = "";
      setLoading(false);
      setError("");
      return;
    }
    if (sessionRef.current.answered === requestKey) return;
    latest.current = requestKey;
    setLoading(true);
    setError("");
    const load = () =>
      strategicApi
        .discover(request)
        .then((response) => {
          if (latest.current !== requestKey) return;
          const selected = sessionRef.current.selected;
          const card = selected
            ? response.results.find((c) => c.entity.id === selected.id)
            : undefined;
          update({
            response,
            answered: requestKey,
            ...(card && selected && card.stage !== selected.stage
              ? { selected: { id: card.entity.id, stage: card.stage } }
              : {}),
          });
        })
        .catch((e) => {
          if (latest.current === requestKey) setError(() => errorMessage(e));
        })
        .finally(() => {
          if (latest.current === requestKey) setLoading(false);
        });
    if (!controlSelected) {
      void load();
      return;
    }
    const timer = setTimeout(() => void load(), 200);
    return () => clearTimeout(timer);
    // `request` is fully described by `requestKey`.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [requestKey, attempt, update]);

  const selected = session.selected;
  const explainKey =
    selected && tier !== null
      ? JSON.stringify([selected.id, selected.stage, tier, lens, stage])
      : "";
  useEffect(() => {
    if (!selected || tier === null) {
      setExplanation(undefined);
      return;
    }
    let live = true;
    setExplainError("");
    setExplanation(undefined);
    strategicApi
      .explain({
        id: selected.id,
        stage: selected.stage,
        tier,
        lens,
        ...(stage ? { reference_stage: stage } : {}),
      })
      .then((e) => live && setExplanation(e))
      .catch((e) => live && setExplainError(() => errorMessage(e)));
    return () => {
      live = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [explainKey, explainAttempt]);

  const change = (patch: Partial<DiscoverySession>) =>
    update({ ...patch, page: 0 });
  const toggle = (p: StrategicProfile) =>
    change({
      profiles: profiles.includes(p)
        ? profiles.filter((x) => x !== p)
        : (options?.profiles ?? []).filter(
            (x) => x === p || profiles.includes(x),
          ),
    });

  const response =
    profiles.length > 0 && session.answered === requestKey
      ? session.response
      : undefined;
  const results = response?.results ?? [];
  const pages = Math.max(1, Math.ceil(results.length / pageSize));
  const page = Math.min(session.page, pages - 1);
  const visible = results.slice(page * pageSize, (page + 1) * pageSize);
  const hybridBand = options?.hybrid_min_band ?? "HIGH";
  const profileList = profiles.map(profileLabel).join(` ${t("dscAnd")} `);

  const stageControl = options && stage !== null && (
    <Choice
      label={t("dscStage")}
      help={t("dscStageHelp")}
      value={stage}
      options={options.stages.map((s) => ({
        value: s,
        label: t(key("dscStage_", s)),
        help: t(key("dscStageHelp_", s)),
      }))}
      onChange={(s) => change({ stage: s })}
    />
  );

  const controls = options && ready && (
    <div className="dsc-toolbar">
      <div className="dsc-toolbar-row">
        <fieldset className="gd-profiles">
          <legend>
            {t("dscProfiles")}{" "}
            <small className="muted">{t("dscProfilesHint")}</small>
          </legend>
          <div className="gd-chips">
            {options.profiles.map((p) => (
              <button
                key={p}
                type="button"
                className="gd-chip"
                aria-pressed={profiles.includes(p)}
                title={
                  p === "CONTROL" ? controlHelp() : t(key("dscProfileHelp_", p))
                }
                aria-describedby={`gd-help-${p}`}
                onClick={() => toggle(p)}
              >
                {profiles.includes(p) ? "✓ " : ""}
                {profileLabel(p)}
              </button>
            ))}
          </div>
          {options.profiles.map((p) => (
            <span key={p} id={`gd-help-${p}`} hidden>
              {p === "CONTROL" ? controlHelp() : t(key("dscProfileHelp_", p))}
            </span>
          ))}
        </fieldset>
        {!hideKind && (
          <div className="gd-choice">
            <span className="gd-choice-label">{t("dscKind")}</span>
            <div
              role="radiogroup"
              aria-label={t("dscKind")}
              className="gd-kinds gd-segmented"
            >
              {options.kinds.map((k) => {
                const count = response?.counts.find(
                  (c) => c.kind === k,
                )?.matches;
                return (
                  <button
                    key={k}
                    type="button"
                    role="radio"
                    aria-checked={kind === k}
                    onClick={() =>
                      // Another kind is another list: its "Why?" starts closed.
                      change(kind === k ? {} : { kind: k, selected: null })
                    }
                  >
                    {count === undefined
                      ? kindLabel(k)
                      : tf("dscKindCount", { label: kindLabel(k), count })}
                  </button>
                );
              })}
            </div>
          </div>
        )}
      </div>
      {controlSelected && (
        <ControlFilters
          value={control}
          onChange={(control) => change({ control, selected: null })}
          dealers={session.response?.control_dealers ?? []}
        />
      )}
      {controlSelected && <div className="control-stage">{stageControl}</div>}
      <details className="gd-refine" open={!controlSelected}>
        <summary>{t("dscRefine")}</summary>
        <div className="dsc-refine-grid">
          {(!controlSelected || profiles.length > 1) && (
            <Choice
              label={t("dscMinBand")}
              help={t("dscMinBandHelp")}
              value={minBand}
              options={options.min_bands.map((b) => ({
                value: b,
                label: tf("dscMinBandOption", { band: bandLabel(b) }),
                help: t("dscMinBandHelp"),
              }))}
              onChange={(b) => change({ minBand: b })}
            />
          )}
          {!controlSelected && stageControl}
          {(!controlSelected || profiles.length > 1) && (
            <Choice
              label={t("dscTier")}
              help={t("dscTierHelp")}
              value={tier}
              options={options.tiers.map((x) => ({
                value: x,
                label: t(key("dscTier_", x)),
                help: t(key("dscTierHelp_", x)),
              }))}
              onChange={(x) => change({ tier: x })}
            />
          )}
          {(!controlSelected || profiles.length > 1) && (
            <Choice
              label={t("dscLens")}
              help={t("dscLensHelp")}
              value={lens ?? "ALL"}
              options={(["ALL", ...options.lenses] as const).map((l) => ({
                value: l,
                label: t(key("dscLens_", l)),
                help: t(key("dscLensHelp_", l)),
              }))}
              onChange={(l) => change({ lens: l === "ALL" ? null : l })}
            />
          )}
        </div>
        <div className="dsc-role-filter">
          {kind === "NINJA" && (
            <Choice
              label="Role of result"
              help="Restricts result Ninjas only. Legacy bands, order, populations and kind counts stay unchanged; compatible ally candidates are not restricted."
              value={role}
              options={(
                ["ALL", "VANGUARD", "ASSAULTER", "SUPPORTER"] as const
              ).map((r) => ({
                value: r,
                label: r === "ALL" ? "All" : r[0] + r.slice(1).toLowerCase(),
                help: "Output filter only. No role-specific band or benchmark.",
              }))}
              onChange={(r) => change({ role: r })}
            />
          )}
        </div>
      </details>
    </div>
  );

  return (
    <div className={`discovery${controlSelected ? " control-discovery" : ""}`}>
      <header className="dsc-header">
        <div>
          <span className="eyebrow">{t("dscEyebrow")}</span>
          <h1>{t("GuidedDiscovery")}</h1>
        </div>
        <p className="muted gd-intro">
          {controlSelected
            ? controlText(
                "Real CC dealers, compatible supports and opening evidence.",
                "Aplicadores reales de CC, apoyos compatibles y evidencias de apertura.",
              )
            : t("dscIntro")}
        </p>
        <button
          type="button"
          className="gd-link"
          onClick={() => onAdvancedFilters(kindCategory[kind])}
        >
          {t("dscAdvancedLink")} →
        </button>
      </header>
      {optionsError ? (
        <div className="error" role="alert">
          <p>{optionsError}</p>
          <button
            type="button"
            onClick={() => {
              setOptionsError("");
              setAttempt((a) => a + 1);
            }}
          >
            {t("retry")}
          </button>
        </div>
      ) : !controls ? (
        <p role="status">{t("loading")}</p>
      ) : (
        controls
      )}
      <div className="dsc-body">
        <section className="gd-pane" aria-label={t("GuidedDiscovery")}>
          {!controls ? null : profiles.length === 0 ? (
            <div className="gd-empty">
              <p>
                <strong>{t("dscNoProfile")}</strong>
              </p>
              <p className="muted">{t("dscNoProfileHint")}</p>
            </div>
          ) : error ? (
            <div className="error" role="alert">
              <p>
                {t("dscError")} {error}
              </p>
              <button type="button" onClick={() => setAttempt((a) => a + 1)}>
                {t("retry")}
              </button>
            </div>
          ) : !response ? (
            <p role="status">{loading ? t("dscLoading") : t("loading")}</p>
          ) : (
            <>
              <CurrentNotice response={response} />
              {kind === "NINJA" && role !== "ALL" && (
                <p className="notice">
                  Role filter: {results.length} visible. Kind counts above
                  remain the full legacy query counts.
                </p>
              )}
              {results.length > 0 ? (
                <p className="count" role="status">
                  {controlSelected
                    ? controlText(
                        `${results.length} Control results · ${response.evaluated} evaluated · ordered by the selected component`,
                        `${results.length} resultados de Control · ${response.evaluated} evaluados · ordenados por el componente seleccionado`,
                      )
                    : tf("dscResultsHeadline", {
                        count: results.length,
                        evaluated: response.evaluated,
                        kind: kindLabel(response.kind),
                        profiles: profileList,
                        band: bandLabel(response.min_band),
                      })}
                  {loading && ` · ${t("dscLoading")}`}
                </p>
              ) : (
                (response.current?.kind_supported ?? true) && (
                  <div className="gd-empty" role="status">
                    <p>
                      <strong>
                        {controlSelected
                          ? controlText(
                              "No Control candidates satisfy these filters.",
                              "Ningún candidato de Control cumple estos filtros.",
                            )
                          : tf("dscNoResults", {
                              kind: kindLabel(response.kind),
                              profiles: profileList,
                              band: bandLabel(response.min_band),
                            })}
                      </strong>
                    </p>
                    <p className="muted">
                      {controlSelected
                        ? controlText(
                            "Try another function, application mechanism or recipient context.",
                            "Prueba otra función, mecanismo de aplicación o contexto de destinatario.",
                          )
                        : t("dscNoResultsHint")}
                    </p>
                  </div>
                )
              )}
              <ul className="gd-results">
                {visible.map((card) => (
                  <ResultCard
                    key={card.entity.id}
                    card={card}
                    hybridBand={hybridBand}
                    selected={selected?.id === card.entity.id}
                    onWhy={() =>
                      update({
                        selected:
                          selected?.id === card.entity.id
                            ? null
                            : { id: card.entity.id, stage: card.stage },
                      })
                    }
                  />
                ))}
              </ul>
              <Pager
                page={page}
                pages={pages}
                onPage={(p) => update({ page: p })}
                label={t("dscResultsPages")}
              />
            </>
          )}
        </section>
        <section className="detail-pane dsc-detail" aria-label={t("dscWhy")}>
          {!selected ? (
            <div className="welcome dsc-welcome">
              <span className="seal" aria-hidden="true">
                探
              </span>
              <span className="eyebrow">{t("GuidedDiscovery")}</span>
              <p>{t("dscWelcome")}</p>
            </div>
          ) : explainError ? (
            <div className="error" role="alert">
              <p>{explainError}</p>
              <button
                type="button"
                onClick={() => setExplainAttempt((a) => a + 1)}
              >
                {t("retry")}
              </button>{" "}
              <button type="button" onClick={() => update({ selected: null })}>
                {t("dscClose")}
              </button>
            </div>
          ) : !explanation || explanation.entity.id !== selected.id ? (
            <p role="status">{t("dscExplainLoading")}</p>
          ) : (
            <WhyPanel
              explanation={explanation}
              control={
                controlSelected
                  ? (results.find((c) => c.entity.id === selected.id)
                      ?.control ?? explanation.control)
                  : undefined
              }
              focus={profiles}
              hybridBand={hybridBand}
              inResults={
                !response || results.some((c) => c.entity.id === selected.id)
              }
              onClose={() => update({ selected: null })}
              onOpenInLibrary={() =>
                onOpenInLibrary(
                  kindCategory[explanation.entity.kind],
                  explanation.entity.id,
                )
              }
            />
          )}
        </section>
      </div>
    </div>
  );
}
