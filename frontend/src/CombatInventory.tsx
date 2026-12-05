import { useState } from "react";
import {
  accessoryBuilderApi,
  chakraNatures,
  equipmentBuilderApi,
  errorMessage,
  formationApi,
  ninjaBuilderApi,
  savedNinjaApi,
  type CardBonuses,
  type FormationMember,
  type ManualFormation,
  type NatureCode,
  type NinjaBuildDraft,
  type PvpStats,
  type Summary,
} from "./api";
import { CombatInventoryGear, type GearKind } from "./CombatInventoryGear";
import {
  adaptWeapon,
  isMember,
  projectReadings,
  searchKey,
  updateBuild,
  type Anchors,
} from "./combatInventoryReadings";
import { t, useLocale, type MessageKey } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { mainMember, mainName } from "./mainBuild";
import { mainPortrait } from "./mainPortraits";
import { Media } from "./Media";
import { Pager, usePaging } from "./Pager";
import { PopoverProvider } from "./PopoverProvider";
import { CombatAbilities } from "./CombatAbilities";
import { PvpEditor } from "./PvpEditor";
import { Modal } from "./SavedDialogs";
import { useEvaluation } from "./useEvaluation";
import "./combatInventory.css";

type Tab = GearKind | "ninja" | "build";
type Candidate = {
  key: string;
  name: string;
  id: string;
  portrait?: string | null;
  role?: string | null;
  savedId?: number;
  valid: boolean;
  detail?: string;
};
const rates: [keyof CardBonuses, MessageKey][] = [
  ["damage_rate_bps", "pvpDr"],
  ["avoid_injury_bps", "pvpAir"],
  ["crit_rate_bps", "pvpCrit"],
  ["counter_rate_bps", "pvpCounter"],
  ["aid_rate_bps", "pvpAid"],
  ["punch_rate_bps", "pvpPunch"],
  ["control_resistance_bps", "pvpCcRes"],
];
const pretty = (s: string) => displayLabel(s[0] + s.slice(1).toLowerCase());

