import { useMemo, useRef, useState, type Dispatch, type SetStateAction } from "react";
import {
  api,
  emptyFormation,
  formationApi,
  openingOrder,
  savedFormationApi,
  type FormationMember,
  type ManualFormation,
  type SavedFormation,
  type OpeningRow,
  type PvpStats,
  type Summary,
  type NatureCode,
} from "./api";
import {
  previewHit,
  type BattleOptions,
  type HitReport,
  type HitResult,
  type Trial,
} from "./hitApi";
import { t, useLocale, type MessageKey } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { Media } from "./Media";
import { mainMember, mainName, mainTalent } from "./mainBuild";
import { mainPortrait } from "./mainPortraits";
import { AidReceivedValue, DamageValue, eventName } from "./CombatDamage";
import { distributeAid, formatAmount, highestHpCandidates, withCriticalOutcome, type AidResult, type Amount } from "./combatAid";
import { MainSkillPicker } from "./MainSkillPicker";
import { ChakraLevelsEditor } from "./ChakraLevelsEditor";
import { MainTalentPicker } from "./MainTalent";
import { CombatAbilities } from "./CombatAbilities";
import { CombatInventory } from "./CombatInventory";
import { CombatSaveFormation } from "./CombatSaveFormation";
import type { Anchors } from "./combatInventoryReadings";
import { CombatLoadout } from "./CombatLoadout";
import { BeastOpening, BeastPicker } from "./CombatBeastControls";
import type { BeastSetup, Round } from "./combatBeasts";
import { PopoverProvider } from "./PopoverProvider";
import { Modal } from "./SavedDialogs";
import { useEvaluation } from "./useEvaluation";
import { Opening, StateStrip, StateEditor } from "./CombatOpening";
import {
  resolveOpening,
  initialChoices,
  type Active,
  type ScenarioUnit,
} from "./combatScenario";
import "./combat.css";

export interface CombatSession {
  own?: number | "draft";
  rival?: number;
  draft?: ManualFormation;
  draftName?: string;
  draftSavedId?: number;
  preferred?: number | null;
  revision: number;
  options?: BattleOptions;
}
const blank = emptyFormation();
const natureImages = import.meta.glob<string>("./assets/chakra/*.png", {
  eager: true,
  import: "default",
});
function Nature({
  code,
  label = false,
}: {
  code: NatureCode;
  label?: boolean;
}) {
  const image = natureImages["./assets/chakra/" + code + ".png"];
  const name = displayLabel(
    code === "NONE" ? "Unassigned" : code[0] + code.slice(1).toLowerCase(),
  );
  return (
    <span className="combat-nature" title={name}>
      {image && <img src={image} alt={label ? "" : name} />}
      {label && name}
    </span>
  );
}
const emptyOptions = (): BattleOptions => ({
  levels: [{}, {}],
  current_hp: {},
  recipients: {},
});
const initialOptions = emptyOptions();
const idOf = (rival: boolean, id: number) => (rival ? "rival-" : "own-") + id;
const roles = [
  ["SUPPORT", "battleSupport"],
  ["ASSAULTER", "battleCenter"],
  ["VANGUARD", "battleFront"],
] as const;
const statLabels: Record<
  Exclude<keyof PvpStats, "needs_review">,
  MessageKey
> = {
  speed: "pvpSpeed",
  hp: "pvpHp",
  physical_attack: "pvpPatk",
  strategy_attack: "pvpSatk",
  physical_defense: "pvpPdef",
  strategy_defense: "pvpSdef",
  initial_fury: "pvpFury",
  damage_rate_bps: "pvpDr",
  avoid_injury_bps: "pvpAir",
  aid_rate_bps: "pvpAid",
  crit_rate_bps: "pvpCrit",
  counter_rate_bps: "pvpCounter",
  punch_rate_bps: "pvpPunch",
  control_resistance_bps: "pvpCcRes",
};
const missingLabels: Record<string, MessageKey> = {
  ...statLabels,
  damage_rate: "pvpDr",
  avoid_injury: "pvpAir",
  attackerReview: "hitAttReview",
  defenderReview: "hitDefReview",
  unresolved: "hitUnknown",
  combat_type: "hitCombatType",
};
type Fighter = {
  key: string;
  rival: boolean;
  member: FormationMember;
  ninja?: Summary;
  name: string;
  opening?: OpeningRow;
  rank?: number;
};
type RequestStatus = { error?: string; pending: boolean; retry: () => void };
function RequestMessages({ requests }: { requests: RequestStatus[] }) {
  return (
    <>
      {requests.map(
        (r, i) =>
          r.error && (
            <p key={i} role="alert">
              {r.error} <button onClick={r.retry}>{t("retry")}</button>
            </p>
          ),
      )}
      {requests.some((r) => r.pending) && (
        <small role="status">{t("pvpLoading")}</small>
      )}
    </>
  );
}
export function Combat({
  session,
  update,
  onFormationSaved,
}: {
  session: CombatSession;
  update: Dispatch<SetStateAction<CombatSession>>;
  onFormationSaved?: (row: SavedFormation, team: ManualFormation) => void;
}) {
  useLocale();
  const [beastSetup, setBeasts] = useState<BeastSetup>({ rivalFirst: false });
  const [listVersion, setListVersion] = useState(0);
  const [committed, setCommitted] = useState<Partial<Record<"own" | "rival", { row: SavedFormation; team: ManualFormation }>>>({});
  const saved = useEvaluation(listVersion, () => savedFormationApi.list());
  const catalogue = useEvaluation(true, () => api.list("Ninjas"));
  const ownLoad = useEvaluation(
    typeof session.own === "number" ? session.own : undefined,
    savedFormationApi.load,
  );
  const rivalLoad = useEvaluation(session.rival, savedFormationApi.load);
  const own =
    session.own === "draft"
      ? session.draft
      : committed.own && committed.own.row.id === session.own ? committed.own.team
      : typeof session.own === "number" && !ownLoad.pending
        ? ownLoad.result
        : undefined;
  const rival =
    committed.rival && committed.rival.row.id === session.rival ? committed.rival.team
    : session.rival !== undefined && !rivalLoad.pending
      ? rivalLoad.result
      : undefined;
  const savedRows = new Map((saved.result ?? []).map(row => [row.id, row]));
  for (const entry of Object.values(committed)) if (entry) savedRows.set(entry.row.id, entry.row);
  const ownSource = session.own === "draft" ? session.draftSavedId : session.own;
  const selectTeam = (enemy: boolean) => {
    const value = enemy ? session.rival : session.own;
    return (
      <label className="combat-selector">
        <span>{t(enemy ? "pvpRival" : "battleOwn")}</span>
        <select
          aria-label={t(enemy ? "pvpRival" : "battleOwn")}
          autoFocus={
            enemy && session.own === "draft" && session.rival === undefined
          }
          value={value ?? ""}
          onChange={(e) => {
            const v = e.currentTarget.value;
            setCommitted(old => ({ ...old, [enemy ? "rival" : "own"]: undefined }));
            update((s) => ({
              ...s,
              preferred: enemy ? s.preferred : null,
              options: {
                ...initialOptions,
                levels: enemy ? [s.options?.levels[0] ?? {}, {}] : [{}, s.options?.levels[1] ?? {}],
                allow_negative_defense: s.options?.allow_negative_defense,
              },
              revision: s.revision + 1,
              ...(enemy
                ? { rival: v ? Number(v) : undefined }
                : { own: v === "draft" ? "draft" : v ? Number(v) : undefined }),
            }));
          }}
        >
          <option value="">
            {t(enemy ? "hitChooseRival" : "battleChooseOwn")}
          </option>
          {!enemy && session.draft && (
            <option value="draft">
              {session.draftName} · {t("battleDraft")}
            </option>
          )}
          {[...savedRows.values()].map((f) => (
            <option key={f.id} value={f.id} disabled={!f.can_apply}>
              {f.name}
            </option>
          ))}
        </select>
      </label>
    );
  };
  return (
    <section className="combat-workspace">
      <header>
        <h1>{t("Combat")}</h1>
        <p>{t("battleScope")}</p>
      </header>
      <RequestMessages requests={[saved, catalogue, ownLoad, rivalLoad]} />
      <Match
        key={session.revision}
        own={own ?? blank}
        rival={rival ?? blank}
        catalogue={catalogue.result ?? []}
        preferred={session.preferred}
        options={session.options ?? initialOptions}
        setOptions={(change) =>
          update((s) => ({
            ...s,
            options: change(s.options ?? initialOptions),
          }))
        }
        selectors={[selectTeam(false), selectTeam(true)]}
        sources={[ownSource === undefined ? undefined : savedRows.get(ownSource), session.rival === undefined ? undefined : savedRows.get(session.rival)]}
        onSaved={(enemy, row, team) => {
          const side = enemy ? "rival" : "own";
          setCommitted(old => ({ ...old, [side]: { row, team } }));
          setListVersion(version => version + 1);
          update(old => {
            const options = old.options ?? initialOptions;
            const levels: BattleOptions["levels"] = [...options.levels];
            levels[Number(enemy)] = {};
            return { ...old, [side]: row.id, options: { ...options, levels } };
          });
          onFormationSaved?.(row, team);
        }}
        beastSetup={beastSetup}
        setBeasts={setBeasts}
      />
    </section>
  );
}

