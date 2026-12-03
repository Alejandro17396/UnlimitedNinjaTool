import { useMemo, useState } from "react";
import {
  openingOrder,
  savedFormationApi,
  type ManualFormation,
  type OpeningRow,
} from "./api";
import { previewHit, type Basis, type HitBonus, type Trial } from "./hitApi";
import { t, useLocale, type MessageKey } from "./i18n";
import { Modal } from "./SavedDialogs";
import { useEvaluation } from "./useEvaluation";

const statLabels: Record<string, MessageKey> = {
  physical_attack: "pvpPatk",
  strategy_attack: "pvpSatk",
  physical_defense: "pvpPdef",
  strategy_defense: "pvpSdef",
  hp: "pvpHp",
  attack: "hitAttack",
  damage_rate: "pvpDr",
  avoid_injury: "pvpAir",
  initial_fury: "pvpFury",
  attackerReview: "hitAttReview",
  defenderReview: "hitDefReview",
  unresolved: "hitUnknown",
  combat_type: "hitCombatType",
  final_damage: "hitFinalUp",
  final_damage_reduction: "hitFinalDown",
  ignore_defense: "hitIgnore",
  resistance_to_ignore_defense: "hitResistIgnore",
  weaken_enemy_attack: "hitWeaken",
  attack_reduction_resistance: "hitResistWeaken",
};
const basisLabel: Record<Basis, MessageKey> = {
  PRIMARY_ATTACK: "hitPrimary",
  PHYSICAL_ATTACK: "pvpPatk",
  STRATEGY_ATTACK: "pvpSatk",
};
const actorKey = (r: OpeningRow) => (r.rival ? "r" : "m") + r.member_id;
function Failure({
  request,
}: {
  request: { error?: string; retry: () => void };
}) {
  return request.error ? (
    <p role="alert">
      {request.error}{" "}
      <button type="button" onClick={request.retry}>
        {t("retry")}
      </button>
    </p>
  ) : null;
}
export function HitPanel({
  formation,
  name,
}: {
  formation: ManualFormation;
  name: string;
}) {
  const [open, setOpen] = useState(false);
  const [id, setId] = useState<number>();
  return (
    <>
      <button aria-haspopup="dialog" onClick={() => setOpen(true)}>
        {t("hitTitle")}
      </button>
      {open && (
        <Modal
          role="dialog"
          title={t("hitTitle")}
          onCancel={() => setOpen(false)}
        >
          <Match formation={formation} name={name} id={id} onPick={setId} />
          <div className="modal-actions">
            <button onClick={() => setOpen(false)}>{t("close")}</button>
          </div>
        </Modal>
      )}
    </>
  );
}
function Match({
  formation,
  name,
  id,
  onPick,
}: {
  formation: ManualFormation;
  name: string;
  id?: number;
  onPick: (id?: number) => void;
}) {
  const list = useEvaluation(true, () => savedFormationApi.list());
  const enemy = useEvaluation(id, savedFormationApi.load);
  const opponent =
    id !== undefined && !enemy.pending && !enemy.error
      ? enemy.result
      : undefined;
  const input = useMemo(
    () => (opponent ? { formation, opponent } : undefined),
    [formation, opponent],
  );
  const order = useEvaluation(input, openingOrder);
  const rows = input && !order.pending ? order.result : undefined;
  const [key, setKey] = useState("");
  const actor = rows?.find((r) => actorKey(r) === key) ?? rows?.[0];
  return (
    <div className="hit-panel">
      <div className="hit-controls">
        <div>
          <small>{t("pvpMine")}</small>
          <strong>{name}</strong>
        </div>
        <label>
          {t("pvpRival")}{" "}
          <select
            value={id ?? ""}
            onChange={(e) => {
              onPick(e.target.value ? Number(e.target.value) : undefined);
              setKey("");
            }}
          >
            <option value="">{t("hitChooseRival")}</option>
            {list.result?.map((f) => (
              <option key={f.id} value={f.id} disabled={!f.can_apply}>
                {f.name}
              </option>
            ))}
          </select>
        </label>
      </div>
      <Failure request={list} />
      <Failure request={enemy} />
      <Failure request={order} />
      {(enemy.pending || order.pending) && (
        <p role="status">{t("pvpLoading")}</p>
      )}
      {opponent && !opponent.members.some(Boolean) && <p>{t("hitEmpty")}</p>}
      {actor && opponent?.members.some(Boolean) && (
        <>
          <label>
            {t("hitAttacker")}{" "}
            <select
              value={actorKey(actor)}
              onChange={(e) => setKey(e.target.value)}
            >
              {rows?.map((r) => (
                <option key={actorKey(r)} value={actorKey(r)}>
                  {t(r.rival ? "pvpEnemy" : "pvpMine")} · {r.name}
                </option>
              ))}
            </select>
          </label>
          <Strike
            key={id + "-" + actorKey(actor)}
            formation={formation}
            opponent={opponent}
            actor={actor}
          />
        </>
      )}
    </div>
  );
}
function Strike({
  formation,
  opponent,
  actor,
}: {
  formation: ManualFormation;
  opponent: ManualFormation;
  actor: OpeningRow;
}) {
  const [skill, setSkill] = useState<string>();
  const [part, setPart] = useState(0);
  const [basis, setBasis] = useState<Basis>("PHYSICAL_ATTACK");
  const [coefficient, setCoefficient] = useState("");
  const [trial, setTrial] = useState<Trial>();
  const [hp, setHp] = useState<Record<number, number>>({});
  const [focused, setFocused] = useState<number>();
  const input = useMemo(
    () => ({
      formation,
      opponent,
      attacker: actor.member_id,
      rival: actor.rival,
      trial,
      hp,
    }),
    [formation, opponent, actor.member_id, actor.rival, trial, hp],
  );
  const request = useEvaluation(input, previewHit);
  const report = request.result;
  const firstHit = report?.skills.findIndex(
    (s) => s.name && s.components.length,
  );
  const selectedSkill =
    skill ?? String(firstHit !== undefined && firstHit >= 0 ? firstHit : 0);
  const manual =
    selectedSkill === "manual" || !report?.skills.some((s) => s.name);
  const choice = manual
    ? report?.skills.find((s) => !s.name)
    : report?.skills[Number(selectedSkill)];
  const hit = choice?.components[part];
  const fmt = new Intl.NumberFormat(useLocale(), { maximumFractionDigits: 2 });
  const number = (v: number | null) => (v === null ? "—" : fmt.format(v));
  const target = hit?.targets.find((r) => r.id === focused) ?? hit?.targets[0];
  const defender = report?.defenders.find((d) => d.id === target?.id);
  return (
    <>
      <p className="muted">{t("hitScope")}</p>
      <Failure request={request} />
      {request.pending && <p role="status">{t("pvpLoading")}</p>}
      {report && (
        <>
          <div className="hit-controls">
            <label>
              {t("hitAction")}{" "}
              <select
                value={manual ? "manual" : selectedSkill}
                onChange={(e) => {
                  setSkill(e.target.value);
                  setPart(0);
                  setFocused(undefined);
                }}
              >
                {report.skills.map(
                  (s, i) =>
                    s.name && (
                      <option key={i} value={String(i)}>
                        {s.name}
                      </option>
                    ),
                )}
                <option value="manual">{t("hitTrial")}</option>
              </select>
            </label>
            {choice && choice.components.length > 0 && (
              <label>
                {t("hitComponent")}{" "}
                <select
                  value={part}
                  onChange={(e) => {
                    setPart(Number(e.target.value));
                    setFocused(undefined);
                  }}
                >
                  {choice.components.map((c, i) => (
                    <option key={i} value={i}>
                      {i + 1} ·{" "}
                      {c.kind === "pierce"
                        ? "Pierce · "
                        : c.kind === "burn"
                          ? "DoT · "
                          : ""}
                      {c.coefficient}% · {t(basisLabel[c.basis])}
                    </option>
                  ))}
                </select>
              </label>
            )}
          </div>
          {manual && (
            <form
              className="hit-controls"
              onSubmit={(e) => {
                e.preventDefault();
                if (Number(coefficient) > 0)
                  setTrial({ basis, coefficient: Number(coefficient) });
              }}
            >
              <label>
                {t("hitAttack")}{" "}
                <select
                  value={basis}
                  onChange={(e) => setBasis(e.target.value as Basis)}
                >
                  {(["PHYSICAL_ATTACK", "STRATEGY_ATTACK"] as const).map(
                    (b) => (
                      <option key={b} value={b}>
                        {t(basisLabel[b])}
                      </option>
                    ),
                  )}
                </select>
              </label>
              <label>
                {t("hitCoefficient")}{" "}
                <input
                  type="number"
                  value={coefficient}
                  required
                  min="0.01"
                  max="1000000"
                  step="any"
                  onChange={(e) => setCoefficient(e.target.value)}
                />
              </label>
              <button>{t("hitApply")}</button>
            </form>
          )}
          {!manual && !hit && <p>{t("hitNoComponent")}</p>}
          {choice?.description && (
            <details>
              <summary>{t("hitSkillText")}</summary>
              <p className="hit-description">{choice.description}</p>
            </details>
          )}
          {!request.pending && hit && (
            <>
              <p>
                {t(
                  hit.selection === "ALL" &&
                    (!hit.quantity || hit.quantity >= hit.targets.length)
                    ? "hitAll"
                    : hit.selection === "RANDOM"
                      ? "hitRandom"
                      : hit.selection === "HIGHEST" ||
                          hit.selection === "LOWEST"
                        ? "hitRanked"
                        : "hitIfTarget",
                )}
                {hit.ranking && <> · {hit.ranking}</>}
              </p>
              {hit.targets.length === 0 ? (
                <p>{t("hitNoTarget")}</p>
              ) : (
                <table>
                  <thead>
                    <tr>
                      <th>{t("hitTarget")}</th>
                      <th>{t("hitDamage")}</th>
                      <th>{t("hitHpAfter")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {hit.targets.map((r) => (
                      <tr key={r.id}>
                        <td>
                          {report.defenders.find((d) => d.id === r.id)?.name}
                        </td>
                        <td>{number(r.damage)}</td>
                        <td>
                          {r.hp_after === 0 ? t("hitKo") : number(r.hp_after)}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}
              {target && defender && (
                <>
                  <label>
                    {t("hitInspect")}{" "}
                    <select
                      value={target.id}
                      onChange={(e) => setFocused(Number(e.target.value))}
                    >
                      {hit.targets.map((r) => (
                        <option key={r.id} value={r.id}>
                          {report.defenders.find((d) => d.id === r.id)?.name}
                        </option>
                      ))}
                    </select>
                  </label>
                  {target.missing.length > 0 && (
                    <p role="status">
                      {t("hitMissing")} ·{" "}
                      {target.missing
                        .map((k) => (statLabels[k] ? t(statLabels[k]) : k))
                        .join(", ")}
                    </p>
                  )}
                  <BattleHp
                    key={target.id}
                    observed={defender.pvp_hp}
                    value={hp[target.id]}
                    onApply={(value) =>
                      setHp((old) => {
                        const next = { ...old };
                        if (value === undefined) delete next[target.id];
                        else next[target.id] = value;
                        return next;
                      })
                    }
                  />
                  <details>
                    <summary>{t("pvpDetails")}</summary>
                    <div className="hit-factors">
                      {(
                        [
                          ["hitAttack", target.attack],
                          ["hitDefense", target.defense],
                          ["pvpDr", target.dr],
                          ["pvpAir", target.air],
                          ["hitFuryFactor", target.fury],
                          ["hitFinalFactor", target.final_factor],
                          ["hitHpBefore", target.hp_before],
                        ] as [MessageKey, number | null][]
                      ).map(([k, v]) => (
                        <div key={k}>
                          {t(k)} <b>{number(v)}</b>
                        </div>
                      ))}
                    </div>
                    <Sources
                      title={actor.name}
                      bonuses={report.attacker_bonuses}
                    />
                    <Sources title={defender.name} bonuses={defender.bonuses} />
                  </details>
                </>
              )}
            </>
          )}
        </>
      )}
    </>
  );
}
function Sources({ title, bonuses }: { title: string; bonuses: HitBonus[] }) {
  return (
    bonuses.length > 0 && (
      <details>
        <summary>
          {title} · {t("hitSources")}
        </summary>
        <ul>
          {bonuses.map((b, i) => (
            <li key={i}>
              {b.source} · {statLabels[b.stat] ? t(statLabels[b.stat]) : b.stat}{" "}
              · {b.points === null ? "?" : b.points + (b.stat === "fury" ? "" : " %")}
            </li>
          ))}
        </ul>
      </details>
    )
  );
}
function BattleHp({
  observed,
  value,
  onApply,
}: {
  observed: number | null;
  value?: number;
  onApply: (v?: number) => void;
}) {
  const [draft, setDraft] = useState(value?.toString() ?? "");
  return (
    <details>
      <summary>{t("hitHpBefore")}</summary>
      <form
        className="hit-controls"
        onSubmit={(e) => {
          e.preventDefault();
          onApply(draft === "" ? undefined : Number(draft));
        }}
      >
        <label>
          {t("hitBattleHp")}{" "}
          <input
            type="number"
            min="0"
            max={Number.MAX_SAFE_INTEGER}
            step="1"
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
          />
        </label>
        <button>{t("hitApply")}</button>
      </form>
      {observed !== null && <small>HP PvP · {observed}</small>}
    </details>
  );
}
