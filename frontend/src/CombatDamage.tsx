import { useLocale, t } from "./i18n";
import type { HitComponent, HitResult } from "./hitApi";
import { DetailsPopover } from "./ItemDetailsPopover";
import { formatAmount, type AidResult, type Amount } from "./combatAid";

function AidDetails({aid}: {aid: AidResult}) {
  const locale = useLocale(), es = locale === "es";
  const show = (v: Amount) => formatAmount(v, n => n.toLocaleString(locale, {maximumFractionDigits: 2}), t("battleUnknown"));
  return <>
    {aid.sent && <p>{es ? "Asiste" : "Assisted by"} · {aid.sent.name}<br />
      {es ? "Daño transferido" : "Transferred damage"} · {show(aid.sent.damage)}</p>}
    {aid.received.map((r, i) => <div key={i}>{es ? "Por asistir a " : "From assisting "}{r.name} · +{show(r.damage)}</div>)}
  </>;
}
export function AidReceivedValue({aid}: {aid: AidResult}) {
  const locale = useLocale(), es = locale === "es";
  const value = formatAmount(aid.damage, n => n.toLocaleString(locale, {maximumFractionDigits: 0}), t("battleUnknown"));
  const title = es ? "Daño por asistencia" : "Damage from Aid";
  return <DetailsPopover label={title + " · " + value} className="combat-damage-value" panelSize={{width: 350, height: 190}}
    content={<div className="combat-status-tip"><strong>{title} · {value}</strong><AidDetails aid={aid}/></div>}>
    {title} · {value}
  </DetailsPopover>;
}

export function eventName(kind: HitComponent["kind"], es: boolean) {
  if (kind === "pierce") return "Pierce";
  if (kind === "burn") return es ? "Quemadura" : "Burn";
  return es ? "Directo" : "Direct";
}

export function DamageValue({
  hit,
  kind,
  source,
  coefficient,
  label,
  aid,
  criticalApplied = false,
}: {
  hit: HitResult;
  kind: HitComponent["kind"];
  source?: string;
  coefficient?: number;
  label?: string;
  aid?: AidResult;
  criticalApplied?: boolean;
}) {
  const locale = useLocale(),
    es = locale === "es";
  const format = (n: number | null | undefined) =>
    n == null
      ? t("battleUnknown")
      : n.toLocaleString(locale, { maximumFractionDigits: 2 });
  const name = eventName(kind, es);
  const title = [name, source].filter(Boolean).join(" · ");
  const value = label ?? format(hit.damage);
  const crit = kind === "direct" ? hit.critical : undefined;
  const percent = (n: number | null) => n == null ? t("battleUnknown") : format(n) + " %";
  const amount = (n: number | null, cases: [number, number] | null) =>
    cases ? [...new Set([...cases].reverse().map(format))].join(" / ") : format(n);
  return (
    <DetailsPopover
      label={title + " · " + value}
      className="combat-damage-value"
      panelSize={{ width: 350, height: crit ? 340 : 215 }}
      content={
        <div className="combat-status-tip">
          <strong>{title}</strong>
          {crit && <>
            <p><strong>{es ? "Probabilidad de crítico" : "Critical chance"} · {percent(crit.chance)}</strong>
              <br />Crit Rate {percent(crit.crit_rate)} · Counter Rate {percent(crit.counter_rate)}
            </p>
            {crit.chance !== 0 && <p>
              {!criticalApplied && <><strong>{es ? "Daño si sale crítico" : "Damage if critical"} · {aid ? formatAmount(aid.critical, format, t("battleUnknown")) : amount(crit.damage, crit.damage_cases)}</strong><br /></>}
              {es ? "Multiplicador" : "Multiplier"} ×{format(crit.multiplier)}
              {!criticalApplied && !!hit.shields?.length && <><br />{es ? "Crítico antes del escudo" : "Critical before shield"} · {amount(crit.before_shield, crit.before_shield_cases)}</>}
            </p>}
          </>}
          {kind === "direct" && hit.fury != null && (
            <p>{t("hitFuryFactor")} × {hit.fury.toLocaleString(locale, { maximumFractionDigits: 4 })}</p>
          )}
          {kind !== "direct" && (
            <p>
              {kind === "pierce"
                ? es
                  ? "Ataque de entrada"
                  : "Entry attack"
                : es
                  ? "Ataque principal al turno del objetivo (supuesto)"
                  : "Primary attack at the target’s turn (assumed)"}{" "}
              · {format(hit.attack)}
              {coefficient != null && <> × {format(coefficient)}%</>}
            </p>
          )}
          {kind !== "pierce" &&
            (hit.before_shield != null || hit.before_shield_cases) && (
              <p>
                {es ? "Antes del escudo" : "Before shield"} ·{" "}
                {hit.before_shield_cases
                  ? [...hit.before_shield_cases]
                      .reverse()
                      .map(format)
                      .join(" / ")
                  : format(hit.before_shield)}
              </p>
            )}
          {hit.shields?.map((s) => (
            <p key={s.stat}>
              <strong>{s.sources.join(" + ")}</strong>
              <br />
              {t(s.stat === "physical_defense" ? "pvpPdef" : "pvpSdef")} ·{" "}
              {format(s.defense)}
              <br />
              {es ? "Escudo" : "Shield"} {format(s.percent)}% ·{" "}
              {es ? "Resistencia del atacante" : "Attacker resistance"}{" "}
              {format(s.resistance)} pp
              <br />
              {es ? "Mitigación calculada" : "Calculated mitigation"} ·{" "}
              {format(s.amount)}
            </p>
          ))}
          {aid && <>
            <p>{es ? "Daño directo antes de asistencia" : "Direct damage before Aid"} · {amount(hit.damage, hit.damage_cases ?? null)}</p>
            <AidDetails aid={aid}/>
          </>}
          <p>
            {criticalApplied ? (es ? "Daño con crítico" : "Damage with critical hit")
              : crit ? (es ? "Daño normal" : "Normal damage") : (es ? "Daño recibido" : "Damage taken")} · {value}
          </p>
        </div>
      }
    >
      {value}
    </DetailsPopover>
  );
}
