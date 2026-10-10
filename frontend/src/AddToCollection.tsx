import { useEffect, useId, useRef, useState, type RefObject } from "react";
import { errorMessage } from "./api";
import {
  collectionsApi,
  type CandidateEntity,
  type Collection,
  type CollectionDomain,
  type StagePolicy,
} from "./collectionsApi";
import { t, tf, useUiTextState } from "./i18n";
import { DrawerFrame } from "./SemanticFilters";

const ALL_STAGES: StagePolicy = { type: "ALL_REGISTERED_STAGES" };
export const policyValue = (policy: StagePolicy | null | undefined) =>
  policy?.type === "EXACT_STAGE" ? `E:${policy.stage}` : "ALL";
export const policyOf = (value: string): StagePolicy =>
  value.startsWith("E:")
    ? { type: "EXACT_STAGE", stage: value.slice(2) }
    : ALL_STAGES;

/** The stage policy chooser of a set membership: every registered stage, or exactly one. */
export function StagePolicySelect({
  label,
  stages,
  value,
  onChange,
  disabled,
}: {
  label: string;
  stages: string[];
  value: StagePolicy | null | undefined;
  onChange: (policy: StagePolicy) => void;
  disabled?: boolean;
}) {
  const current = policyValue(value);
  return (
    <select
      aria-label={label}
      value={current}
      disabled={disabled}
      onChange={(e) => onChange(policyOf(e.target.value))}
    >
      <option value="ALL">{t("coPolicyAll")}</option>
      {current.startsWith("E:") && !stages.includes(current.slice(2)) && (
        // A stage the catalogue no longer registers stays visible: it is not silently replaced.
        <option value={current}>
          {tf("coPolicyExact", { stage: current.slice(2) })}
        </option>
      )}
      {stages.map((stage) => (
        <option key={stage} value={`E:${stage}`}>
          {tf("coPolicyExact", { stage })}
        </option>
      ))}
    </select>
  );
}

/**
 * "Add to Collection": a drawer that puts one Ninja, or one Equipment/Accessory SET, into the
 * Collections of its domain (it may belong to several). It is neither Equip nor Save Loadout: for a
 * set the membership belongs to the WHOLE set with the stage policy chosen here, whichever piece
 * the action started from.
 */
