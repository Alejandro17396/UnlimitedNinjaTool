import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ComponentProps,
  type RefObject,
} from "react";
import { createPortal } from "react-dom";
import {
  accessoryBuilderApi,
  equipmentBuilderApi,
  errorMessage,
  formationApi,
  ninjaBuilderApi,
  type AccessoryLoadout,
  type ChangeOutcome,
  type EquipmentLoadout,
  type FormationIssue,
  type ManualFormation,
  type MemberSource,
  type NinjaBuildDraft,
  type NinjaProfile,
  type ReplaceCandidate,
  type Summary,
} from "./api";
import { FormationDocumentControls } from "./FormationDocument";
import {
  CapacityDialog,
  ProtectDialog,
  SaveNinjaDialog,
} from "./FormationDialogs";
import { FormationStrip } from "./FormationStrip";
import {
  memberOf,
  persistKey,
  type FormationSession,
  type FormationUpdate,
} from "./formationSession";
import { t, tf, useUiTextState } from "./i18n";
import { NinjaBuildEditor, type NinjaTab } from "./NinjaBuildEditor";
import { NinjaDetails } from "./NinjaDetails";
import { NinjaSelector } from "./NinjaSelector";
import { viewOfFormationMember } from "./ninjaView";
import { PopoverProvider } from "./PopoverProvider";
import { Modal } from "./SavedDialogs";
import { SavedNinjaPicker } from "./SavedNinjaPicker";
import { useBuilderOptions } from "./useBuilderOptions";
import { useEvaluation } from "./useEvaluation";
import { useFormationEvaluation } from "./useFormationEvaluation";

/** What a flow that composes the Formation is about: a new member, or the one a build replaces. */
type Target = { kind: "add" } | { kind: "replace"; memberId: number };
type Flow =
  | { step: "source"; target: Target }
  | { step: "catalogue"; target: Target }
  | { step: "saved"; target: Target };
/** A destructive change waiting for the user's choice. Everything it needs is captured here. */
interface Protection {
  kind: "replace" | "remove";
  memberId: number;
  name: string;
  /** The build as it was when the choice was offered: what a copy saves and what must still match. */
  build: NinjaBuildDraft;
  source?: MemberSource;
  epoch: number;
  token: number;
}

/** Applies `change` to the member with that identity, wherever it is now. */
const editMember = (
  formation: ManualFormation,
  memberId: number,
  change: (build: NinjaBuildDraft) => NinjaBuildDraft,
): ManualFormation => ({
  ...formation,
  members: formation.members.map((m) =>
    m && m.member_id === memberId ? { ...m, build: change(m.build) } : m,
  ),
});

/**
 * The Formation Builder host (M11): the strip of members, one shared Ninja editor for the selected
 * member, the Formation as a document and the flows that compose it. It owns the draft and asks
 * Rust to validate every composition change and to evaluate the whole Formation after every
 * mechanical one; it decides no rule and adds no number.
 *
 * Nothing destructive happens by itself: adding never replaces silently, and replacing or removing
 * a member always offers to save its complete build first. Every answer that arrives later is
 * checked against the document epoch, the latest operation and the member it was for, so a late
 * answer can never remove or replace another member, publish another document's result or clear
 * its unsaved state.
 */
