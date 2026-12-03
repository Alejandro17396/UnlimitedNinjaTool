import { displayLabel } from "./i18n/presentation";
import { useEffect, useId, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import {
  errorMessage,
  type NinjaBuildDraft,
  type SavedNinjaApi,
  type SavedNinjaBuild,
} from "./api";
import { t, tf, useUiTextState, type UiText } from "./i18n";
import { Media } from "./Media";
import {
  ConfirmDialog,
  NameDialog,
  SavedCardActions,
  copyName,
  when,
  type CardAction,
} from "./SavedDialogs";
import { SlotRow, sameSelections } from "./SavedLoadouts";
import { CompareButton } from "./Comparison";
import { SaveNinjaDialog } from "./FormationDialogs";
import { samePvp } from "./PvpEditor";
import { DrawerFrame } from "./SemanticFilters";
import { useEvaluation } from "./useEvaluation";

/**
 * Saved Ninja Builds (M6.1): "Save Ninja" and a drawer to load, rename, update, duplicate and
 * delete them. It mirrors Saved Loadouts and is presentation only. Rust owns identity, timestamps,
 * whether the stored Ninja, awakening and pieces still match the catalogue, the summary lines and
 * why Load is blocked. A saved build is a COPY of the whole draft (Ninja, Nature, Awakening and
 * both loadouts): loading copies it back into the Ninja Builder and nothing stays linked, and
 * nothing is saved without an explicit action.
 */

/** Same Ninja, Nature, Awakening and selections (a replacement would lose nothing). */
function sameBuild(a: NinjaBuildDraft, b: NinjaBuildDraft) {
  return (
    a.profile.character_id === b.profile.character_id &&
    a.profile.nature === b.profile.nature &&
    a.profile.awakening_stage === b.profile.awakening_stage &&
    samePvp(a.pvp, b.pvp) &&
    sameSelections(a.equipment, b.equipment) &&
    sameSelections(a.accessories, b.accessories)
  );
}
const pieces = (build: NinjaBuildDraft) =>
  Object.values(build.equipment).filter(Boolean).length +
  Object.values(build.accessories).filter(Boolean).length;

type Dialog =
  | { type: "save" }
  | { type: "rename"; item: SavedNinjaBuild }
  | { type: "duplicate"; item: SavedNinjaBuild }
  | { type: "update"; item: SavedNinjaBuild }
  | { type: "delete"; item: SavedNinjaBuild }
  | { type: "replace"; item: SavedNinjaBuild; next: NinjaBuildDraft };

export function SavedNinjaControls({
  api,
  build,
  savedId,
  onSaved,
  onLoad,
}: {
  api: SavedNinjaApi;
  /** The draft the Ninja Builder holds now; absent until a Ninja is selected. */
  build: NinjaBuildDraft | undefined;
  /** Receives a copy of the stored build; it replaces the whole draft. */
  onLoad: (next: NinjaBuildDraft, savedId: number) => void;
  savedId?: number;
  onSaved: (savedId: number) => void;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [refresh, setRefresh] = useState(0);
  const [dialog, setDialog] = useState<Dialog>();
  const [dialogError, setDialogError] = useUiTextState();
  const [drawerError, setDrawerError] = useUiTextState();
  const [notice, setNotice] = useUiTextState();
  const [busy, setBusy] = useState(false);
  const trigger = useRef<HTMLButtonElement>(null);
  const search = useRef<HTMLInputElement>(null);
  // Where focus goes back when a dialog opened from a card's menu closes.
  const returnTo = useRef<HTMLElement | null>(null);
  // Only the newest list request publishes; a write bumps `refresh` to read again.
  const listing = useEvaluation(
    useMemo(
      () => (open ? { query, refresh } : undefined),
      [open, query, refresh],
    ),
    (input) => api.list(input.query.trim() || undefined),
  );
  const items = listing.result;

  /** Runs one explicit user action; an error stays visible where the user acted. */
  async function act<T>(
    work: () => Promise<T>,
    done: (result: T) => void,
    report: (message: UiText) => void,
  ) {
    setBusy(true);
    try {
      done(await work());
    } catch (error) {
      report(() => errorMessage(error));
    } finally {
      setBusy(false);
    }
  }
  // A closed dialog or a removed card must not leave focus nowhere: Escape has to keep working.
  useEffect(() => {
    if (open && !dialog && document.activeElement === document.body)
      search.current?.focus();
  }, [open, dialog, items]);
  const closeDialog = () => {
    setDialog(undefined);
    setDialogError("");
  };
  const changed = (message: UiText) => {
    setNotice(message);
    setRefresh((n) => n + 1);
    closeDialog();
  };
  function loadNow(item: SavedNinjaBuild, next: NinjaBuildDraft) {
    onLoad(next, item.id);
    closeDialog();
    setOpen(false);
    setNotice(() => tf("snbLoadedNotice", { name: item.name }));
  }
  async function load(item: SavedNinjaBuild) {
    setDrawerError("");
    await act(
      () => api.load(item.id),
      (next) =>
        !build || sameBuild(build, next)
          ? loadNow(item, next)
          : setDialog({ type: "replace", item, next }),
      setDrawerError,
    );
  }
  const dialogAction = (
    work: () => Promise<SavedNinjaBuild | void>,
    message: (name: string) => UiText,
    name?: string,
  ) =>
    act(
      work,
      (result) => changed(message(result ? result.name : (name ?? ""))),
      setDialogError,
    );

  function renderDialog() {
    if (!dialog) return null;
    const common = {
      busy,
      error: dialogError,
      restore: returnTo,
      onCancel: closeDialog,
    };
    if (dialog.type === "save" && build)
      return (
        <SaveNinjaDialog
          api={api}
          build={build}
          preferredId={savedId}
          restore={returnTo}
          onCancel={closeDialog}
          title={t("snbSaveTitle")}
          intro={tf("snbSaveIntro", {
            equipped: Object.values(build.equipment).filter(Boolean).length,
            accessories: Object.values(build.accessories).filter(Boolean)
              .length,
          })}
          onSaved={(item) => {
            onSaved(item.id);
            changed(() => tf("snbSavedNotice", { name: item.name }));
          }}
        />
      );
    if (dialog.type === "rename")
      return (
        <NameDialog
          {...common}
          title={t("snbRenameTitle")}
          initial={dialog.item.name}
          confirm={t("svRenameConfirm")}
          onSubmit={(name) =>
            dialogAction(
              () => api.rename(dialog.item.id, name),
              (n) => () => tf("svRenamedNotice", { name: n }),
            )
          }
        />
      );
    if (dialog.type === "duplicate")
      return (
        <NameDialog
          {...common}
          title={t("snbDuplicateTitle")}
          initial={copyName(dialog.item.name)}
          confirm={t("svDuplicateConfirm")}
          onSubmit={(name) =>
            dialogAction(
              () => api.duplicate(dialog.item.id, name),
              (n) => () => tf("svDuplicatedNotice", { name: n }),
            )
          }
        />
      );
    if (dialog.type === "replace")
      return (
        <ConfirmDialog
          {...common}
          title={t("snbReplaceTitle")}
          body={tf("snbReplaceBody", { name: dialog.item.name })}
          confirm={t("snbReplace")}
          onConfirm={() => loadNow(dialog.item, dialog.next)}
        />
      );
    if (dialog.type === "update" && build)
      return (
        <ConfirmDialog
          {...common}
          title={tf("svUpdateTitle", { name: dialog.item.name })}
          body={tf("snbUpdateBody", { count: pieces(build) })}
          confirm={t("svUpdateConfirm")}
          onConfirm={() =>
            dialogAction(
              () => api.update(dialog.item.id, build),
              (n) => () => tf("snbUpdatedNotice", { name: n }),
            )
          }
        />
      );
    if (dialog.type !== "delete") return null;
    return (
      <ConfirmDialog
        {...common}
        title={tf("svDeleteTitle", { name: dialog.item.name })}
        body={t("snbDeleteBody")}
        confirm={t("svDeleteConfirm")}
        danger
        onConfirm={() =>
          dialogAction(
            () => api.remove(dialog.item.id),
            (n) => () => tf("svDeletedNotice", { name: n }),
            dialog.item.name,
          )
        }
      />
    );
  }

  return (
    <>
      <div className="saved-controls">
        <button
          ref={trigger}
          type="button"
          aria-haspopup="dialog"
          aria-expanded={open}
          onClick={() => {
            setDrawerError("");
            setOpen(true);
          }}
        >
          {t("snbOpen")}
        </button>
        <button
          type="button"
          className="primary"
          disabled={!build}
          title={build ? undefined : t("snbSaveDisabledHint")}
          onClick={() => {
            setDialogError("");
            setDialog({ type: "save" });
          }}
        >
          {t("snbSave")}
        </button>
      </div>
      {open && (
        <DrawerFrame
          onClose={() => setOpen(false)}
          trigger={trigger}
          title={t("snbTitle")}
          closeLabel={t("snbClose")}
          initialFocus="input"
        >
          <input
            ref={search}
            type="search"
            className="saved-search"
            aria-label={t("snbSearch")}
            placeholder={t("snbSearchPlaceholder")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          {drawerError && (
            <p role="alert" className="error">
              {drawerError}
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
              aria-label={t("snbTitle")}
            >
              {items.map((item) => (
                <SavedNinjaCard
                  key={item.id}
                  item={item}
                  label={
                    items.filter((other) => other.name === item.name).length > 1
                      ? `${item.name}, ${tf("svUpdatedAt", { when: when(item.updated_at) })}`
                      : item.name
                  }
                  busy={busy}
                  canUpdate={!!build}
                  onLoad={() => void load(item)}
                  onAction={(type, opener) => {
                    returnTo.current = opener;
                    setDialogError("");
                    setDialog({ type, item });
                  }}
                />
              ))}
            </ul>
          )}
        </DrawerFrame>
      )}
      {renderDialog()}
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
    </>
  );
}

function SavedNinjaCard({
  item,
  label,
  busy,
  canUpdate,
  onLoad,
  onAction,
}: {
  item: SavedNinjaBuild;
  /** The name, made unambiguous with its update time when several builds share it. */
  label: string;
  busy: boolean;
  canUpdate: boolean;
  onLoad: () => void;
  onAction: (type: CardAction, opener: HTMLElement | null) => void;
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
          </div>
        </div>
        <ul className="saved-summary">
          {(
            [
              ["snbEquipmentLine", item.equipment],
              ["snbAccessoriesLine", item.accessories],
            ] as const
          ).map(([key, part]) => (
            <li key={key}>
              <b>{tf(key, { equipped: part.equipped, total: part.total })}</b>
              {part.summary.length === 0 && (
                <span className="muted">{t("snbNoPieces")}</span>
              )}
              {part.summary.map((line, i) => (
                <span key={i}>
                  {[line.label, line.text, line.detail]
                    .filter(Boolean)
                    .join(" · ")}
                </span>
              ))}
            </li>
          ))}
        </ul>
        {needs && (
          <div role="note" className="saved-attention">
            <p>
              {t(item.can_apply ? "snbAttentionLoadable" : "snbAttentionNote")}
            </p>
            <ul>
              {item.issues.map((issue, i) => (
                <li key={`${issue.code}-${issue.slot ?? ""}-${i}`}>
                  {issue.message}
                </li>
              ))}
            </ul>
          </div>
        )}
        <details open={needs && !item.can_apply}>
          <summary>{t("svPieces")}</summary>
          {(
            [
              ["Equipment", item.equipment],
              ["Accessories", item.accessories],
            ] as const
          ).map(([name, part]) => (
            <section key={name}>
              <h4>{t(name)}</h4>
              <ul className="saved-slots">
                {part.slots.map((s) => (
                  <SlotRow key={s.slot} slot={s} />
                ))}
              </ul>
            </section>
          ))}
        </details>
        <SavedCardActions
          label={label}
          busy={busy}
          canApply={item.can_apply}
          canUpdate={canUpdate}
          applyText={t("snbLoad")}
          applyAria={tf("snbLoadLabel", { name: label })}
          blockedTitle={t("snbAttentionNote")}
          updateHint={t("snbUpdateHint")}
          onApply={onLoad}
          onAction={onAction}
        />
        <CompareButton saved={{ domain: "NINJA", id: item.id }} />
      </article>
    </li>
  );
}
