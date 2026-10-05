import { useEffect, useMemo, useRef, useState } from "react";
import { errorMessage } from "./api";
import { StagePolicySelect } from "./AddToCollection";
import {
  collectionsApi,
  type CandidateEntity,
  type Collection,
  type CollectionDomain,
  type CollectionMember,
} from "./collectionsApi";
import { t, tf } from "./i18n";
import { Media } from "./Media";
import { ConfirmDialog, NameDialog } from "./SavedDialogs";

const DOMAINS: CollectionDomain[] = ["NINJA", "EQUIPMENT", "ACCESSORY"];
const domainLabel = (d: CollectionDomain) =>
  t(
    d === "NINJA"
      ? "coDomainNINJA"
      : d === "EQUIPMENT"
        ? "coDomainEQUIPMENT"
        : "coDomainACCESSORY",
  );
const usableText = (c: { usable_count: number; member_count: number }) =>
  tf("coUsable", { usable: c.usable_count, total: c.member_count });

/**
 * Collections / Generation Pools (Library). Create, rename and delete Collections of one kind
 * (Ninjas, Equipment, Accessories), see their members, add and remove them and change the stage
 * policy of a set. A Collection says which candidates may take part in Generator searches; it is not
 * a Saved Loadout and holds no pieces or quantities. Rust decides what the current catalogue can
 * use (`8/10`); nothing is derived here and nothing a Generator already started is touched.
 */
export function Collections() {
  const [domain, setDomain] = useState<CollectionDomain>("NINJA");
  const [list, setList] = useState<Collection[]>();
  const [failed, setFailed] = useState("");
  const [selected, setSelected] = useState<number>();
  const [dialog, setDialog] = useState<"new" | "rename" | "delete">();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const opener = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    let live = true;
    setList(undefined);
    setFailed("");
    setSelected(undefined);
    collectionsApi
      .list(domain)
      .then((rows) => {
        if (live) setList(rows);
      })
      .catch((e) => {
        if (live) setFailed(errorMessage(e));
      });
    return () => {
      live = false;
    };
  }, [domain]);

  const current = list?.find((c) => c.id === selected);
  const replace = (updated: Collection) =>
    setList((rows) =>
      (rows ?? []).map((c) => (c.id === updated.id ? updated : c)),
    );
  async function act(work: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await work();
      return true;
    } catch (e) {
      setError(errorMessage(e));
      return false;
    } finally {
      setBusy(false);
    }
  }
  const close = () => {
    setDialog(undefined);
    setError("");
  };

  return (
    <section className="collections" aria-label={t("Collections")}>
      <header className="builder-heading">
        <div>
          <span className="eyebrow">{t("coEyebrow")}</span>
          <h1>{t("Collections")}</h1>
          <p className="muted">{t("coIntro")}</p>
        </div>
      </header>
      <p className="notice">{t("coNotice")}</p>
      <div
        className="collection-domains"
        role="tablist"
        aria-label={t("coDomains")}
      >
        {DOMAINS.map((d) => (
          <button
            key={d}
            role="tab"
            aria-selected={domain === d}
            disabled={busy}
            onClick={() => setDomain(d)}
          >
            {domainLabel(d)}
          </button>
        ))}
      </div>
      {failed && (
        <div role="alert" className="error">
          <p>{t("coUnavailable")}</p>
          <p>{failed}</p>
        </div>
      )}
      <div className="collections-layout">
        <section className="collection-list" aria-label={t("coListLabel")}>
          <div className="collection-list-top">
            <h2>{t("coList")}</h2>
            <button
              ref={opener}
              type="button"
              className="primary"
              disabled={!list}
              onClick={() => setDialog("new")}
            >
              {t("coNew")}
            </button>
          </div>
          {!list && !failed && <p role="status">{t("loading")}</p>}
          {list && list.length === 0 && (
            <div className="empty">
              <p>{t("coListEmpty")}</p>
              <p className="muted">{t("coListEmptyHint")}</p>
            </div>
          )}
          <ul>
            {(list ?? []).map((c) => (
              <li key={c.id}>
                <button
                  type="button"
                  aria-pressed={selected === c.id}
                  onClick={() => setSelected(c.id)}
                >
                  <strong>{c.name}</strong>
                  <small title={t("coUsableTitle")}>{usableText(c)}</small>
                </button>
              </li>
            ))}
          </ul>
        </section>
        <section
          className="collection-detail"
          aria-label={current?.name ?? t("coMembers")}
        >
          {!current ? (
            <p className="muted">{t("coNoSelection")}</p>
          ) : (
            <CollectionDetail
              key={current.id}
              collection={current}
              busy={busy}
              error={dialog ? "" : error}
              onRename={() => setDialog("rename")}
              onDelete={() => setDialog("delete")}
              onChange={replace}
              act={act}
            />
          )}
        </section>
      </div>
      {dialog === "new" && (
        <NameDialog
          title={t("coNewTitle")}
          intro={t("coNewIntro")}
          initial=""
          confirm={t("coCreate")}
          busy={busy}
          error={error}
          restore={opener}
          onCancel={close}
          onSubmit={(name) =>
            void act(async () => {
              const created = await collectionsApi.create(domain, name);
              setList((rows) => [created, ...(rows ?? [])]);
              setSelected(created.id);
            }).then((ok) => ok && close())
          }
        />
      )}
      {dialog === "rename" && current && (
        <NameDialog
          title={t("coRenameTitle")}
          initial={current.name}
          confirm={t("coRename")}
          busy={busy}
          error={error}
          restore={opener}
          onCancel={close}
          onSubmit={(name) =>
            void act(async () => {
              replace(await collectionsApi.rename(current.id, name));
            }).then((ok) => ok && close())
          }
        />
      )}
      {dialog === "delete" && current && (
        <ConfirmDialog
          title={t("coDeleteTitle")}
          body={tf("coDeleteBody", {
            name: current.name,
            count: current.member_count,
          })}
          confirm={t("coDelete")}
          danger
          busy={busy}
          error={error}
          restore={opener}
          onCancel={close}
          onConfirm={() =>
            void act(async () => {
              await collectionsApi.remove(current.id);
              setList((rows) =>
                (rows ?? []).filter((c) => c.id !== current.id),
              );
              setSelected(undefined);
            }).then((ok) => ok && close())
          }
        />
      )}
    </section>
  );
}