export function FormationBuilder({
  session,
  update,
}: {
  session: FormationSession;
  update: FormationUpdate;
}) {
  const { formation } = session;
  const evaluation = useFormationEvaluation(formation, session.epoch);
  // The Library options of Equipment and Accessories are loaded ONCE for the whole workspace and
  // shared by the editor of whichever member is selected: switching members never reloads them.
  const equipmentOptions = useBuilderOptions(equipmentBuilderApi.options);
  const accessoryOptions = useBuilderOptions(accessoryBuilderApi.options);
  const latest = useRef(session);
  latest.current = session;
  const operation = useRef(0);

  const [flow, setFlow] = useState<Flow>();
  const [capacity, setCapacity] = useState<{
    name: string;
    source: MemberSource;
    issues: FormationIssue[];
    candidates: ReplaceCandidate[];
    epoch: number;
  }>();
  const [protection, setProtection] = useState<Protection>();
  const [saving, setSaving] = useState(false);
  const [protectBusy, setProtectBusy] = useState(false);
  const [protectError, setProtectError] = useUiTextState();
  const [details, setDetails] = useState(false);
  const [notice, setNotice] = useUiTextState();
  const [error, setError] = useUiTextState();
  const addRef = useRef<HTMLButtonElement>(null);
  const restore = useRef<HTMLElement | null>(null);
  const changeRef = useRef<HTMLButtonElement>(null);
  const detailsRef = useRef<HTMLButtonElement>(null);

  // The member the editor shows: the selected one if it is still there, else the first.
  const members = formation.members.flatMap((m) => m ?? []);
  const selected =
    memberOf(formation, session.selected)?.member_id ??
    members[0]?.member_id ??
    null;
  useEffect(() => {
    if (selected !== session.selected)
      update((s) => (s.selected === selected ? s : { ...s, selected }));
  }, [selected, session.selected, update]);
  const member = memberOf(formation, selected);
  const results = useMemo(
    () =>
      new Map(evaluation.result?.members.map((m) => [m.member_id, m]) ?? []),
    [evaluation.result],
  );
  const view = useMemo(
    () =>
      evaluation.result && selected !== null
        ? viewOfFormationMember(evaluation.result, selected, () =>
            formationApi.inspect(latest.current.formation, selected),
          )
        : undefined,
    [evaluation.result, selected],
  );

  /** Whether the work an answer was asked for still belongs to the workspace. */
  const current = (token: number, epoch: number, key: string) =>
    token === operation.current &&
    latest.current.epoch === epoch &&
    persistKey(latest.current.formation) === key;
  const stale = () => setNotice(() => t("fbStaleNotice"));
  /** Takes a Formation Rust accepted; the evaluation that follows is the effect of the change. */
  const adopt = useCallback(
    (next: ManualFormation, memberId: number | null) =>
      update((s) => ({
        ...s,
        formation: next,
        selected: memberId ?? s.selected,
      })),
    [update],
  );

  const cancelFlows = () => {
    operation.current += 1;
    setFlow(undefined);
    setCapacity(undefined);
    setProtection(undefined);
    setSaving(false);
    setProtectBusy(false);
    setProtectError("");
  };

  // ---- Adding: from the catalogue or from a Saved Ninja Build; Rust validates and places it.
  function startAdd(opener?: HTMLElement | null) {
    restore.current = opener ?? addRef.current;
    operation.current += 1;
    setFlow({ step: "source", target: { kind: "add" } });
  }
  function submitSource(target: Target, source: MemberSource, label: string) {
    setFlow(undefined);
    const base = latest.current.formation;
    const epoch = latest.current.epoch;
    const key = persistKey(base);
    const token = ++operation.current;
    const request =
      target.kind === "add"
        ? formationApi.add(base, source)
        : formationApi.replace(base, target.memberId, source);
    request
      .then((outcome) => {
        if (!current(token, epoch, key)) {
          if (token === operation.current) stale();
          return;
        }
        resolve(target, source, label, outcome, token, epoch);
      })
      .catch((e) => {
        if (token === operation.current) setError(() => errorMessage(e));
      });
  }
  function resolve(
    target: Target,
    source: MemberSource,
    label: string,
    outcome: ChangeOutcome,
    token: number,
    epoch: number,
  ) {
    setError("");
    if (outcome.status === "REJECTED") {
      setCapacity({
        name: label,
        source,
        issues: outcome.issues,
        candidates: outcome.replace_candidates,
        epoch,
      });
      return;
    }
    if (target.kind === "add") {
      if (outcome.formation) adopt(outcome.formation, outcome.member_id);
      return;
    }
    if (outcome.status === "UNCHANGED") {
      setNotice(() => t("fbUnchangedNotice"));
      return;
    }
    // Replacing destroys the member's whole configuration: offer to save it first.
    const old = memberOf(latest.current.formation, target.memberId);
    if (!old) return stale();
    setProtectError("");
    setProtection({
      kind: "replace",
      memberId: target.memberId,
      name:
        results.get(target.memberId)?.ninja.name ??
        old.build.profile.character_id,
      build: old.build,
      source,
      epoch,
      token,
    });
  }
  function startRemove(memberId: number, opener: HTMLElement | null) {
    const old = memberOf(latest.current.formation, memberId);
    if (!old) return;
    restore.current = opener;
    const token = ++operation.current;
    setProtectError("");
    setProtection({
      kind: "remove",
      memberId,
      name: results.get(memberId)?.ninja.name ?? old.build.profile.character_id,
      build: old.build,
      epoch: latest.current.epoch,
      token,
    });
  }

  /**
   * Carries out the protected change. It re-reads the workspace, checks that the member is still
   * the one the choice was about and still has the build that was captured, and lets Rust validate
   * the result again before anything changes.
   */
  async function carryOut(p: Protection): Promise<"done" | "kept"> {
    const now = latest.current;
    const old = memberOf(now.formation, p.memberId);
    if (
      p.token !== operation.current ||
      now.epoch !== p.epoch ||
      !old ||
      JSON.stringify(old.build) !== JSON.stringify(p.build)
    ) {
      setProtection(undefined);
      stale();
      return "kept";
    }
    const base = now.formation;
    const key = persistKey(base);
    try {
      const outcome =
        p.kind === "remove"
          ? await formationApi.remove(base, p.memberId)
          : await formationApi.replace(base, p.memberId, p.source!);
      if (!current(p.token, p.epoch, key)) {
        setProtection(undefined);
        if (p.token === operation.current) stale();
        return "kept";
      }
      setProtection(undefined);
      if (outcome.status === "REJECTED") {
        setCapacity({
          name: p.name,
          source: p.source ?? { kind: "CATALOGUE", character_id: "" },
          issues: outcome.issues,
          candidates: [],
          epoch: p.epoch,
        });
        return "kept";
      }
      if (outcome.formation)
        adopt(
          outcome.formation,
          p.kind === "remove" ? null : outcome.member_id,
        );
      return "done";
    } catch (e) {
      if (p.token === operation.current) setProtectError(() => errorMessage(e));
      return "kept";
    }
  }
  async function continueWithout(p: Protection) {
    if (protectBusy) return;
    setProtectBusy(true);
    try {
      await carryOut(p);
    } finally {
      setProtectBusy(false);
    }
  }

  const move = (memberId: number, to: number) => {
    const base = latest.current.formation;
    const epoch = latest.current.epoch;
    const key = persistKey(base);
    const token = ++operation.current;
    formationApi
      .move(base, memberId, to)
      .then((outcome) => {
        if (!current(token, epoch, key)) return;
        if (outcome.formation) adopt(outcome.formation, null);
      })
      .catch((e) => {
        if (token === operation.current) setError(() => errorMessage(e));
      });
  };

  const name = (id: number) =>
    results.get(id)?.ninja.name ??
    memberOf(formation, id)?.build.profile.character_id ??
    "";
  const profileOf = (id: number) => memberOf(formation, id)?.build.profile;
  const patch = (memberId: number) => (change: Partial<NinjaProfile>) =>
    update((s) => ({
      ...s,
      formation: editMember(s.formation, memberId, (b) => ({
        ...b,
        profile: { ...b.profile, ...change },
      })),
    }));

  return (
    <PopoverProvider scope="formation-builder">
      <section
        className="equipment-builder ninja-builder formation-builder"
        aria-label={t("FormationBuilder")}
      >
        <header className="builder-heading">
          <div>
            <span className="eyebrow">{t("fbEyebrow")}</span>
            <h1>{t("FormationBuilder")}</h1>
            <p className="muted">{t("fbIntro")}</p>
          </div>
        </header>
        <p className="notice">{t("fbNotice")}</p>
        <div className="ninja-toolbar">
          <FormationDocumentControls session={session} update={update} />
        </div>
        <FormationStrip
          formation={formation}
          selected={selected}
          results={results}
          pending={evaluation.pending}
          addRef={addRef}
          onSelect={(id) =>
            update((s) => (s.selected === id ? s : { ...s, selected: id }))
          }
          onAdd={() => startAdd()}
          onMove={move}
          onRemove={startRemove}
        />
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        {evaluation.error && (
          <div role="alert" className="error">
            {evaluation.error}{" "}
            <button onClick={evaluation.retry}>{t("retry")}</button>
          </div>
        )}
        {(equipmentOptions.error || accessoryOptions.error) && (
          <div role="alert" className="error">
            {equipmentOptions.error || accessoryOptions.error}{" "}
            <button
              onClick={() => {
                if (equipmentOptions.error) equipmentOptions.retry();
                if (accessoryOptions.error) accessoryOptions.retry();
              }}
            >
              {t("retry")}
            </button>
          </div>
        )}
        {evaluation.result &&
          evaluation.result.issues.some((i) => i.scope === "FORMATION") && (
            <section
              className="build-issues"
              aria-label={t("fbFormationIssues")}
            >
              <h2>{t("fbFormationIssues")}</h2>
              <ul>
                {evaluation.result.issues
                  .filter((i) => i.scope === "FORMATION")
                  .map((i, n) => (
                    <li key={`${i.code}-${n}`}>{i.message}</li>
                  ))}
              </ul>
            </section>
          )}
        {member ? (
          <MemberEditor
            // A different member is a different editor: its choosers, filters and pages start
            // fresh, and nothing opened for the previous one can act on this one.
            key={member.member_id}
            build={member.build}
            memberId={member.member_id}
            tab={session.tabs[member.member_id] ?? "equipment"}
            shared={{
              equipment: equipmentOptions.data,
              accessories: accessoryOptions.data,
            }}
            view={view}
            pending={evaluation.pending}
            changeRef={changeRef}
            detailsRef={detailsRef}
            onTab={(tab) =>
              update((s) => ({
                ...s,
                tabs: { ...s.tabs, [member.member_id]: tab },
              }))
            }
            onProfile={patch(member.member_id)}
            onEquipment={(equipment) =>
              update((s) => ({
                ...s,
                formation: editMember(s.formation, member.member_id, (b) => ({
                  ...b,
                  equipment,
                })),
              }))
            }
            onAccessories={(accessories) =>
              update((s) => ({
                ...s,
                formation: editMember(s.formation, member.member_id, (b) => ({
                  ...b,
                  accessories,
                })),
              }))
            }
            onReplace={() => {
              restore.current = changeRef.current;
              operation.current += 1;
              setFlow({
                step: "source",
                target: { kind: "replace", memberId: member.member_id },
              });
            }}
            onDetails={() => setDetails(true)}
          />
        ) : (
          <section className="ninja-empty" aria-label={t("fbEmpty")}>
            <span className="seal" aria-hidden="true">
              忍
            </span>
            <h2>{t("fbEmpty")}</h2>
            <p className="muted">{t("fbEmptyHint")}</p>
            <button className="primary" onClick={() => startAdd()}>
              {t("fbAdd")}
            </button>
          </section>
        )}
        {details && member && (
          <NinjaDetails
            characterId={member.build.profile.character_id}
            stage={member.build.profile.awakening_stage}
            stageLabel={
              results.get(member.member_id)?.ninja.awakening.label ??
              member.build.profile.awakening_stage
            }
            trigger={detailsRef}
            onClose={() => setDetails(false)}
          />
        )}
        {flow?.step === "source" && (
          <SourceDialog
            target={flow.target}
            targetName={
              flow.target.kind === "replace" ? name(flow.target.memberId) : ""
            }
            restore={restore}
            onCancel={cancelFlows}
            onCatalogue={() =>
              setFlow({ step: "catalogue", target: flow.target })
            }
            onSaved={() => setFlow({ step: "saved", target: flow.target })}
          />
        )}
        {flow?.step === "catalogue" && (
          <NinjaSelector
            current={
              flow.target.kind === "replace"
                ? (profileOf(flow.target.memberId)?.character_id ?? null)
                : null
            }
            trigger={restore as RefObject<HTMLButtonElement | null>}
            onClose={cancelFlows}
            onSelect={(ninja: Summary) =>
              submitSource(
                flow.target,
                { kind: "CATALOGUE", character_id: ninja.id },
                ninja.name,
              )
            }
          />
        )}
        {flow?.step === "saved" && (
          <SavedNinjaPicker
            trigger={restore as RefObject<HTMLButtonElement | null>}
            onClose={cancelFlows}
            onPick={(build, saved) =>
              submitSource(
                flow.target,
                { kind: "BUILD", build },
                saved.ninja.name ?? saved.name,
              )
            }
          />
        )}
        {capacity && (
          <CapacityDialog
            name={capacity.name}
            issues={capacity.issues}
            candidates={capacity.candidates}
            restore={restore}
            onCancel={cancelFlows}
            onReplace={(candidate) => {
              // A suggestion, not an authorization: choosing it only opens the same replacement
              // that any other member's Replace opens, with its own protection.
              const { source } = capacity;
              setCapacity(undefined);
              submitSource(
                { kind: "replace", memberId: candidate.member_id },
                source,
                capacity.name,
              );
            }}
          />
        )}
        {protection && !saving && (
          <ProtectDialog
            kind={protection.kind}
            name={protection.name}
            busy={protectBusy}
            error={protectError}
            restore={restore}
            onCancel={cancelFlows}
            onContinue={() => void continueWithout(protection)}
            onSaveAndContinue={() => {
              setProtectError("");
              setSaving(true);
            }}
          />
        )}
        {protection && saving && (
          <SaveNinjaDialog
            build={protection.build}
            intro={tf("fbSaveNinjaIntro", { name: protection.name })}
            restore={restore}
            onCancel={cancelFlows}
            onLate={(saved) =>
              setNotice(() => tf("fbSavedOnlyNotice", { name: saved.name }))
            }
            onSaved={(saved) => {
              // The copy exists. Whether the change may still go ahead is decided now, against the
              // workspace as it is now.
              const p = protection;
              setSaving(false);
              void (async () => {
                // Saved and changed: say so. Saved but the change did not go ahead (the
                // workspace moved on, or Rust refused it): the copy stays and so does the member.
                const result = await carryOut(p);
                setNotice(() =>
                  result === "done"
                    ? tf("fbSavedNinjaNotice", { name: saved.name })
                    : tf("fbSavedOnlyNotice", { name: saved.name }),
                );
              })();
            }}
          />
        )}
        {notice &&
          createPortal(
            <div className="saved-toast" role="status">
              <span>{notice}</span>
              <button type="button" onClick={() => setNotice("")}>
                {t("svDismiss")}
              </button>
            </div>,
            document.body,
          )}
      </section>
    </PopoverProvider>
  );
}

