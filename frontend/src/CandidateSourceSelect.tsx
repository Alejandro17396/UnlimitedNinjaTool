import { engineText } from "./i18n/engine-presentation";
import { useEffect, useId, useRef, useState } from "react";
import { errorMessage } from "./api";
import {
  ALL_SOURCE,
  collectionsApi,
  sameSource,
  searchable,
  type CandidateSource,
  type Collection,
  type CollectionDomain,
  type SourceInfo,
} from "./collectionsApi";
import { t, tf, resolveUiText, type UiText } from "./i18n";
import { uiText } from "./i18n/presentation";

/** What a form knows about its source: whether it can be searched and why not. */
export interface ResolvedSource {
  source: CandidateSource;
  /** Absent while it is being read, and for `All` (the whole catalogue needs no reading). */
  info?: SourceInfo;
  error?: UiText;
  /** The Collection was read and can be searched (`All` always can). */
  ready: boolean;
}

const valueOf = (source: CandidateSource) =>
  source.type === "COLLECTION" ? `C:${source.id}` : "ALL";
const sourceOf = (value: string): CandidateSource =>
  value.startsWith("C:")
    ? { type: "COLLECTION", id: Number(value.slice(2)) }
    : ALL_SOURCE;

/**
 * The Candidate Source of a Generator side: `All` (the whole catalogue, as ever) or one
 * Collection of the domain. Choosing one only says where the search STARTS: criteria, scopes and
 * every other filter apply to its candidates afterwards. It shows what the current catalogue can
 * use (`8/10 members usable`), lists the members it cannot use and why, and reports whether the
 * source can be searched. A Collection that cannot be read, no longer exists or has nothing
 * usable blocks the search; it is never replaced by `All`.
 */
export function CandidateSourceSelect({
  domain,
  noun,
  value,
  onChange,
  onResolved,
  compactCount,
}: {
  compactCount?: number | null;
  domain: CollectionDomain;
  /** `Equipment`, `Accessories`, `Ninjas`: names the `All` option. */
  noun: string;
  value: CandidateSource;
  onChange: (source: CandidateSource) => void;
  onResolved?: (resolved: ResolvedSource) => void;
}) {
  const id = useId();
  const [collections, setCollections] = useState<Collection[]>();
  const [listFailed, setListFailed] = useState(false);
  const [described, setDescribed] = useState<ResolvedSource>();
  const report = useRef(onResolved);
  report.current = onResolved;

  useEffect(() => {
    let live = true;
    setCollections(undefined);
    setListFailed(false);
    collectionsApi
      .list(domain)
      .then((list) => {
        if (live) setCollections(Array.isArray(list) ? list : []);
      })
      .catch(() => {
        if (live) {
          setCollections([]);
          setListFailed(true);
        }
      });
    return () => {
      live = false;
    };
  }, [domain]);

  const key = valueOf(value);
  useEffect(() => {
    let live = true;
    if (value.type === "ALL") {
      const resolved: ResolvedSource = { source: value, ready: true };
      setDescribed(resolved);
      report.current?.(resolved);
      return () => {
        live = false;
      };
    }
    setDescribed(undefined);
    report.current?.({ source: value, ready: false });
    collectionsApi
      .describe(domain, value)
      .then((info) => {
        if (!live) return;
        const resolved: ResolvedSource = {
          source: value,
          info,
          ready: searchable(info),
        };
        setDescribed(resolved);
        report.current?.(resolved);
      })
      .catch((error) => {
        if (!live) return;
        const resolved: ResolvedSource = {
          source: value,
          error: () => errorMessage(error),
          ready: false,
        };
        setDescribed(resolved);
        report.current?.(resolved);
      });
    return () => {
      live = false;
    };
    // The description is read again when the source changes.
  }, [key, domain]);

  const known = collections?.some(
    (c) => c.id === (value as { id?: number }).id,
  );
  const shown =
    described && sameSource(described.source, value) ? described : undefined;
  const info = shown?.info;
  return (
    <div
      className="candidate-source"
      role="group"
      aria-label={`${uiText(noun)} ${t("coSource")}`}
    >
      <label className="ng-field" htmlFor={id}>
        <span>{t("coSource")}</span>
      </label>
      <select
        id={id}
        aria-label={`${uiText(noun)} ${t("coSource")}`}
        value={key}
        onChange={(e) => onChange(sourceOf(e.target.value))}
      >
        <option value="ALL">{tf("coSourceAll", { noun: uiText(noun) })}</option>
        {value.type === "COLLECTION" && !known && (
          <option value={key}>
            {tf("coSourceCollection", { name: `#${value.id}` })}
          </option>
        )}
        {(collections ?? []).map((c) => (
          <option key={c.id} value={`C:${c.id}`}>
            {tf("coSourceCollection", { name: c.name })} ({c.usable_count}/
            {c.member_count})
          </option>
        ))}
      </select>
      {listFailed && value.type === "ALL" && (
        <p className="muted source-note">{t("coSourceListFailed")}</p>
      )}
      {value.type === "COLLECTION" && !shown && (
        <p className="muted source-note" role="status">
          {t("coSourceLoading")}
        </p>
      )}
      {shown?.error && (
        <div role="alert" className="error source-note">
          <p>{engineText(resolveUiText(shown.error))}</p>
          <button type="button" onClick={() => onChange(ALL_SOURCE)}>
            {t("coSourceUseAll")}
          </button>
        </div>
      )}
      {compactCount !== undefined && (
        <small className="nx-source-count">
          {compactCount === null
            ? "…"
            : tf("coSourceCandidates", { count: compactCount })}
        </small>
      )}
      {info && compactCount === undefined && (
        <p className="muted source-note" data-testid="source-summary">
          {tf("coSourceUsable", {
            usable: info.members_usable,
            total: info.members_total,
          })}
          {" · "}
          {tf("coSourceCandidates", { count: info.candidate_count })}
        </p>
      )}
      {info && info.unusable.length > 0 && (
        <details className="source-unusable">
          <summary>
            {tf("coSourceUnusable", { count: info.unusable.length })}
          </summary>
          <ul>
            {info.unusable.map((m) => (
              <li key={m.content_id}>
                <strong>{m.name ?? m.content_id}</strong> —{" "}
                {engineText(m.reason)}
              </li>
            ))}
          </ul>
          <p className="muted">{t("coKeptNote")}</p>
        </details>
      )}
      {info && !shown?.ready && (
        <p role="alert" className="error source-note">
          {t("coSourceBlocked")}
        </p>
      )}
    </div>
  );
}

/** Whether a side can be searched: `All` always, a Collection once it was read and has candidates. */
export const sourceReady = (
  resolved: ResolvedSource | undefined,
  source: CandidateSource,
) =>
  source.type === "ALL" ||
  (!!resolved && sameSource(resolved.source, source) && resolved.ready);