function CollectionDetail({
  collection,
  busy,
  error,
  onRename,
  onDelete,
  onChange,
  act,
}: {
  collection: Collection;
  busy: boolean;
  error: string;
  onRename: () => void;
  onDelete: () => void;
  onChange: (updated: Collection) => void;
  act: (work: () => Promise<void>) => Promise<boolean>;
}) {
  const sets = collection.domain !== "NINJA";
  const [entities, setEntities] = useState<CandidateEntity[]>();
  const [query, setQuery] = useState("");
  useEffect(() => {
    let live = true;
    collectionsApi
      .candidates(collection.domain)
      .then((rows) => {
        if (live) setEntities(rows);
      })
      .catch(() => {
        if (live) setEntities([]);
      });
    return () => {
      live = false;
    };
  }, [collection.domain]);
  const stagesOf = (id: string) =>
    entities?.find((e) => e.content_id === id)?.stages ?? [];
  const inCollection = useMemo(
    () => new Set(collection.members.map((m) => m.content_id)),
    [collection.members],
  );
  const needle = query.trim().toLowerCase();
  const matches = (entities ?? []).filter(
    (e) => !needle || e.name.toLowerCase().includes(needle),
  );
  return (
    <>
      <div className="collection-detail-top">
        <div>
          <h2>{collection.name}</h2>
          <p className="muted" title={t("coUsableTitle")}>
            {usableText(collection)}
          </p>
        </div>
        <div className="collection-actions">
          <button type="button" disabled={busy} onClick={onRename}>
            {t("coRename")}
          </button>
          <button type="button" disabled={busy} onClick={onDelete}>
            {t("coDelete")}
          </button>
        </div>
      </div>
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      <h3>{t("coMembers")}</h3>
      {collection.members.length === 0 && (
        <p className="muted">{t("coMembersEmpty")}</p>
      )}
      <ul className="collection-members">
        {collection.members.map((m) => (
          <MemberRow
            key={m.content_id}
            member={m}
            sets={sets}
            stages={m.registered_stages}
            busy={busy}
            onPolicy={(policy) =>
              void act(async () =>
                onChange(
                  await collectionsApi.setPolicy(
                    collection.id,
                    m.content_id,
                    policy,
                  ),
                ),
              )
            }
            onRemove={() =>
              void act(async () =>
                onChange(
                  await collectionsApi.removeMember(
                    collection.id,
                    m.content_id,
                  ),
                ),
              )
            }
          />
        ))}
      </ul>
      {collection.members.some((m) => m.status !== "USABLE") && (
        <p className="muted">{t("coKeptNote")}</p>
      )}
      <h3>{t("coAdd")}</h3>
      {sets && <p className="muted">{t("coPolicyHint")}</p>}
      <label htmlFor="collection-add-search">{t("coAddSearch")}</label>
      <input
        id="collection-add-search"
        type="search"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      {entities && matches.length === 0 && (
        <p className="muted">{t("coNoMatches")}</p>
      )}
      <ul className="collection-candidates">
        {matches.map((e) => (
          <CandidateRow
            key={e.content_id}
            entity={e}
            sets={sets}
            member={inCollection.has(e.content_id)}
            busy={busy}
            onAdd={(policy) =>
              void act(async () =>
                onChange(
                  await collectionsApi.addMember(collection.id, {
                    content_id: e.content_id,
                    stage_policy: sets ? policy : null,
                  }),
                ),
              )
            }
          />
        ))}
      </ul>
    </>
  );
}