function Match({
  own: savedOwn,
  rival: savedRival,
  catalogue,
  preferred,
  options,
  setOptions,
  selectors,
  sources,
  onSaved,
  beastSetup,
  setBeasts,
}: {
  own: ManualFormation;
  rival: ManualFormation;
  catalogue: Summary[];
  preferred?: number | null;
  options: BattleOptions;
  setOptions: (change: (o: BattleOptions) => BattleOptions) => void;
  selectors: React.ReactNode[];
  sources: (SavedFormation | undefined)[];
  onSaved: (enemy: boolean, row: SavedFormation, team: ManualFormation) => void;
  beastSetup: BeastSetup;
  setBeasts: Dispatch<SetStateAction<BeastSetup>>;
}) {
  const es = useLocale() === "es";
  type Choice = "talent" | "skill";
  type Changes = Partial<Record<Choice, string | null>>;
  const [overrides, setOverrides] = useState<
    Partial<Record<"own" | "rival", Changes>>
  >({});
  function change(
    enemy: boolean,
    field: Choice,
    value: string | null | undefined,
  ) {
    const side = enemy ? "rival" : "own";
    setOverrides((old) => {
      const updated = { ...old[side] };
      if (value === undefined) delete updated[field];
      else updated[field] = value;
      return { ...old, [side]: updated };
    });
    if (field === "skill")
      setCustom((old) => (old?.key === idOf(enemy, 0) ? undefined : old));
  }
  type Side = "own" | "rival";
  const [savingSide, setSavingSide] = useState<Side>();
  const [savedNotice, setSavedNotice] = useState("");
  const [inventory, setInventory] = useState<{ side: Side; member: number }>();
  const [experiments, setExperiments] = useState<Partial<Record<Side, {team: ManualFormation; anchors: Anchors}>>>({});
  const nextInventoryMember = useRef({own:0,rival:0});
  const ownBase = experiments.own?.team ?? savedOwn;
  const rivalBase = experiments.rival?.team ?? savedRival;
  const own = useMemo(
    () =>
      overrides.own
        ? { ...ownBase, main: { ...ownBase.main, ...overrides.own } }
        : ownBase,
    [ownBase, overrides.own],
  );
  const rival = useMemo(
    () =>
      overrides.rival
        ? { ...rivalBase, main: { ...rivalBase.main, ...overrides.rival } }
        : rivalBase,
    [rivalBase, overrides.rival],
  );
  const [picked, pick] = useState(
    preferred != null ? idOf(false, preferred) : "",
  );
  const [assumptions, showAssumptions] = useState(false);
  const [round, setRound] = useState<Round>(1);
  const [roundChoices, setRoundChoices] = useState(() => ({
    1: initialChoices(),
    2: initialChoices(),
  }));
  const choices = {
    ...roundChoices[round],
    turns: { ...roundChoices[round].turns },
  };
  if (round === 2)
    for (const [id, turn] of Object.entries(roundChoices[1].turns)) {
      if (turn.skip) choices.turns[id] = { skip: true, ...choices.turns[id] };
    }
  const [withStates, setWithStates] = useState(true);
  const [notesPage, setNotesPage] = useState(0);
  const [editingStates, setEditingStates] = useState("");
  const ownEvaluation = useEvaluation(
    own !== blank ? own : undefined,
    formationApi.evaluate,
  );
  const rivalEvaluation = useEvaluation(
    rival !== blank ? rival : undefined,
    formationApi.evaluate,
  );
  const [dialog, setDialog] = useState<"nature" | null>(null);
  const [inspected, setInspected] = useState<Record<number, string>>(
    preferred == null ? {} : { 0: idOf(false, preferred) },
  );
  const inspect = (f: Fighter) =>
    setInspected((old) => ({ ...old, [Number(f.rival)]: f.key }));
  const [health, setHealth] = useState<Fighter | null>(null);
  const [custom, setCustom] = useState<{ key: string; trial: Trial }>();
  const [customOpen, setCustomOpen] = useState(false);
  const orderInput = useMemo(
    () => ({
      formation: own === blank ? rival : own,
      opponent: own === blank || rival === blank ? undefined : rival,
    }),
    [own, rival],
  );
  const order = useEvaluation(
    own !== blank || rival !== blank ? orderInput : undefined,
    async (input) => {
      const rows = await openingOrder(input);
      return own === blank
        ? rows.map((row) => ({ ...row, rival: true }))
        : rows;
    },
  );
  const rows = order.pending ? undefined : order.result;
  const fighters: Fighter[] = [own, rival].flatMap((side, i) =>
    side === blank
      ? []
      : [...side.members, mainMember(side)].flatMap((m) => {
          if (!m) return [];
          const ninja =
              m.member_id === 0
                ? {
                    id: m.build.profile.character_id,
                    name:
                      side.main?.name?.trim() ||
                      mainName(side) +
                        " · " +
                        t(i === 1 ? "pvpEnemy" : "pvpMine"),
                    role_code: "ASSAULTER",
                    portrait_id: mainPortrait(side.main?.portrait),
                  }
                : catalogue.find((n) => n.id === m.build.profile.character_id),
            rival = i === 1;
          const opening = rows?.find(
            (r) => r.rival === rival && r.member_id === m.member_id,
          );
          const speed = opening?.speed;
          return [
            {
              member: m,
              ninja,
              rival,
              opening,
              key: idOf(rival, m.member_id),
              name:
                ninja?.name ?? opening?.name ?? m.build.profile.character_id,
              rank:
                speed != null && rows
                  ? 1 +
                    rows.filter((r) => r.speed != null && r.speed > speed)
                      .length
                  : undefined,
            },
          ];
        }),
  );
  const first = rows?.[0];
  const actor =
    fighters.find((f) => f.key === picked) ??
    fighters.find(
      (f) => first && f.key === idOf(first.rival, first.member_id),
    ) ??
    fighters[0];
  const key = actor?.key,
    memberId = actor?.member.member_id,
    enemy = actor?.rival;
  const trial = custom?.key === key ? custom?.trial : undefined;
  const ordered: ScenarioUnit[] = (rows ?? []).flatMap((row) => {
    const f = fighters.find((f) => f.key === idOf(row.rival, row.member_id));
    if (!f) return [];
    const evaluation = f.rival ? rivalEvaluation : ownEvaluation;
    const gear = evaluation.pending
      ? undefined
      : evaluation.result?.members.find((m) => m.member_id === row.member_id);
    return [
      {
        key: f.key,
        name: f.name,
        id: f.member.build.profile.character_id,
        portrait: f.ninja?.portrait_id ?? gear?.ninja.portrait_id,
        mainSkill:
          f.member.member_id === 0
            ? (f.rival ? rival : own).main?.skill
            : undefined,
        stage: f.member.build.profile.awakening_stage,
        speed: row.speed,
        role: f.ninja?.role_code ?? gear?.ninja.role.code,
        rival: f.rival,
        rank: f.rank,
        gear,
      },
    ];
  });
  const scenario = resolveOpening(
    ordered,
    key,
    choices,
    beastSetup,
    round,
    roundChoices[1],
  );
  const editingUnit = ordered.find((u) => u.key === editingStates);
  const effectsKey = JSON.stringify({
    fury_changes: scenario.furyChanges,
    ...(withStates
      ? {
          effects: scenario.effects,
          position_interchange: scenario.positionInterchange,
          super_dodge: scenario.superDodge,
          periodic: key
            ? scenario.active[key]?.flatMap((e) =>
                e.rule?.periodic && e.casterKey && e.points > 0
                  ? [
                      {
                        caster: e.casterKey,
                        label: e.source + " · " + e.rule.label,
                        coefficient: e.points,
                        basis: e.rule.basis ?? "PRIMARY_ATTACK",
                      },
                    ]
                  : [],
              )
            : [],
          burn_from: key
            ? scenario.active[key]?.find((e) => e.id === "burn" && !e.rule)
                ?.casterKey
            : undefined,
        }
      : {}),
  });
  const battleOptions = useMemo(
    () => ({
      ...options,
      ...(JSON.parse(effectsKey) as Pick<
        BattleOptions,
        "effects" | "position_interchange" | "super_dodge" | "fury_changes"
      >),
    }),
    [options, effectsKey],
  );
  const pendingRules = Array.from(
    new Set(
      ordered.flatMap((u) =>
        (u.gear?.combat_program?.pending ?? []).map((s) => u.name + " · " + s),
      ),
    ),
  );
  const notePages = Math.max(1, Math.ceil(pendingRules.length / 5));
  const noteIndex = Math.min(notesPage, notePages - 1);
  const ready =
    !order.pending && !ownEvaluation.pending && !rivalEvaluation.pending;
  const input = useMemo(
    () =>
      ready && memberId !== undefined && enemy !== undefined
        ? {
            formation: own,
            opponent: rival,
            attacker: memberId,
            rival: enemy,
            hp: {},
            trial,
            battle: {
              ...battleOptions,
              solo: own === blank || rival === blank,
            },
          }
        : undefined,
    [own, rival, memberId, enemy, battleOptions, trial, ready],
  );
  const request = useEvaluation(input, previewHit);
  const report = input && !request.pending ? request.result : undefined;
  const battle = report?.battle;
  const teams = [false, true].map((enemy) =>
    fighters
      .filter((f) => f.rival === enemy)
      .sort((a, b) => (a.rank ?? Infinity) - (b.rank ?? Infinity)),
  );
  const visible = teams.map(
    (team, i) => team.find((f) => f.key === inspected[i]) ?? team[0],
  );
  const both = own !== blank && rival !== blank;
  const savingEnemy = savingSide === "rival";
  const savingTeam = savingEnemy ? rival : own;
  const partial = rows?.some((r) => r.speed === null);
  const defenderKeys = fighters
    .filter((f) => f.rival !== actor?.rival)
    .map((f) => f.key);
  const auras =
    battle?.auras.filter((a) =>
      a.candidates.some((k) => k === key || defenderKeys.includes(k)),
    ) ?? [];
  return (
    <>
      <div className="combat-boards">
        {[false, true].map((enemy, i) => (
          <section
            key={i}
            className={"combat-board " + (enemy ? "rival" : "own")}
          >
            {selectors[i]}
            {(enemy ? rival : own) !== blank && (
              <div className="combat-line">
                <MainTalentPicker
                  value={(enemy ? rival : own).main?.talent}
                  onChange={(id) => change(enemy, "talent", id)}
                />
                {overrides[enemy ? "rival" : "own"]?.talent !== undefined && (
                  <button onClick={() => change(enemy, "talent", undefined)}>
                    {t("battleResetTalent")}
                  </button>
                )}
                <MainSkillPicker
                  value={(enemy ? rival : own).main?.skill}
                  onChange={(id) => change(enemy, "skill", id)}
                />
                {overrides[enemy ? "rival" : "own"]?.skill !== undefined && (
                  <button onClick={() => change(enemy, "skill", undefined)}>
                    {es
                      ? "Restaurar habilidad guardada"
                      : "Restore saved skill"}
                  </button>
                )}
                <button onClick={() => setSavingSide(enemy ? "rival" : "own")}>
                  {t("fbSaveTitle")}
                </button>
              </div>
            )}
            <div className="combat-field">
              {(enemy ? [...roles].reverse() : roles).map(([role, label]) => {
                const group = fighters.filter(
                  (f) => f.rival === enemy && f.ninja?.role_code === role,
                );
                return (
                  <div
                    key={role}
                    className={
                      "combat-lane " + (role === "VANGUARD" ? "front" : "")
                    }
                  >
                    <small>{t(label)}</small>
                    {Array.from(
                      { length: role === "VANGUARD" ? 1 : 3 },
                      (_, n) => {
                        const f = group[n];
                        return f ? (
                          <button
                            key={f.key}
                            aria-label={f.name}
                            title={f.name}
                            aria-pressed={visible[i]?.key === f.key}
                            data-pinned={key === f.key}
                            className="combat-unit"
                            onClick={() => inspect(f)}
                          >
                            <span className="combat-face">
                              <Media
                                id={f.ninja?.portrait_id}
                                name={f.name}
                                className="combat-portrait"
                              />
                              <Nature code={f.member.build.profile.nature} />
                            </span>
                            <span className="combat-name">{f.name}</span>
                            {f.rank && <b data-medal={f.rank}>{f.rank}º</b>}
                          </button>
                        ) : (
                          <span
                            key={n}
                            className="combat-free"
                            aria-hidden="true"
                          >
                            ·
                          </span>
                        );
                      },
                    )}
                  </div>
                );
              })}
            </div>
            <BeastPicker
              side={enemy ? "rival" : "own"}
              setup={beastSetup}
              change={(id) =>
                setBeasts((s) => ({ ...s, [enemy ? "rival" : "own"]: id }))
              }
            />
          </section>
        ))}
      </div>
      <PopoverProvider scope="combat-opening">
        <div className="combat-analysis">
          <BeastOpening
            setup={beastSetup}
            round={round}
            setRound={setRound}
            swap={() => setBeasts((s) => ({ ...s, rivalFirst: !s.rivalFirst }))}
          />
          <Opening
            order={scenario.turnOrder}
            pinned={key}
            choices={choices}
            partial={!!partial}
            enabled={withStates}
            setEnabled={(on) => {
              setWithStates(on);
              if (!on) setEditingStates("");
            }}
            editStates={setEditingStates}
            update={(id, delta) =>
              setRoundChoices((c) => ({
                ...c,
                [round]: {
                  ...c[round],
                  turns: {
                    ...c[round].turns,
                    [id]: { ...c[round].turns[id], ...delta },
                  },
                },
              }))
            }
          />
          {withStates && !!pendingRules.length && (
            <details className="combat-rule-notes">
              <summary>
                {es ? "Mecánicas pendientes" : "Pending mechanics"} ·{" "}
                {pendingRules.length}
              </summary>
              <ul>
                {pendingRules
                  .slice(noteIndex * 5, (noteIndex + 1) * 5)
                  .map((s) => (
                    <li key={s}>{s}</li>
                  ))}
              </ul>
              {pendingRules.length > 5 && (
                <button
                  onClick={() => setNotesPage((noteIndex + 1) % notePages)}
                >
                  {es ? "Siguiente" : "Next"} · {noteIndex + 1}/{notePages}
                </button>
              )}
            </details>
          )}
          <div className="combat-tabs">
            <strong>{t("battleHit")}</strong>
            {withStates &&
              scenario.allocations.some(
                (g) => g.required && g.selected.length < g.max,
              ) && <small>{t("battleUnassignedEffects")}</small>}
            <button
              aria-expanded={assumptions}
              onClick={() => showAssumptions(!assumptions)}
            >
              {t("battleAssumptions")}
            </button>
            <label className="combat-ignore-mode">
              {t("battleIgnoreDefense")}{" "}
              <select
                value={options.allow_negative_defense ? "bug" : "capped"}
                onChange={(e) => {
                  const enabled = e.currentTarget.value === "bug";
                  setOptions((o) => ({
                    ...o,
                    allow_negative_defense: enabled,
                  }));
                }}
              >
                <option value="capped">{t("battleIgnoreCapped")}</option>
                <option value="bug">{t("battleIgnoreBug")}</option>
              </select>
            </label>
            <button
              className="combat-settings"
              onClick={() => setDialog("nature")}
            >
              {t("battleNature")}
            </button>
          </div>
          <RequestMessages
            requests={[order, ownEvaluation, rivalEvaluation, request]}
          />
          {assumptions && (
            <>
              {auras.map((a) => (
                <label className="combat-assumption" key={a.key}>
                  <span>
                    <strong>{a.source}</strong> · {a.points} pp {t("pvpAir")}
                    <small>{t("battleLowest")}</small>
                  </span>
                  <select
                    value={options.recipients[a.key] ?? ""}
                    onChange={(e) => {
                      const value = e.currentTarget.value;
                      setOptions((o) => {
                        const recipients = { ...o.recipients };
                        if (value) recipients[a.key] = value;
                        else delete recipients[a.key];
                        return { ...o, recipients };
                      });
                    }}
                  >
                    <option value="">
                      {t("battleAuto")} ·{" "}
                      {fighters.find((f) => f.key === a.automatic)?.name ??
                        t("battleUndecided")}
                    </option>
                    <option value="both">{t("battleBoth")}</option>
                    {a.candidates.map((c) => (
                      <option key={c} value={c}>
                        {fighters.find((f) => f.key === c)?.name}
                      </option>
                    ))}
                  </select>
                </label>
              ))}
              {report && !auras.length && <p>{t("battleNoAssumptions")}</p>}
              {both && actor && (
                <button onClick={() => setCustomOpen(true)}>
                  {t("hitTrial")}
                </button>
              )}
            </>
          )}
          {!actor ? <p>{t("battlePick")}</p> : null}
          {actor && (
            <div>
              <div className="combat-line">
                {report?.incoming_burn && (
                  <small className="combat-burn-due">
                    {es ? "Antes del turno" : "Before turn"} · {actor.name} ·{" "}
                    {eventName("burn", es)} ({report.incoming_burn.source}){" "}
                    <DamageValue
                      hit={report.incoming_burn.target}
                      kind="burn"
                    />
                  </small>
                )}
                {report?.periodic?.map((tick, i) => (
                  <small key={i} className="combat-burn-due">
                    {es ? "Antes del turno" : "Before turn"} · {actor.name} ·{" "}
                    {tick.source}{" "}
                    <DamageValue
                      hit={tick.target}
                      kind="burn"
                      coefficient={tick.coefficient}
                    />
                  </small>
                ))}
                <span className="combat-pinned">{t("battlePinned")}</span>
                <strong>{actor.name}</strong>
                {actor.member.member_id === 0 &&
                  (actor.rival ? rival : own).main?.skill &&
                  both && (
                    <label>
                      {es ? "Ataque supuesto del main" : "Assumed Main attack"}{" "}
                      <select
                        value={
                          options.main_attack_basis?.[Number(actor.rival)] ?? ""
                        }
                        onChange={(event) => {
                          const value = event.currentTarget.value;
                          setOptions((prev) => {
                            const basis: NonNullable<
                              BattleOptions["main_attack_basis"]
                            > = [...(prev.main_attack_basis ?? [null, null])];
                            basis[Number(actor.rival)] =
                              value === "PHYSICAL_ATTACK" ||
                              value === "STRATEGY_ATTACK"
                                ? value
                                : null;
                            return { ...prev, main_attack_basis: basis };
                          });
                        }}
                      >
                        <option value="">{t("battleUnknown")}</option>
                        <option value="PHYSICAL_ATTACK">{t("pvpPatk")}</option>
                        <option value="STRATEGY_ATTACK">{t("pvpSatk")}</option>
                      </select>
                    </label>
                  )}
                {withStates && (
                  <StateStrip
                    key={actor.key}
                    items={scenario.active[actor.key] ?? []}
                    name={actor.name}
                    edit={() => setEditingStates(actor.key)}
                  />
                )}
              </div>
              {both ? (
                <Strike
                  key={round + "/" + actor.key + (trial ? JSON.stringify(trial) : "")}
                  actor={actor}
                  fighters={fighters}
                  report={report}
                  states={withStates ? scenario.active : undefined}
                  editStates={setEditingStates}
                  editHp={setHealth}
                  custom={!!trial}
                  showDefense={assumptions}
                  onCustom={() => setCustomOpen(true)}
                />
              ) : (
                <p>{t("hitEmpty")}</p>
              )}
            </div>
          )}
        </div>
      </PopoverProvider>
      <div className="combat-lower">
        {withStates && editingUnit && (
          <StateEditor
            unit={editingUnit}
            team={ordered.filter((u) => u.rival === editingUnit.rival)}
            navigate={setEditingStates}
            active={scenario.active[editingUnit.key] ?? []}
            groups={scenario.allocations}
            close={() => setEditingStates("")}
            choose={(id, values) => {
              const prior = id.startsWith("previous/"),
                selected = prior ? 1 : round,
                group = prior ? id.slice(9) : id;
              setRoundChoices((c) => ({
                ...c,
                [selected]: {
                  ...c[selected],
                  groups: { ...c[selected].groups, [group]: values },
                },
              }));
            }}
          />
        )}
        <PopoverProvider scope="combat-inspectors">
          <div className="combat-inspectors">
            {visible.map(
              (f, i) =>
                f && (
                  <Stats
                    key={i}
                    actor={f}
                    team={teams[i]}
                    onInspect={inspect}
                    formation={f.rival ? rival : own}
                    live={battle?.members.find((m) => m.key === f.key)}
                    pinned={key === f.key}
                    onEdit={() => setInventory({side:f.rival?"rival":"own", member:f.member.member_id})}
                    onRestore={experiments[f.rival?"rival":"own"] ? () => {
                      const side=f.rival?"rival":"own";
                      const baseline=f.rival?savedRival:savedOwn;
                      const previous=experiments[side]!.team;
                      const slot=previous.members.findIndex(m=>m && idOf(f.rival,m.member_id)===picked);
                      const restored=baseline.members[slot];
                      if(restored)pick(idOf(f.rival,restored.member_id));
                      setExperiments(old=>({...old,[side]:undefined}));
                    } : undefined}
                    onHit={() => {
                      pick(f.key);
                      showAssumptions(false);
                    }}
                  />
                ),
            )}
          </div>
        </PopoverProvider>
      </div>
      {savedNotice && <small role="status">{savedNotice}</small>}
      {savingSide && <CombatSaveFormation
        source={sources[Number(savingEnemy)]}
        team={{ ...savingTeam, chakra_levels: { ...savingTeam.chakra_levels, ...options.levels[Number(savingEnemy)] } }}
        onCancel={() => setSavingSide(undefined)}
        onSaved={(row, team) => {
          onSaved(savingSide === "rival", row, team);
          setExperiments(old => ({ ...old, [savingSide]: undefined }));
          setOverrides(old => ({ ...old, [savingSide]: undefined }));
          setSavingSide(undefined);
          setSavedNotice((es ? "Formación guardada" : "Formation saved") + " · " + row.name);
        }}
      />}
      {inventory && <CombatInventory formation={inventory.side==="own"?own:rival} catalogue={catalogue}
        startId={inventory.member} nextMemberId={nextInventoryMember.current[inventory.side]} rival={inventory.side==="rival"} initialAnchors={experiments[inventory.side]?.anchors}
        onClose={()=>setInventory(undefined)} onApply={(team,anchors,memberId)=>{
          const {side}=inventory, opposing=side==="rival";
          const source=opposing?rivalBase:ownBase;
          nextInventoryMember.current[side]=Math.max(nextInventoryMember.current[side],team.next_member_id);
          // Main skill and talent have their own combat controls and reset buttons.
          const main={...team.main,skill:source.main?.skill,talent:source.main?.talent};
          setExperiments(old=>({...old,[side]:{team:{...team,main},anchors}}));
          setInspected(old=>({...old,[Number(opposing)]:idOf(opposing,memberId)}));
          const replaced=source.members.findIndex(m=>m && idOf(opposing,m.member_id)===picked);
          const next=team.members[replaced];
          if(next)pick(idOf(opposing,next.member_id));
          setInventory(undefined);
        }}/> }
      {customOpen && actor && (
        <Modal
          role="dialog"
          title={t("hitTrial") + " · " + actor.name}
          onCancel={() => setCustomOpen(false)}
        >
          <form
            onSubmit={(event) => {
              event.preventDefault();
              const values = new FormData(event.currentTarget);
              const coefficient = Number(values.get("coefficient"));
              if (coefficient <= 0 || !Number.isFinite(coefficient)) return;
              setCustom({
                key: actor.key,
                trial: {
                  basis:
                    values.get("basis") === "STRATEGY_ATTACK"
                      ? "STRATEGY_ATTACK"
                      : "PHYSICAL_ATTACK",
                  coefficient,
                },
              });
              showAssumptions(false);
              setCustomOpen(false);
            }}
          >
            <label>
              {t("hitAttack")}{" "}
              <select
                name="basis"
                defaultValue={trial?.basis ?? "PHYSICAL_ATTACK"}
              >
                <option value="PHYSICAL_ATTACK">{t("pvpPatk")}</option>
                <option value="STRATEGY_ATTACK">{t("pvpSatk")}</option>
              </select>
            </label>
            <label>
              {t("hitCoefficient")}{" "}
              <input
                type="number"
                name="coefficient"
                required
                min="0.01"
                max="1000000"
                step="0.01"
                defaultValue={trial?.coefficient}
              />
            </label>
            <div className="modal-actions">
              <button type="button" onClick={() => setCustomOpen(false)}>
                {t("close")}
              </button>
              <button>{t("hitApply")}</button>
            </div>
          </form>
        </Modal>
      )}
      {dialog === "nature" && (
        <Modal
          role="dialog"
          title={t("battleNature")}
          onCancel={() => setDialog(null)}
        >
          <p>{t("battleNatureHint")}</p>
          <div className="combat-levels">
            {[false, true].map((e, i) => (
              <fieldset key={i}>
                <legend>{t(e ? "pvpRival" : "battleOwn")}</legend>
                <ChakraLevelsEditor
                  levels={{ ...(e ? rival : own).chakra_levels, ...options.levels[i] }}
                  onChange={(nature, level) => setOptions(o => {
                    const levels: BattleOptions["levels"] = [...o.levels];
                    levels[i] = { ...levels[i], [nature]: level };
                    return { ...o, levels };
                  })}
                />
                <button disabled={!Object.keys(options.levels[i]).length}
                  onClick={() => setOptions(o => {
                    const levels: BattleOptions["levels"] = [...o.levels];
                    levels[i] = {};
                    return { ...o, levels };
                  })}>{t("battleRestoreLevels")}</button>
              </fieldset>
            ))}
          </div>
          <button onClick={() => setDialog(null)}>{t("close")}</button>
        </Modal>
      )}
      {health && (
        <Modal
          role="dialog"
          title={t("hitHpBefore") + " · " + health.name}
          onCancel={() => setHealth(null)}
        >
          <form
            onSubmit={(e) => {
              e.preventDefault();
              const field = e.currentTarget.elements.namedItem(
                "health",
              ) as HTMLInputElement;
              if (
                field.value !== "" &&
                !Number.isSafeInteger(field.valueAsNumber)
              )
                return;
              setOptions((o) => {
                const current_hp = { ...o.current_hp };
                if (field.value === "") delete current_hp[health.key];
                else current_hp[health.key] = field.valueAsNumber;
                return { ...o, current_hp };
              });
              setHealth(null);
            }}
          >
            <label>
              {t("battleCurrent")}{" "}
              <input
                type="number"
                min="0"
                max={Number.MAX_SAFE_INTEGER}
                step="1"
                name="health"
                defaultValue={options.current_hp[health.key] ?? ""}
                placeholder={String(
                  battle?.members.find((m) => m.key === health.key)?.hp ?? "",
                )}
              />
            </label>
            <div className="modal-actions">
              <button
                type="button"
                onClick={() => {
                  setOptions((o) => {
                    const current_hp = { ...o.current_hp };
                    delete current_hp[health.key];
                    return { ...o, current_hp };
                  });
                  setHealth(null);
                }}
              >
                {t("battleLife")}
              </button>
              <button>{t("hitApply")}</button>
            </div>
          </form>
        </Modal>
      )}
    </>
  );
}