export function CombatInventory({
  formation,
  catalogue,
  startId,
  initialAnchors,
  nextMemberId,
  rival,
  onApply,
  onClose,
}: {
  formation: ManualFormation;
  catalogue: Summary[];
  startId: number;
  initialAnchors?: Anchors;
  nextMemberId: number;
  rival: boolean;
  onApply: (
    formation: ManualFormation,
    anchors: Anchors,
    memberId: number,
  ) => void;
  onClose: () => void;
}) {
  const locale = useLocale(),
    es = locale === "es";
  const [draft, setDraft] = useState(formation),
    [anchors, setAnchors] = useState<Anchors>(initialAnchors ?? {});
  const [id, select] = useState(startId),
    [tab, setTab] = useState<Tab>("equipment"),
    [editing, setEditing] = useState(false);
  const [query, search] = useState(""),
    [role, filter] = useState(""),
    [candidate, pick] = useState("");
  const [requestedStage, setRequestedStage] = useState("");
  const [currentStage, editCurrentStage] = useState<string>();
  const [busy, setBusy] = useState(false),
    [message, notify] = useState("");
  const roster = [...draft.members.filter(isMember), mainMember(draft)];
  const member = roster.find((m) => m.member_id === id) ?? roster[0],
    build = member.build,
    main = member.member_id === 0;
  const evaluation = useEvaluation(draft, formationApi.evaluate);
  const result = evaluation.result?.members.find((m) => m.member_id === id);
  const eq = useEvaluation(true, equipmentBuilderApi.options),
    ac = useEvaluation(true, accessoryBuilderApi.options);
  const options = useEvaluation(
    main ? undefined : build.profile.character_id,
    ninjaBuilderApi.options,
  );
  const saved = useEvaluation(tab === "build" ? true : undefined, () =>
    savedNinjaApi.list(),
  );
  const waiting =
    busy ||
    evaluation.pending ||
    !result ||
    eq.pending ||
    ac.pending ||
    options.pending;
  const gear = tab === "equipment" || tab === "accessories";
  const info = (m: FormationMember) =>
    m.member_id === 0
      ? {
          name: mainName(draft),
          portrait_id: mainPortrait(draft.main?.portrait),
          role_code: "ASSAULTER",
        }
      : catalogue.find((n) => n.id === m.build.profile.character_id);
  const who = info(member),
    name = who?.name ?? build.profile.character_id;
  const tabs: Record<Tab, string> = {
    equipment: t("Equipment"),
    accessories: t("Accessories"),
    ninja: "Ninja",
    build: es ? "Build guardada" : "Saved build",
  };
  const entries: Candidate[] =
    tab === "build"
      ? (saved.result ?? []).map((b) => ({
          key: String(b.id),
          savedId: b.id,
          id: b.ninja.character_id,
          name: b.name,
          detail: [b.ninja.name, displayLabel(b.ninja.awakening_label)]
            .filter(Boolean)
            .join(" · "),
          role: b.ninja.role?.code,
          portrait: b.ninja.portrait_id,
          valid: b.can_apply,
        }))
      : catalogue.map((n) => ({
          key: n.id,
          id: n.id,
          name: n.name,
          role: n.role_code,
          portrait: n.portrait_id,
          valid: true,
        }));
  const filtered = entries.filter(
    (c) =>
      (!role || c.role === role) &&
      searchKey(c.name + " " + (c.detail ?? "") + " " + c.id).includes(
        searchKey(query),
      ),
  );
  const pager = usePaging(filtered, 6, [id, tab, query, role].join("|"));
  const chosen = filtered.find((c) => c.key === candidate);
  const candidateId = tab === "ninja" ? chosen?.id : undefined;
  const incoming = useEvaluation(candidateId, ninjaBuilderApi.options);
  const character =
    !incoming.pending && incoming.result?.character_id === candidateId
      ? incoming.result
      : undefined;
  const stages = character?.awakening_stages ?? [];
  const sameNinja = candidateId === build.profile.character_id;
  const stage =
    requestedStage ||
    (sameNinja
      ? build.profile.awakening_stage
      : stages.length === 1
        ? stages[0].stage
        : "");
  const selectedStage = stages.find((s) => s.stage === stage);
  function chooseCandidate(key: string) {
    pick(key);
    setRequestedStage("");
    notify("");
  }
  const currentBonus = result?.card_bonuses ?? {};
  const projected = anchors[id]
    ? projectReadings(anchors[id], currentBonus)
    : build.pvp;
  const original = (
    [...formation.members.filter(isMember), mainMember(formation)].find(
      (m) => m.member_id === id,
    ) ?? formation.members[draft.members.findIndex((m) => m?.member_id === id)]
  )?.build.pvp;
  function resetChoices() {
    editCurrentStage(undefined);
    search("");
    filter("");
    pick("");
    setRequestedStage("");
    notify("");
    setEditing(false);
  }
  function switchMember(newId: number) {
    select(newId);
    if (newId === 0 && !gear) setTab("equipment");
    resetChoices();
  }
  function capture() {
    if (!anchors[id])
      setAnchors((old) => ({
        ...old,
        [id]: { readings: build.pvp, bonuses: currentBonus },
      }));
  }
  function changeBuild(next: NinjaBuildDraft) {
    if (waiting) return;
    capture();
    setDraft(updateBuild(draft, id, next));
    notify("");
  }
  function correct(next?: PvpStats) {
    setAnchors((old) => ({
      ...old,
      [id]: { readings: next, bonuses: currentBonus, fixed: old[id]?.fixed },
    }));
  }
  async function replace(c: Candidate) {
    if (
      waiting ||
      main ||
      (c.savedId == null && (!selectedStage || !character))
    )
      return;
    if (c.savedId == null && sameNinja) {
      changeBuild({
        ...build,
        profile: { ...build.profile, awakening_stage: stage },
      });
      resetChoices();
      return;
    }
    setBusy(true);
    notify("");
    try {
      let next: NinjaBuildDraft;
      let feedback = "";
      if (c.savedId != null) next = await savedNinjaApi.load(c.savedId);
      else {
        if (!character || !selectedStage) return;
        next = adaptWeapon(
          {
            ...build,
            profile: {
              ...build.profile,
              character_id: c.id,
              awakening_stage: selectedStage.stage,
            },
          },
          eq.result!.pieces,
          character.weapon_rules,
        );
        if (next.equipment.weapon !== build.equipment.weapon)
          feedback = next.equipment.weapon
            ? (es ? "Arma adaptada" : "Weapon adapted") +
              " · " +
              (eq.result!.pieces.find(
                (p) => p.piece_id === next.equipment.weapon?.piece_id,
              )?.name ?? "")
            : es
              ? "Sin arma compatible para ese conjunto y etapa."
              : "No compatible weapon at this set and stage.";
      }
      const change = await formationApi.replace(
        {
          ...draft,
          next_member_id: Math.max(draft.next_member_id, nextMemberId),
        },
        id,
        {
          kind: "BUILD",
          build: next,
        },
      );
      if (!change.formation || change.member_id == null) {
        notify(change.issues.map((i) => i.message).join(" · "));
        return;
      }
      const newId = change.member_id;
      setAnchors((old) => {
        const copy = { ...old };
        delete copy[id];
        if (c.savedId == null)
          copy[newId] = old[id] ?? {
            readings: build.pvp,
            bonuses: currentBonus,
          };
        return copy;
      });
      setDraft(change.formation);
      switchMember(newId);
      notify(feedback || (es ? "En prueba" : "Previewing") + " · " + c.name);
    } catch (error) {
      notify(errorMessage(error));
    } finally {
      setBusy(false);
    }
  }
  function apply() {
    if (waiting || !evaluation.result) return;
    let team = draft;
    for (const m of roster) {
      const anchor = anchors[m.member_id],
        row = evaluation.result.members.find(
          (v) => v.member_id === m.member_id,
        );
      if (anchor && row)
        team = updateBuild(team, m.member_id, {
          ...m.build,
          pvp: projectReadings(anchor, row.card_bonuses ?? {}),
        });
    }
    onApply(team, anchors, id);
  }
  const problem =
    evaluation.error ?? eq.error ?? ac.error ?? options.error ?? saved.error;
  const blocking = evaluation.result?.issues.filter((i) => i.blocking) ?? [];
  const dirty =
    draft !== formation ||
    (initialAnchors
      ? anchors !== initialAnchors
      : Object.keys(anchors).length > 0);
  return (
    <Modal
      role="dialog"
      title={
        (es ? "Probar cambios" : "Try changes") +
        " · " +
        t(rival ? "battleRivalStats" : "battleOwnStats")
      }
      onCancel={onClose}
    >
      <PopoverProvider scope={"combat-inventory-" + id + "-" + tab}>
        <div className="ci">
          <div className="ci-roster">
            {roster.map((m) => {
              const n = info(m);
              return (
                <button
                  key={m.member_id}
                  disabled={busy}
                  aria-pressed={id === m.member_id}
                  onClick={() => switchMember(m.member_id)}
                >
                  <Media id={n?.portrait_id} name={n?.name ?? "Main"} />
                  {n?.name ?? m.build.profile.character_id}
                </button>
              );
            })}
          </div>
          <div className="ci-head">
            <div className="ci-tabs">
              {(Object.keys(tabs) as Tab[]).map((k) => (
                <button
                  key={k}
                  disabled={busy || (main && (k === "ninja" || k === "build"))}
                  aria-pressed={tab === k && !editing}
                  onClick={() => {
                    setTab(k);
                    resetChoices();
                  }}
                >
                  {tabs[k]}
                </button>
              ))}
            </div>
            <div className="ci-nature">
              <b>{name}</b>
              <span>{pretty(who?.role_code ?? "—")}</span>
              {main ? (
                <small>{es ? "Sin naturaleza" : "No nature"}</small>
              ) : (
                <select
                  aria-label={es ? "Naturaleza de chakra" : "Chakra nature"}
                  disabled={waiting}
                  value={build.profile.nature}
                  onChange={(e) =>
                    changeBuild({
                      ...build,
                      profile: {
                        ...build.profile,
                        nature: e.target.value as NatureCode,
                      },
                    })
                  }
                >
                  {(["NONE", ...chakraNatures] as const).map((n) => (
                    <option key={n} value={n}>
                      {n === "NONE"
                        ? es
                          ? "Sin asignar"
                          : "Unassigned"
                        : pretty(n)}
                    </option>
                  ))}
                </select>
              )}
            </div>
          </div>
          <div className="ci-body" aria-busy={waiting}>
            {editing ? (
              <section className="ci-well">
                <h3>
                  {t("pvpCard")} · {name}
                </h3>
                <PvpEditor
                  inline
                  key={id}
                  value={projected}
                  onChange={correct}
                />
                <button onClick={() => setEditing(false)}>
                  {es ? "Volver al inventario" : "Back to inventory"}
                </button>
              </section>
            ) : (
              <>
                {gear ? (
                  <CombatInventoryGear
                    key={id + tab}
                    kind={tab}
                    disabled={waiting}
                    build={build}
                    result={result}
                    portrait={who?.portrait_id}
                    name={name}
                    pieces={
                      (tab === "equipment" ? eq.result : ac.result)?.pieces ??
                      []
                    }
                    sets={
                      (tab === "equipment" ? eq.result : ac.result)?.sets ?? []
                    }
                    rules={options.result?.weapon_rules}
                    onLoadoutChange={(loadout) =>
                      changeBuild({ ...build, [tab]: loadout })
                    }
                  />
                ) : (
                  <div className="ci-work">
                    <section className="ci-well">
                      <h3>{name}</h3>
                      <div className="ci-identity">
                        <Media
                          id={who?.portrait_id}
                          name={name}
                          className="ci-portrait"
                        />
                        <div>
                          <b>{pretty(who?.role_code ?? "—")}</b>
                          <p>
                            {t("Equipment")} ·{" "}
                            {
                              Object.values(build.equipment).filter(Boolean)
                                .length
                            }
                            /6
                            <br />
                            {t("Accessories")} ·{" "}
                            {
                              Object.values(build.accessories).filter(Boolean)
                                .length
                            }
                            /8
                          </p>
                        </div>
                      </div>
                      {!main && (
                        <div className="ci-actions">
                          <span>
                            {t("nbAwakening")} ·{" "}
                            {displayLabel(
                              options.result?.awakening_stages.find(
                                (s) =>
                                  s.stage === build.profile.awakening_stage,
                              )?.label ?? build.profile.awakening_stage,
                            )}
                          </span>
                          {tab === "ninja" && (
                            <button
                              aria-expanded={currentStage !== undefined}
                              disabled={waiting}
                              onClick={() =>
                                editCurrentStage(
                                  currentStage === undefined
                                    ? build.profile.awakening_stage
                                    : undefined,
                                )
                              }
                            >
                              {es ? "Cambiar despertar" : "Change awakening"}
                            </button>
                          )}
                        </div>
                      )}
                      {tab === "build" ? (
                        <p>
                          {es
                            ? "La build carga su equipo, accesorios, despertar, naturaleza y lecturas PvP."
                            : "The saved build supplies gear, awakening, nature and PvP readings."}
                        </p>
                      ) : (
                        <>
                          {currentStage !== undefined && (
                            <div className="ci-actions ci-stage-editor">
                              <label>
                                {t("nbAwakening")}{" "}
                                <select
                                  value={currentStage}
                                  disabled={waiting}
                                  onChange={(e) =>
                                    editCurrentStage(e.target.value)
                                  }
                                >
                                  {options.result?.awakening_stages.map((s) => (
                                    <option key={s.stage} value={s.stage}>
                                      {displayLabel(s.label)}
                                    </option>
                                  ))}
                                </select>
                              </label>
                              <button
                                className="apply"
                                disabled={
                                  waiting ||
                                  currentStage === build.profile.awakening_stage
                                }
                                onClick={() => {
                                  changeBuild({
                                    ...build,
                                    profile: {
                                      ...build.profile,
                                      awakening_stage: currentStage,
                                    },
                                  });
                                  editCurrentStage(undefined);
                                }}
                              >
                                {es
                                  ? "Usar este despertar"
                                  : "Use this awakening"}
                              </button>
                            </div>
                          )}
                          <CombatAbilities
                            key={
                              build.profile.character_id +
                              ":" +
                              (currentStage ?? "")
                            }
                            characterId={build.profile.character_id}
                            previewStage={currentStage}
                          />
                        </>
                      )}
                    </section>
                    <section className="ci-well">
                      <h3>
                        {tab === "build"
                          ? tabs.build
                          : es
                            ? "Catálogo de ninjas"
                            : "Ninja catalogue"}
                      </h3>
                      <div className="ci-filters">
                        <input
                          type="search"
                          aria-label={es ? "Buscar ninja" : "Search ninja"}
                          placeholder={
                            es ? "Buscar por nombre…" : "Search by name…"
                          }
                          value={query}
                          onChange={(e) => search(e.target.value)}
                        />
                        <select
                          aria-label={es ? "Filtrar por rol" : "Filter by role"}
                          value={role}
                          onChange={(e) => filter(e.target.value)}
                        >
                          <option value="">
                            {es ? "Todos los roles" : "All roles"}
                          </option>
                          {["SUPPORT", "ASSAULTER", "VANGUARD"].map((r) => (
                            <option key={r} value={r}>
                              {pretty(r)}
                            </option>
                          ))}
                        </select>
                      </div>
                      <div className="ci-bag">
                        {pager.slice.map((c) => (
                          <button
                            className="ci-candidate"
                            key={c.key}
                            aria-pressed={candidate === c.key}
                            onClick={() => chooseCandidate(c.key)}
                          >
                            <Media id={c.portrait} name={c.name} />
                            <span>
                              {c.name}
                              <small>{c.detail ?? pretty(c.role ?? "—")}</small>
                            </span>
                          </button>
                        ))}
                      </div>
                      {!filtered.length && (
                        <p>{es ? "Sin coincidencias" : "No matches"}</p>
                      )}
                      <Pager
                        {...pager}
                        onPage={pager.setPage}
                        label={tabs[tab]}
                      />
                      {chosen && tab === "ninja" && !sameNinja && (
                        <small>
                          {es
                            ? "Se conservan equipo, accesorios y naturaleza. El arma se adapta al tipo de combate."
                            : "Keep gear, accessories and nature. The weapon adapts to the combat type."}
                        </small>
                      )}
                      {chosen && (
                        <div className="ci-actions">
                          <strong>{chosen.name}</strong>
                          {tab === "ninja" && (
                            <label>
                              {t("nbAwakening")}{" "}
                              <select
                                disabled={
                                  waiting || incoming.pending || !character
                                }
                                value={selectedStage?.stage ?? ""}
                                onChange={(e) =>
                                  setRequestedStage(e.target.value)
                                }
                              >
                                {!selectedStage && (
                                  <option value="">
                                    {es
                                      ? "Elige un despertar…"
                                      : "Choose an awakening…"}
                                  </option>
                                )}
                                {stages.map((s) => (
                                  <option key={s.stage} value={s.stage}>
                                    {displayLabel(s.label)}
                                  </option>
                                ))}
                              </select>
                            </label>
                          )}
                          {tab === "ninja" && incoming.error && (
                            <p role="alert">
                              {incoming.error}{" "}
                              <button onClick={incoming.retry}>
                                {t("retry")}
                              </button>
                            </p>
                          )}
                          <button
                            className="apply"
                            disabled={
                              waiting ||
                              !chosen.valid ||
                              (tab === "ninja" &&
                                (!selectedStage ||
                                  (sameNinja &&
                                    stage === build.profile.awakening_stage)))
                            }
                            onClick={() => void replace(chosen)}
                          >
                            {tab === "build"
                              ? es
                                ? "Usar build completa"
                                : "Use complete build"
                              : sameNinja
                                ? es
                                  ? "Usar este despertar"
                                  : "Use this awakening"
                                : es
                                  ? "Usar este ninja"
                                  : "Use this ninja"}
                          </button>
                        </div>
                      )}
                      {candidateId && (
                        <CombatAbilities
                          key={candidateId + ":" + stage}
                          characterId={candidateId}
                          previewStage={stage}
                        />
                      )}
                    </section>
                  </div>
                )}
                <div className="ci-readings">
                  <div className="ci-actions">
                    <strong>{t("pvpCard")}</strong>
                    <label className="ci-auto">
                      <input
                        type="checkbox"
                        checked={!anchors[id]?.fixed}
                        disabled={waiting}
                        onChange={(e) => {
                          const fixed = !e.target.checked;
                          setAnchors((old) => ({
                            ...old,
                            [id]: {
                              readings: projected,
                              bonuses: currentBonus,
                              fixed,
                            },
                          }));
                        }}
                      />
                      {es
                        ? "Ajustar porcentajes al cambiar la build"
                        : "Adjust rates when changing build"}
                    </label>
                    <button disabled={waiting} onClick={() => setEditing(true)}>
                      {es ? "Corregir estadísticas…" : "Edit readings…"}
                    </button>
                  </div>
                  <div className="ci-rates">
                    {rates.map(([k, label]) => {
                      const v = projected?.[k],
                        was = original?.[k];
                      return (
                        <div key={k}>
                          <small>{t(label)}</small>
                          <b>
                            {v == null
                              ? "—"
                              : (v / 100).toLocaleString(locale) + " %"}
                          </b>
                          {v != null && was != null && was !== v && (
                            <em>
                              {(v - was > 0 ? "+" : "") +
                                ((v - was) / 100).toLocaleString(locale)}
                            </em>
                          )}
                        </div>
                      );
                    })}
                  </div>
                </div>
              </>
            )}
          </div>
          <footer className="ci-actions">
            <small role="status">
              {problem ||
                message ||
                blocking.map((p) => p.message).join(" · ") ||
                (waiting
                  ? es
                    ? "Actualizando…"
                    : "Updating…"
                  : es
                    ? "Solo para este combate"
                    : "This combat only")}
            </small>
            <button onClick={onClose}>{es ? "Cancelar" : "Cancel"}</button>
            <button
              className="apply"
              disabled={waiting || !!problem || blocking.length > 0 || !dirty}
              onClick={apply}
            >
              {es ? "Aplicar al combate" : "Apply to combat"}
            </button>
          </footer>
        </div>
      </PopoverProvider>
    </Modal>
  );
}
