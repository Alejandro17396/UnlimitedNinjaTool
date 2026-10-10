import { displayLabel } from "./i18n/presentation";
import { useId, useMemo, useRef, useState, type RefObject } from "react";
import {
  errorMessage,
  savedNinjaApi,
  type NinjaBuildDraft,
  type SavedNinjaApi,
  type SavedNinjaBuild,
} from "./api";
import { t, tf, useUiTextState } from "./i18n";
import { Media } from "./Media";
import { when } from "./SavedDialogs";
import { DrawerFrame } from "./SemanticFilters";
import { useEvaluation } from "./useEvaluation";

/**
 * A picker of Saved Ninja Builds: find one and hand its complete build to the caller as a COPY.
 * It manages nothing (no rename, update, duplicate or delete: that is the Ninja Builder's drawer)
 * and replaces nothing by itself: what the copy is used for is the caller's decision. A late answer
 * for a picker that was closed, or for another pick, is dropped.
 */
export function SavedNinjaPicker({
  trigger,
  api = savedNinjaApi,
  onPick,
  onClose,
}: {
  trigger: RefObject<HTMLButtonElement | null>;
  api?: Pick<SavedNinjaApi, "list" | "load">;
  onPick: (build: NinjaBuildDraft, saved: SavedNinjaBuild) => void;
  onClose: () => void;
}) {
  const [query, setQuery] = useState("");
  const [error, setError] = useUiTextState();
  const [busy, setBusy] = useState(false);
  const listing = useEvaluation(
    useMemo(() => ({ query }), [query]),
    (input) => api.list(input.query.trim() || undefined),
  );
  const items = listing.result;
  // Only the newest pick may answer, and not after the picker closed.
  const pick = useRef(0);
  const live = useRef(true);
  const [closed, setClosed] = useState(false);
  const close = () => {
    live.current = false;
    pick.current += 1;
    setClosed(true);
    onClose();
  };
  async function choose(item: SavedNinjaBuild) {
    const mine = ++pick.current;
    setError("");
    setBusy(true);
    try {
      const build = await api.load(item.id);
      if (live.current && mine === pick.current) onPick(build, item);
    } catch (e) {
      if (live.current && mine === pick.current)
        setError(() => errorMessage(e));
    } finally {
      if (live.current && mine === pick.current) setBusy(false);
    }
  }
  if (closed) return null;
  return (
    <DrawerFrame
      onClose={close}
      trigger={trigger}
      title={t("fbPickerTitle")}
      closeLabel={t("fbPickerClose")}
      initialFocus="input"
    >
      <p className="muted">{t("fbPickerHint")}</p>
      <input
        type="search"
        className="saved-search"
        aria-label={t("snbSearch")}
        placeholder={t("snbSearchPlaceholder")}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
      />
      {error && (
        <p role="alert" className="error">
          {error}
        </p>
      )}
      {listing.error && (
        <div role="alert" className="error">
          {listing.error}{" "}
          <button type="button" onClick={listing.retry}>
            {t("retry")}
          </button>
        </div>
      )}
      {!items && !listing.error && <p role="status">{t("snbLoading")}</p>}
      {items && !items.length && (
        <p className="muted">
          {query.trim() ? t("snbNoMatches") : t("snbEmpty")}
        </p>
      )}
      {items && items.length > 0 && (
        <ul
          className="saved-list"
          aria-busy={listing.pending}
          aria-label={t("fbPickerTitle")}
        >
          {items.map((item) => (
            <PickerCard
              key={item.id}
              item={item}
              busy={busy}
              onAdd={() => void choose(item)}
            />
          ))}
        </ul>
      )}
    </DrawerFrame>
  );
}

function PickerCard({
  item,
  busy,
  onAdd,
}: {
  item: SavedNinjaBuild;
  busy: boolean;
  onAdd: () => void;
}) {
  const nameId = useId();
  const needs = item.status === "NEEDS_ATTENTION";
  const { ninja } = item;
  const ninjaName =
    ninja.name ?? tf("snbUnknownNinja", { id: ninja.character_id });
  return (
    <li>
      <article
        className={
          needs
            ? "saved-card saved-ninja needs-attention"
            : "saved-card saved-ninja"
        }
        aria-labelledby={nameId}
      >
        <header>
          <strong id={nameId}>{item.name}</strong>
          {needs && <span className="tag warn">{t("svNeedsAttention")}</span>}
        </header>
        <small className="muted" title={when(item.created_at)}>
          {tf("svUpdatedAt", { when: when(item.updated_at) })}
        </small>
        <div className="saved-ninja-identity">
          <Media
            id={ninja.portrait_id}
            name={ninjaName}
            className="saved-ninja-portrait"
          />
          <div>
            <b>{ninjaName}</b>
            <small className="muted">
              {[ninja.role?.label, ninja.combat_type?.label]
                .filter(Boolean)
                .join(" · ")}
            </small>
            <small>
              {tf("snbChoices", {
                nature: displayLabel(ninja.nature.label),
                awakening: displayLabel(ninja.awakening_label),
              })}
            </small>
            <small>
              {tf("snbEquipmentLine", {
                equipped: item.equipment.equipped,
                total: item.equipment.total,
              })}
              {" · "}
              {tf("snbAccessoriesLine", {
                equipped: item.accessories.equipped,
                total: item.accessories.total,
              })}
            </small>
          </div>
        </div>
        {needs && (
          <div role="note" className="saved-attention">
            <p>
              {t(item.can_apply ? "snbAttentionLoadable" : "snbAttentionNote")}
            </p>
          </div>
        )}
        <div className="saved-actions">
          <button
            type="button"
            className="apply"
            aria-label={tf("fbPickerAddLabel", { name: item.name })}
            title={item.can_apply ? undefined : t("snbAttentionNote")}
            disabled={busy || !item.can_apply}
            onClick={onAdd}
          >
            {t("fbPickerAdd")}
          </button>
        </div>
      </article>
    </li>
  );
}