/** One Ninja editor, for the selected member, shared with the Ninja Builder. */
function MemberEditor({
  build,
  tab,
  shared,
  view,
  pending,
  changeRef,
  detailsRef,
  onTab,
  onProfile,
  onEquipment,
  onAccessories,
  onReplace,
  onDetails,
}: {
  build: NinjaBuildDraft;
  memberId: number;
  tab: NinjaTab;
  shared: ComponentProps<typeof NinjaBuildEditor>["shared"];
  view: ReturnType<typeof viewOfFormationMember>;
  pending: boolean;
  changeRef: RefObject<HTMLButtonElement | null>;
  detailsRef: RefObject<HTMLButtonElement | null>;
  onTab: (tab: NinjaTab) => void;
  onProfile: (change: Partial<NinjaProfile>) => void;
  onEquipment: (next: EquipmentLoadout) => void;
  onAccessories: (next: AccessoryLoadout) => void;
  onReplace: () => void;
  onDetails: () => void;
}) {
  const ninjaId = build.profile.character_id;
  const options = useEvaluation(ninjaId, ninjaBuilderApi.options);
  const ready =
    options.result && options.result.character_id === ninjaId
      ? options.result
      : undefined;
  return (
    <NinjaBuildEditor
      profile={build.profile}
      equipment={build.equipment}
      accessories={build.accessories}
      onProfile={onProfile}
      onEquipment={onEquipment}
      onAccessories={onAccessories}
      tab={tab}
      onTab={onTab}
      ninjaOptions={ready}
      shared={shared}
      result={view}
      pending={pending}
      inFormation
      changeLabel={t("fbReplaceNinja")}
      changeRef={changeRef}
      detailsRef={detailsRef}
      onChange={onReplace}
      onDetails={onDetails}
      optionsError={
        options.error
          ? { message: options.error, retry: options.retry }
          : undefined
      }
    />
  );
}

/** Where a new Ninja comes from. Choosing a source changes nothing yet. */
function SourceDialog({
  target,
  targetName,
  restore,
  onCancel,
  onCatalogue,
  onSaved,
}: {
  target: Target;
  targetName: string;
  restore: RefObject<HTMLElement | null>;
  onCancel: () => void;
  onCatalogue: () => void;
  onSaved: () => void;
}) {
  const replace = target.kind === "replace";
  return (
    <Modal
      title={
        replace
          ? tf("fbSourceReplaceTitle", { name: targetName })
          : t("fbSourceAddTitle")
      }
      role="dialog"
      restore={restore}
      onCancel={onCancel}
    >
      <p className="muted">
        {t(replace ? "fbSourceReplaceHint" : "fbSourceAddHint")}
      </p>
      <div className="modal-actions source-actions">
        <button type="button" onClick={onCancel}>
          {t("svCancel")}
        </button>
        <button type="button" className="primary" onClick={onCatalogue}>
          {t("fbFromCatalogue")}
        </button>
        <button type="button" className="primary" onClick={onSaved}>
          {t("fbFromSaved")}
        </button>
      </div>
    </Modal>
  );
}