function MemberRow({
  member,
  sets,
  stages,
  busy,
  onPolicy,
  onRemove,
}: {
  member: CollectionMember;
  sets: boolean;
  stages: string[];
  busy: boolean;
  onPolicy: (policy: NonNullable<CollectionMember["stage_policy"]>) => void;
  onRemove: () => void;
}) {
  const label = member.name ?? member.content_id;
  return (
    <li className={`collection-member status-${member.status.toLowerCase()}`}>
      {!sets && member.portrait_id && (
        <Media id={member.portrait_id} name={label} className="avatar" />
      )}
      <div className="collection-member-name">
        <strong>{member.name ?? t("coMissingMember")}</strong>
        <small className="muted">
          {member.name ? "" : `${member.content_id} · `}
          {member.status === "USABLE"
            ? tf("coCandidatesCount", { count: member.candidate_count })
            : t(`coStatus${member.status}`)}
        </small>
        {member.issue && <small className="muted">{member.issue}</small>}
      </div>
      {sets && (
        <StagePolicySelect
          label={tf("coPolicy", { name: label })}
          stages={stages}
          value={member.stage_policy}
          disabled={busy}
          onChange={onPolicy}
        />
      )}
      <button
        type="button"
        disabled={busy}
        aria-label={tf("coRemoveMember", { name: label })}
        onClick={onRemove}
      >
        {t("coRemove")}
      </button>
    </li>
  );
}

function CandidateRow({
  entity,
  sets,
  member,
  busy,
  onAdd,
}: {
  entity: CandidateEntity;
  sets: boolean;
  member: boolean;
  busy: boolean;
  onAdd: (
    policy:
      | { type: "ALL_REGISTERED_STAGES" }
      | { type: "EXACT_STAGE"; stage: string },
  ) => void;
}) {
  const [policy, setPolicy] = useState<
    { type: "ALL_REGISTERED_STAGES" } | { type: "EXACT_STAGE"; stage: string }
  >({ type: "ALL_REGISTERED_STAGES" });
  return (
    <li className="collection-candidate">
      {entity.portrait_id && (
        <Media id={entity.portrait_id} name={entity.name} className="avatar" />
      )}
      <div className="collection-member-name">
        <strong>{entity.name}</strong>
        <small className="muted">{entity.detail}</small>
      </div>
      {sets && !member && (
        <StagePolicySelect
          label={tf("coAddStage", { name: entity.name })}
          stages={entity.stages}
          value={policy}
          onChange={setPolicy}
        />
      )}
      {member ? (
        <span className="tag">{t("coAlreadyMember")}</span>
      ) : (
        <button
          type="button"
          className="primary"
          disabled={busy}
          aria-label={tf("coAddButton", { name: entity.name })}
          onClick={() => onAdd(policy)}
        >
          {t("coAddShort")}
        </button>
      )}
    </li>
  );
}
