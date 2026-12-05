import { useEffect, useMemo, useRef, useState } from "react";
import { errorMessage } from "./api";
import { CollectionPreviewIcon, CollectionPreview } from "./CollectionPreview";
import "./collectionSets.css";
import {
  collectionsApi,
  type CandidateEntity,
  type Collection,
  type CollectionDomain,
  type CollectionMember,
} from "./collectionsApi";
import { t, tf, useUiTextState } from "./i18n";
import {
  LibraryFilterBar,
  ReasonLines,
  facetChoices,
  useFilterSession,
  useLibraryFilter,
  type FilterSession,
} from "./libraryFilters";
import { displayLabel } from "./i18n/presentation";
import { Pager, usePaging } from "./Pager";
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
/** Rows per page: the three lists keep their size however much they hold. */
const MEMBER_PAGE = 8;
const CANDIDATE_PAGE = 8;
const ninjaRole = (entity: CandidateEntity) =>
  entity.detail
    .split(" · ")
    .map((label) => displayLabel(label))
    .join(" · ");
const usableText = (c: { usable_count: number; member_count: number }) =>
  tf("coUsable", { usable: c.usable_count, total: c.member_count });

/**
 * Collections / Generation Pools (Library). Create, rename and delete Collections of one kind
 * (Ninjas, Equipment, Accessories), see their members, add and remove them and change the stage
 * policy of a set. A Collection says which candidates may take part in Generator searches; it is not
 * a Saved Loadout and holds no pieces or quantities. Rust decides what the current catalogue can
 * use (`8/10`); nothing is derived here and nothing a Generator already started is touched.
 */
export function Collections({ filters }: { filters?: FilterSession } = {}) {
  // The candidate filters live with the app when it passes them (they survive navigation); a
  // Collections view mounted on its own keeps them for as long as it is mounted.
  const ownFilters = useFilterSession();
  const candidateFilters = filters ?? ownFilters;
  const [domain, setDomain] = useState<CollectionDomain>("NINJA");
  const [list, setList] = useState<Collection[]>();
  const [failed, setFailed] = useUiTextState();
  const [selected, setSelected] = useState<number>();
  const [dialog, setDialog] = useState<"new" | "rename" | "delete">();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useUiTextState();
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
        if (live) setFailed(() => errorMessage(e));
      });
    return () => {
      live = false;
    };
  }, [domain]);

  const current =
    list?.find((c) => c.domain === domain && c.id === selected) ??
    list?.find((c) => c.domain === domain);
  const [previewId, inspect] = useState<string>();
  const [entities, setEntities] = useState<CandidateEntity[]>();
  const [candidateError, setCandidateError] = useState("");
  const [added, setAdded] = useState(0);
  useEffect(() => {
    let live = true;
    setEntities(undefined);
    setCandidateError("");
    inspect(undefined);
    collectionsApi
      .candidates(domain)
      .then((rows) => {
        if (live) setEntities(rows);
      })
      .catch((e) => {
        if (live) setCandidateError(errorMessage(e));
      });
    return () => {
      live = false;
    };
  }, [domain]);
  const preview = entities?.find((e) => e.content_id === previewId);
  const member = current?.members.find((m) => m.content_id === previewId);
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
      setError(() => errorMessage(e));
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
    <section
      className="collections collections-sets"
      aria-label={t("Collections")}
    >
      <header className="collections-head">
        <div>
          <span className="eyebrow">{t("coEyebrow")}</span>
          <h1>{t("Collections")}</h1>
        </div>
        <details className="collections-about">
          <summary>{t("coAbout")}</summary>
          <p className="muted">{t("coIntro")}</p>
          <p className="notice">{t("coNotice")}</p>
        </details>
      </header>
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
      <div className="collection-set-layout" data-domain={domain}>
        <section
          className="collection-set-toolbar"
          aria-label={t("coListLabel")}
        >
          <label>
            {t("coCollection")}{" "}
            <select
              aria-label={t("coCollection")}
              disabled={busy || !list?.length}
              value={current?.id ?? ""}
              onChange={(e) => setSelected(Number(e.target.value))}
            >
              {!current && <option value="">{t("coListEmpty")}</option>}
              {list
                ?.filter((c) => c.domain === domain)
                .map((c) => (
                  <option key={c.id} value={c.id}>
                    {c.name}
                  </option>
                ))}
            </select>
          </label>
          <button
            ref={opener}
            disabled={busy || !list}
            onClick={() => setDialog("new")}
          >
            {t("coNew")}
          </button>
          {current && (
            <>
              <button disabled={busy} onClick={() => setDialog("rename")}>
                {t("coRename")}
              </button>
              <button disabled={busy} onClick={() => setDialog("delete")}>
                {t("coDelete")}
              </button>
            </>
          )}
        </section>
        <section
          className="collection-detail"
          aria-label={current?.name ?? t("coMembers")}
        >
          {!current ? (
            <p className="muted">{t("coNoSelection")}</p>
          ) : (
            <MembersPanel
              key={current.id}
              collection={current}
              entities={entities}
              previewId={previewId}
              inspect={inspect}
              added={added}
              busy={busy}
              error={dialog ? "" : error}
              onChange={replace}
              act={act}
            />
          )}
        </section>
        <CataloguePanel
          key={domain}
          domain={domain}
          collection={current}
          busy={busy}
          act={act}
          onChange={replace}
          filters={candidateFilters}
          entities={entities}
          candidateError={candidateError}
          inspect={inspect}
          previewId={previewId}
          onAdded={(id) => {
            inspect(id);
            setAdded((n) => n + 1);
          }}
        />
        <CollectionPreview
          key={domain + "/" + (current?.id ?? "")}
          category={
            domain === "NINJA"
              ? "Ninjas"
              : domain === "EQUIPMENT"
                ? "Equipment"
                : "Accessories"
          }
          entity={preview}
          member={member}
          busy={busy}
          onPolicy={(policy) => {
            if (current && member)
              void act(async () =>
                replace(
                  await collectionsApi.setPolicy(
                    current.id,
                    member.content_id,
                    policy,
                  ),
                ),
              );
          }}
        />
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