export function AddToCollection({
  domain,
  contentId,
  name,
  trigger,
  onClose,
}: {
  domain: CollectionDomain;
  contentId: string;
  name: string;
  trigger: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
}) {
  const [collections, setCollections] = useState<Collection[]>();
  const [entity, setEntity] = useState<CandidateEntity>();
  const [error, setError] = useUiTextState();
  const [busy, setBusy] = useState(false);
  const [policy, setPolicy] = useState<StagePolicy>(ALL_STAGES);
  const [newName, setNewName] = useState("");
  const newId = useId();
  const alive = useRef(true);
  useEffect(() => {
    alive.current = true;
    Promise.all([
      collectionsApi.list(domain),
      collectionsApi.candidates(domain),
    ])
      .then(([list, candidates]) => {
        if (!alive.current) return;
        setCollections(list);
        setEntity(candidates.find((c) => c.content_id === contentId));
      })
      .catch((e) => {
        if (alive.current) {
          setCollections([]);
          setError(() => errorMessage(e));
        }
      });
    return () => {
      alive.current = false;
    };
  }, [domain, contentId]);
  const stages = entity?.stages ?? [];
  const sets = domain !== "NINJA";
  const replace = (updated: Collection) =>
    setCollections((list) =>
      (list ?? []).map((c) => (c.id === updated.id ? updated : c)),
    );
  async function run(work: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await work();
    } catch (e) {
      setError(() => errorMessage(e));
    } finally {
      if (alive.current) setBusy(false);
    }
  }
  const add = (c: Collection) =>
    run(async () =>
      replace(
        await collectionsApi.addMember(c.id, {
          content_id: contentId,
          stage_policy: sets ? policy : null,
        }),
      ),
    );
  const remove = (c: Collection) =>
    run(async () =>
      replace(await collectionsApi.removeMember(c.id, contentId)),
    );
  const change = (c: Collection, next: StagePolicy) =>
    run(async () =>
      replace(await collectionsApi.setPolicy(c.id, contentId, next)),
    );
  const createAndAdd = () =>
    run(async () => {
      const created = await collectionsApi.create(domain, newName);
      setCollections((list) => [created, ...(list ?? [])]);
      setNewName("");
      const filled = await collectionsApi.addMember(created.id, {
        content_id: contentId,
        stage_policy: sets ? policy : null,
      });
      replace(filled);
    });
  return (
    <DrawerFrame
      title={tf("coAddToTitle", { name })}
      closeLabel={t("coAddToClose")}
      initialFocus="button"
      className="collection-drawer"
      trigger={trigger}
      onClose={onClose}
    >
      <p className="notice">
        {sets ? t("coAddToSetNote") : t("coAddToNinjaNote")}
      </p>
      {sets && (
        <div className="drawer-fields">
          <label>{t("coAddToStages")}</label>
          <StagePolicySelect
            label={tf("coAddStage", { name })}
            stages={stages}
            value={policy}
            onChange={setPolicy}
          />
        </div>
      )}
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      {!collections && <p role="status">{t("loading")}</p>}
      {collections && collections.length === 0 && (
        <p className="muted">{t("coAddToNone")}</p>
      )}
      <ul className="collection-rows">
        {(collections ?? []).map((c) => {
          const member = c.members.find((m) => m.content_id === contentId);
          return (
            <li key={c.id} className="collection-row">
              <div>
                <strong>{c.name}</strong>
                <small className="muted">
                  {" "}
                  {tf("coUsable", {
                    usable: c.usable_count,
                    total: c.member_count,
                  })}
                  {" · "}
                  {member ? t("coAddToIn") : t("coAddToNotIn")}
                </small>
              </div>
              {sets && member && (
                <StagePolicySelect
                  label={tf("coPolicy", { name: c.name })}
                  stages={stages}
                  value={member.stage_policy}
                  disabled={busy}
                  onChange={(next) => void change(c, next)}
                />
              )}
              {member ? (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void remove(c)}
                >
                  {tf("coAddToRemove", { name: c.name })}
                </button>
              ) : (
                <button
                  type="button"
                  className="primary"
                  disabled={busy}
                  onClick={() => void add(c)}
                >
                  {tf("coAddToAdd", { name: c.name })}
                </button>
              )}
            </li>
          );
        })}
      </ul>
      <form
        className="collection-new"
        onSubmit={(e) => {
          e.preventDefault();
          if (newName.trim()) void createAndAdd();
        }}
      >
        <label htmlFor={newId}>{t("coAddToNew")}</label>
        <input
          id={newId}
          value={newName}
          maxLength={80}
          onChange={(e) => setNewName(e.target.value)}
        />
        <button type="submit" disabled={busy || !newName.trim()}>
          {t("coAddToCreate")}
        </button>
      </form>
    </DrawerFrame>
  );
}

/** A small action that opens `AddToCollection` for one entity (Library and Builder surfaces). */
export function AddToCollectionButton({
  domain,
  contentId,
  name,
  label,
}: {
  domain: CollectionDomain;
  contentId: string;
  name: string;
  label?: string;
}) {
  const [open, setOpen] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  return (
    <>
      <button
        ref={trigger}
        type="button"
        className="add-to-collection"
        onClick={() => setOpen(true)}
        aria-haspopup="dialog"
        aria-label={`${label ?? t(domain === "NINJA" ? "coAddTo" : "coAddToSet")}: ${name}`}
      >
        {label ?? t(domain === "NINJA" ? "coAddTo" : "coAddToSet")}
      </button>
      {open && (
        <AddToCollection
          domain={domain}
          contentId={contentId}
          name={name}
          trigger={trigger}
          onClose={() => setOpen(false)}
        />
      )}
    </>
  );
}