function Strike({
  actor,
  fighters,
  report,
  editHp,
  states,
  editStates,
  custom,
  showDefense,
  onCustom,
}: {
  actor: Fighter;
  fighters: Fighter[];
  report?: HitReport;
  editHp: (f: Fighter) => void;
  states?: Record<string, Active[]>;
  editStates: (key: string) => void;
  custom: boolean;
  showDefense: boolean;
  onCustom: () => void;
}) {
  const locale = useLocale(),
    fmt = new Intl.NumberFormat(locale, { maximumFractionDigits: 0 });
  const [choice, setChoice] = useState<string | undefined>(
      custom ? "" : undefined,
    ),
    [part, setPart] = useState(0),
    [id, setId] = useState<number>();
  const [aidTargets, setAidTargets] = useState<Set<number>>(() => new Set());
  const [critTargets, setCritTargets] = useState<Set<number>>(() => new Set());
  const [helperId, setHelperId] = useState<number>();
  if (!report) return null;
  const skills = report.skills.filter((s) => s.components.length);
  const skill =
    skills.find((s) => s.name === choice) ??
    skills.find((s) =>
      s.name.endsWith(" · " + actor.member.build.profile.awakening_stage),
    ) ??
    skills[0];
  const es = locale === "es";
  const unconditionalExtra = (c: (typeof skill.components)[number]) =>
    c.kind &&
    c.kind !== "direct" &&
    c.selection === "ALL" &&
    (c.quantity === null || c.quantity >= c.targets.length);
  const direct = skill?.components.filter((c) => !unconditionalExtra(c)) ?? [];
  const hit = direct[part] ?? direct[0] ?? skill?.components[0];
  if (!hit)
    return (
      <p>
        {t("battleNoSkill")} <button onClick={onCustom}>{t("hitTrial")}</button>
      </p>
    );
  const all =
    hit.selection === "ALL" &&
    (hit.quantity === null || hit.quantity >= hit.targets.length);
  const one = hit.targets.find((r) => r.id === id) ?? hit.targets[0];
  const originalTargets = all ? hit.targets : one ? [one] : [];
  const primaryTargets = (hit.kind ?? "direct") === "direct"
    ? originalTargets.map(row => withCriticalOutcome(row, critTargets.has(row.id)))
    : originalTargets;
  const extras = skill.components.filter(
    (c) => c !== hit && unconditionalExtra(c),
  );
  const targets = new Map<number, HitResult | undefined>(primaryTargets.map((r) => [r.id, r]));
  for (const extra of extras)
    for (const row of extra.targets)
      if (!targets.has(row.id)) targets.set(row.id, row);

  const battle = report.battle;
  const aidTeam = fighters.filter(f => f.rival !== actor.rival).map(f => {
    const live = battle?.members.find(m => m.key === f.key);
    return { id: f.member.member_id, key: f.key, name: f.name, hp: live?.current_hp ?? null,
      rate: live?.stats.aid_rate_bps ?? null };
  });
  const helpers = highestHpCandidates(aidTeam);
  const helper = helpers.length === 1 ? helpers[0] : helpers.find(m => m.id === helperId);
  const hasAid = !!battle?.aid && (hit.kind ?? "direct") === "direct";
  const split = hasAid && battle ? distributeAid(primaryTargets, aidTeam, helper, aidTargets, battle) : new Map<number, AidResult>();
  if (helper && split.has(helper.id) && !targets.has(helper.id)) targets.set(helper.id, undefined);
  const damageLabel = (v: Amount) => formatAmount(v, n => fmt.format(n), t("battleUnknown"));

  const basis =
    hit.basis === "PRIMARY_ATTACK"
      ? actor.ninja?.combat_type_code === "GENJUTSU"
        ? "pvpSatk"
        : actor.ninja?.combat_type_code
          ? "pvpPatk"
          : "hitPrimary"
      : hit.basis === "STRATEGY_ATTACK"
        ? "pvpSatk"
        : "pvpPatk";
  const percent = (value: number | null) =>
    value == null ? t("battleUnknown") : value.toLocaleString(locale) + " %";
  const amounts = (r: HitResult, remaining: boolean) => {
    if (r.damage_cases) {
      if (remaining && r.hp_before === null) return t("battleUnknown");
      return [
        ...new Set(
          [...r.damage_cases]
            .reverse()
            .map((v) =>
              fmt.format(remaining ? Math.max(0, r.hp_before! - v) : v),
            ),
        ),
      ].join(" / ");
    }
    const v = remaining ? r.hp_after : r.damage;
    if (v !== null) return fmt.format(v);
    return r.missing.length
      ? r.missing.map((k) => t(missingLabels[k] ?? "hitUnknown")).join(" · ")
      : t("battleUnknown");
  };
  return (
    <>
      <div className="combat-line">
        {skills.length > 1 ? (
          <select
            aria-label={t("hitAction")}
            value={skill.name}
            onChange={(e) => {
              setChoice(e.target.value);
              setPart(0);
              setId(undefined);
              setAidTargets(new Set());
              setCritTargets(new Set());
            }}
          >
            {skills.map((s, i) => (
              <option key={i} value={s.name}>
                {s.name || t("hitTrial")}
              </option>
            ))}
          </select>
        ) : (
          <strong>{skill.name || t("hitTrial")}</strong>
        )}
        {direct.length > 1 && (
          <select
            aria-label={t("hitComponent")}
            value={part}
            onChange={(e) => { setPart(Number(e.target.value)); setAidTargets(new Set()); setCritTargets(new Set()); }}
          >
            {direct.map((c, i) => (
              <option key={i} value={i}>
                {i + 1} · {c.coefficient}%
              </option>
            ))}
          </select>
        )}
        <small>
          {new Intl.NumberFormat(locale).format(hit.coefficient / 100)} ×{" "}
          {t(basis)} {all ? " · " + t("hitAll") : ""}
        </small>
        {!all && hit.targets.length > 1 && (
          <label>
            {t("battleFallback")}{" "}
            <select
              value={one?.id}
              onChange={(e) => setId(Number(e.target.value))}
            >
              {hit.targets.map((r) => (
                <option key={r.id} value={r.id}>
                  {report.defenders.find((d) => d.id === r.id)?.name}
                </option>
              ))}
            </select>
          </label>
        )}
        {hasAid && helpers.length > 1 && (
          <label title={es ? "HP actuales empatados o desconocidos antes del golpe" : "Current HP tied or unknown before this hit"}>
            {es ? "Aliado con más HP" : "Highest-HP ally"}{" "}
            <select value={helper?.id ?? ""} onChange={e => setHelperId(e.target.value === "" ? undefined : Number(e.target.value))}>
              <option value="">{es ? "Elegir para la asistencia…" : "Choose for Aid…"}</option>
              {helpers.map(m => <option value={m.id} key={m.id}>{m.name}</option>)}
            </select>
            {!helper && <small>{es ? "Daño mostrado antes de asistencia" : "Showing damage before Aid"}</small>}
          </label>
        )}
      </div>
      {skill.components.every((c) => c.kind && c.kind !== "direct") && (
        <small>
          {es
            ? "Solo se muestran los componentes cuantificados de esta acción."
            : "Only quantified components of this action are shown."}
        </small>
      )}
      {targets.size ? (
        <table className="combat-hits">
          <thead>
            <tr>
              <th>{t("hitTarget")}</th>
              {states && (
                <th className="combat-state-cell">
                  {locale === "es" ? "Estados" : "States"}
                </th>
              )}
              <th>{t("hitDamage")}</th>
              <th>{t("hitHpAfter")}</th>
            </tr>
          </thead>
          <tbody>
            {[...targets].map(([targetId, r]) => {
              const primary = primaryTargets.find((t) => t.id === targetId);
              const original = originalTargets.find(t => t.id === targetId);
              const criticalApplied = primary !== original;
              const crit = (hit.kind ?? "direct") === "direct" ? primary?.critical : undefined;
              const aid = split.get(targetId);
              const member = aidTeam.find(m => m.id === targetId)!;
              const mandatory = (member.rate ?? 0) >= 100;
              const eligible = member.hp !== 0 && member.rate !== 0;
              const events = [
                ...(primary ? [{ component: hit, row: primary }] : []),
                ...extras.flatMap((component) => {
                  const row = component.targets.find((t) => t.id === targetId);
                  return row ? [{ component, row }] : [];
                }),
              ];
              const immediate = events.filter(
                (e) => e.component.kind !== "burn",
              );
              const totals = immediate.reduce<number[] | null>(
                (sums, e) => {
                const values = aid && e.component === hit
                  ? aid.damage ?? []
                  : e.row.damage_cases
                    ? [...e.row.damage_cases].reverse()
                    : e.row.damage === null
                      ? []
                      : [e.row.damage];
                  return sums && values.length
                    ? sums.flatMap((n) => values.map((v) => n + v))
                    : null;
                },
                aid && !primary ? aid.damage : [0],
              );
              const hp = r?.hp_before ?? member.hp;
              const hpAfter =
                totals && hp != null
                  ? [
                      ...new Set(
                        totals.map((d) =>
                          fmt.format(Math.max(0, hp - d)),
                        ),
                      ),
                    ].join(" / ")
                  : t("battleUnknown");
              const f = fighters.find(
                (f) => f.key === member.key,
              )!;
              return (
                <tr key={targetId}>
                  <th>
                    {f.name}
                    {!!aid?.received.length && <small className="combat-ignore-detail" title={aid.received.map(r => r.name).join(", ")}>{es ? "Asiste" : "Assisting"} ×{aid.received.length}</small>}
                    {showDefense && r && (
                      <small className="combat-ignore-detail">
                        {t("battleIgnoreDefense")} {percent(r.ignore_defense)} ·{" "}
                        {t("battleIgnoreResist")} {percent(r.ignore_resistance)}
                        <br />
                        {t("battleIgnored")} {percent(r.applied_ignore)} ·{" "}
                        {t("battleEffectiveDef")}{" "}
                        {r.defense == null
                          ? t("battleUnknown")
                          : fmt.format(r.defense)}
                      </small>
                    )}
                  </th>
                  {states && (
                    <td className="combat-state-cell">
                      <StateStrip
                        items={states[f.key] ?? []}
                        name={f.name}
                        edit={() => editStates(f.key)}
                      />
                    </td>
                  )}
                  <td>
                    {crit && <button type="button" className="combat-aid-toggle" aria-pressed={criticalApplied}
                      aria-label={(es ? "Crítico en " : "Critical hit on ") + member.name}
                      title={crit.chance == null
                        ? (es ? "Probabilidad desconocida. Pulsa para suponer un crítico." : "Chance unknown. Click to assume a critical hit.")
                        : (es ? "Probabilidad de crítico" : "Critical chance") + " · " + percent(crit.chance)}
                      disabled={crit.chance === 0 || (crit.damage == null && !crit.damage_cases)}
                      onClick={() => setCritTargets(old => {
                        const next = new Set(old);
                        if (next.has(targetId)) next.delete(targetId); else next.add(targetId);
                        return next;
                      })}>
                      {criticalApplied ? "✓ " : ""}{es ? "Crít." : "Crit"} {crit.chance == null ? "?" : percent(crit.chance)}
                    </button>}
                    {hasAid && primary && (
                      <button type="button" className="combat-aid-toggle" aria-pressed={!!aid?.sent}
                        aria-label={(es ? "Asistencia para " : "Aid for ") + member.name}
                        title={!helper && eligible ? (es ? "Elige al aliado con más HP para repartir el daño." : "Choose the highest-HP ally to distribute damage.")
                          : helper?.id === targetId ? (es ? "Autoasistencia: recibe ambas partes de su golpe." : "Self-Aid: receives both shares of this hit.")
                          : (es ? "Tasa de asistencia" : "Aid Rate") + " · " + percent(member.rate)}
                        disabled={!eligible || !helper || mandatory}
                        onClick={() => setAidTargets(old => {
                          const next = new Set(old);
                          if (next.has(targetId)) next.delete(targetId); else next.add(targetId);
                          return next;
                        })}>
                        {aid?.sent ? "✓ " : ""}{es ? "Asist." : "Aid"} {member.rate == null ? "?" : fmt.format(Math.min(100,member.rate)) + "%"}
                      </button>
                    )}
                    {events.map(({ component, row }, i) => (
                      <div key={i} className="combat-event">
                        {(extras.length > 0 ||
                          (component.kind && component.kind !== "direct")) && (
                          <small>{eventName(component.kind, es)} </small>
                        )}
                        <DamageValue
                          hit={row}
                          kind={component.kind ?? "direct"}
                          source={component.source}
                          coefficient={component.coefficient}
                          label={aid && component === hit ? damageLabel(aid.damage) : amounts(row, false)}
                          aid={component === hit ? aid : undefined}
                          criticalApplied={component === hit && criticalApplied}
                        />
                      </div>
                    ))}
                    {aid && !primary && <AidReceivedValue aid={aid} />}
                  </td>
                  <td>
                    <button
                      title={t("battleChangeHp")}
                      aria-label={t("battleChangeHp") + " · " + f.name}
                      onClick={() => editHp(f)}
                    >
                      {hpAfter} ✎
                    </button>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      ) : (
        <p>{t("hitNoTarget")}</p>
      )}
      {extras.some((e) => e.kind === "burn") && (
        <small>
          {es
            ? "Quemadura estimada si sigue activa al inicio del turno del objetivo y se mantienen las estadísticas mostradas. Los HP restantes incluyen solo el daño inmediato."
            : "Estimated burn if it remains active at the target’s turn and the displayed stats still apply. Remaining HP includes immediate damage only."}
        </small>
      )}
      {primaryTargets.some((r) => r.damage_cases) && (
        <small>
          {t("battleAssumed")} · {t("battleAssumptions")}
        </small>
      )}
    </>
  );
}

function Stats({
  actor,
  formation,
  live,
  team,
  onInspect,
  onHit,
  onEdit,
  onRestore,
  pinned,
}: {
  actor: Fighter;
  formation: ManualFormation;
  live?: NonNullable<HitReport["battle"]>["members"][number];
  team: Fighter[];
  onInspect: (f: Fighter) => void;
  onHit: () => void;
  onEdit: () => void;
  onRestore?: () => void;
  pinned: boolean;
}) {
  const [page, setPage] = useState<
    "battleLive" | "pvpCard" | "battleGear" | "battleAbilities"
  >("battleLive");
  const locale = useLocale(),
    fmt = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 });
  const gear = useEvaluation(
    page === "battleGear" ? formation : undefined,
    formationApi.evaluate,
  );
  const build = gear.result?.members.find(
    (m) => m.member_id === actor.member.member_id,
  );
  const position = team.findIndex((f) => f.key === actor.key);
  const title = t(actor.rival ? "battleRivalStats" : "battleOwnStats");
  const arrow = (step: number) => (
    <button
      aria-label={t(step < 0 ? "battlePrevNinja" : "battleNextNinja")}
      disabled={team.length < 2}
      onClick={() =>
        onInspect(team[(position + step + team.length) % team.length])
      }
    >
      {step < 0 ? "‹" : "›"}
    </button>
  );
  return (
    <section
      aria-label={title}
      className={"combat-sheet combat-board " + (actor.rival ? "rival" : "own")}
    >
      <div className="combat-sheet-title">
        <strong>{title}</strong>
        <button onClick={onEdit} aria-haspopup="dialog">{locale==="es"?"Probar cambios…":"Try changes…"}</button>
        {onRestore && <button onClick={onRestore}>{locale==="es"?"Restaurar inventario":"Restore loadout"}</button>}
        {pinned ? (
          <span className="combat-pinned">{t("battlePinned")}</span>
        ) : (
          <button onClick={onHit}>{t("battleShowHit")}</button>
        )}
      </div>
      <div className="combat-sheet-nav">
        {arrow(-1)}
        <Media
          id={actor.ninja?.portrait_id}
          name={actor.name}
          className="combat-portrait"
        />
        <div>
          <strong>{actor.name}</strong>
          <small>
            {actor.member.member_id === 0 ? (
              (mainTalent(formation.main?.talent)?.name ?? t("fbMainNote"))
            ) : (
              <Nature code={actor.member.build.profile.nature} label />
            )}{" "}
            · {position + 1}/{team.length}
          </small>
        </div>
        {arrow(1)}
      </div>
      <div className="combat-tabs">
        {(
          ["battleLive", "pvpCard", "battleGear", "battleAbilities"] as const
        ).map((p) => (
          <button key={p} aria-pressed={p === page} onClick={() => setPage(p)}>
            {t(p)}
          </button>
        ))}
      </div>
      {page === "battleAbilities" ? (
        <CombatAbilities
          key={actor.key + ":" + actor.member.build.profile.character_id + ":" + actor.member.build.profile.awakening_stage}
          awakeningStage={actor.member.build.profile.awakening_stage}
          characterId={actor.member.build.profile.character_id}
          isMain={actor.member.member_id === 0}
          talent={formation.main?.talent}
          skill={formation.main?.skill}
        />
      ) : page === "battleGear" ? (
        <>
          <RequestMessages requests={[gear]} />
          <CombatLoadout build={gear.pending ? undefined : build} />
        </>
      ) : (
        <>
          <dl className="combat-stat-list">
            {(Object.keys(statLabels) as (keyof typeof statLabels)[]).map(
              (k) => {
                const base = actor.member.build.pvp?.[k],
                  rate = k.endsWith("_bps");
                const v =
                  page === "pvpCard"
                    ? base == null
                      ? null
                      : base / (rate ? 100 : 1)
                    : k === "speed"
                      ? actor.opening?.speed == null
                        ? null
                        : actor.opening.speed *
                          (1 + (live?.stats.speed_effect_points ?? 0) / 100)
                      : k === "hp"
                        ? live?.hp
                        : live?.stats[k];
                return (
                  <div key={k}>
                    <dt>{t(k === "initial_fury" && page === "battleLive" ? "battleFury" : statLabels[k])}</dt>
                    <dd>
                      {v == null
                        ? t("battleUnknown")
                        : fmt.format(v) + (rate ? " %" : "")}
                    </dd>
                  </div>
                );
              },
            )}
          </dl>
          {page === "battleLive" && <small>{t("battleHpRule")}</small>}
        </>
      )}
    </section>
  );
}