/** The Collection being built: its members, one page at a time. */
function MembersPanel({
  collection,
  entities,
  previewId,
  inspect,
  added,
  busy,
  error,
  onChange,
  act,
}: {
  collection: Collection;
  entities?: CandidateEntity[];
  previewId?: string;
  inspect: (id: string) => void;
  added: number;
  busy: boolean;
  error: string;
  onChange: (updated: Collection) => void;
  act: (work: () => Promise<void>) => Promise<boolean>;
}) {
  const sets = collection.domain !== "NINJA";
  const paging = usePaging(
    [...collection.members].reverse(),
    MEMBER_PAGE,
    added,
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
      </div>
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      <h3>{tf("coMembersCount", { count: collection.members.length })}</h3>
      {collection.members.length === 0 && (
        <p className="muted">{t("coMembersEmpty")}</p>
      )}
      <ul className="collection-members panel-list">
        {paging.slice.map((m) => (
          <MemberRow
            key={m.content_id}
            member={m}
            sets={sets}
            entity={entities?.find((e) => e.content_id === m.content_id)}
            inspect={() => inspect(m.content_id)}
            selected={previewId === m.content_id}
            busy={busy}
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
      <Pager
        page={paging.page}
        pages={paging.pages}
        onPage={paging.setPage}
        label={t("coMemberPages")}
      />
      {collection.members.some((m) => m.status !== "USABLE") && (
        <p className="muted">{t("coKeptNote")}</p>
      )}
    </>
  );
}

/**
 * Everything of the domain that can be added, with the filters of this feature. It belongs to
 * the domain, not to a Collection, so its search, filters and page survive switching Collections.
 * Paging is presentation of the filtered list: membership comes from the Collection itself, so a
 * candidate shows `Member` or `Add` correctly whichever page it or the member list is on.
 */
function CataloguePanel({
  domain,
  collection,
  busy,
  act,
  onChange,
  filters,
  entities,
  candidateError,
  inspect,
  previewId,
  onAdded,
}: {
  domain: CollectionDomain;
  collection: Collection | undefined;
  busy: boolean;
  act: (work: () => Promise<void>) => Promise<boolean>;
  onChange: (updated: Collection) => void;
  filters: FilterSession;
  entities?: CandidateEntity[];
  candidateError: string;
  inspect: (id: string | undefined) => void;
  previewId?: string;
  onAdded: (id: string) => void;
}) {
  const sets = domain !== "NINJA";
  // Filters only decide which candidates are listed; members are never filtered and the
  // Collection stores nothing about them.
  const filter = useLibraryFilter(domain, filters);
  const [query, setQuery] = useState("");
  const inCollection = useMemo(
    () => new Set((collection?.members ?? []).map((m) => m.content_id)),
    [collection?.members],
  );
  const needle = query.trim().toLowerCase();
  const matches = (entities ?? []).filter(
    (e) =>
      (!needle || e.name.toLowerCase().includes(needle)) &&
      filter.facetsAllow(e.role_code, e.combat_type_code) &&
      filter.allows(e.content_id),
  );
  const facets = useMemo(
    () => ({
      roles: facetChoices(
        (entities ?? []).map((e) => ({
          code: e.role_code,
          label: e.detail.split(" · ")[0],
        })),
      ),
      combats: facetChoices(
        (entities ?? []).map((e) => ({
          code: e.combat_type_code,
          label: e.detail.split(" · ")[1],
        })),
      ),
    }),
    [entities],
  );
  const listed = filter.ready && !filter.error;
  const shown = listed ? matches : [];
  // Search and filters decide the list; the page is only a window over it.
  const paging = usePaging(
    shown,
    CANDIDATE_PAGE,
    `${query}|${filter.signature}`,
  );
  const kind = t(
    domain === "NINJA"
      ? "coKindNinjas"
      : domain === "EQUIPMENT"
        ? "coKindEquipment"
        : "coKindAccessories",
  );
  const pageIds = paging.slice.map((e) => e.content_id);
  const first =
    pageIds[0] ??
    collection?.members.find((m) =>
      entities?.some((e) => e.content_id === m.content_id),
    )?.content_id;
  const visible =
    !!previewId && (pageIds.includes(previewId) || inCollection.has(previewId));
  useEffect(() => {
    if (!visible) inspect(first);
  }, [visible, first, inspect]);
  const searchTools = (
    <>
      <label htmlFor="collection-add-search">{t("coAddSearch")}</label>
      <input
        id="collection-add-search"
        type="search"
        placeholder={t("coAddSearch")}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      <LibraryFilterBar
        filter={filter}
        roles={facets.roles}
        combats={facets.combats}
      />
      {filter.activeCount > 0 && (
        <p className="muted">{t("lfCollectionNote")}</p>
      )}
    </>
  );
  return (
    <>
      <div className="collection-set-filters">{searchTools}</div>
      <section
        className="collection-catalogue"
        aria-label={t("coCatalogueLabel")}
      >
        <h3>
          {entities && listed && matches.length !== entities.length
            ? tf("coAvailableOf", {
                kind,
                count: matches.length,
                total: entities.length,
              })
            : tf("coAvailable", { kind, count: entities?.length ?? 0 })}
        </h3>
        {!collection && <p className="muted">{t("coPickToAdd")}</p>}

        {candidateError && <p role="alert">{candidateError}</p>}
        {entities && listed && matches.length === 0 && (
          <p className="muted">{t("coNoMatches")}</p>
        )}
        <ul className="collection-candidates panel-list">
          {paging.slice.map((e) => (
            <CandidateRow
              key={e.content_id}
              entity={e}
              reasons={filter.reasons(e.content_id)}
              inspect={() => inspect(e.content_id)}
              selected={e.content_id === previewId}
              sets={sets}
              member={inCollection.has(e.content_id)}
              busy={busy || !collection}
              onAdd={() => {
                if (collection)
                  void act(async () => {
                    onChange(
                      await collectionsApi.addMember(collection.id, {
                        content_id: e.content_id,
                        stage_policy: sets
                          ? { type: "ALL_REGISTERED_STAGES" }
                          : null,
                      }),
                    );
                    onAdded(e.content_id);
                  });
              }}
            />
          ))}
        </ul>
        <Pager
          page={paging.page}
          pages={paging.pages}
          onPage={paging.setPage}
          label={t("coCataloguePages")}
        />
      </section>
    </>
  );
}

function MemberRow({
  member,
  sets,
  entity,
  inspect,
  selected,
  busy,
  onRemove,
}: {
  member: CollectionMember;
  sets: boolean;
  entity?: CandidateEntity;
  inspect: () => void;
  selected: boolean;
  busy: boolean;
  onRemove: () => void;
}) {
  const label = member.name ?? member.content_id;
  return (
    <li className={`collection-member status-${member.status.toLowerCase()}`}>
      {entity && (
        <CollectionPreviewIcon
          id={entity.portrait_id ?? member.portrait_id}
          ninja={!sets}
          name={label}
          inspect={inspect}
          selected={selected}
        />
      )}
      <div className="collection-member-name">
        <strong>{member.name ?? t("coMissingMember")}</strong>
        <small className="muted">
          {member.name ? "" : `${member.content_id} · `}
          {member.status === "USABLE"
            ? !sets && entity
              ? ninjaRole(entity)
              : tf("coCandidatesCount", { count: member.candidate_count })
            : t(`coStatus${member.status}`)}
        </small>
        {member.issue && <small className="muted">{member.issue}</small>}
      </div>
      {sets && member.stage_policy?.type === "EXACT_STAGE" && (
        <small className="set-exact">
          {tf("coPolicyExact", { stage: member.stage_policy.stage })}
        </small>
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
  inspect,
  selected,
  reasons,
  sets,
  member,
  busy,
  onAdd,
}: {
  entity: CandidateEntity;
  inspect: () => void;
  selected: boolean;
  /** Why the active filters list it; information only, never part of the membership. */
  reasons: string[];
  sets: boolean;
  member: boolean;
  busy: boolean;
  onAdd: () => void;
}) {
  return (
    <li className="collection-candidate">
      <CollectionPreviewIcon
        id={entity.portrait_id}
        ninja={!sets}
        name={entity.name}
        inspect={inspect}
        selected={selected}
      />
      <div className="collection-member-name">
        <strong>{entity.name}</strong>
        {!sets && <small className="muted">{ninjaRole(entity)}</small>}
        <ReasonLines lines={reasons} />
      </div>
      {member ? (
        <span className="tag">{t("coAlreadyMember")}</span>
      ) : (
        <button
          type="button"
          className="primary"
          disabled={busy}
          aria-label={tf("coAddButton", { name: entity.name })}
          onClick={onAdd}
        >
          {t("coAddShort")}
        </button>
      )}
    </li>
  );
}
