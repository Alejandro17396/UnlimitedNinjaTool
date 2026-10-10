import { useEffect, useRef, useState } from "react";
import { errorMessage } from "./api";
import { gameDataApi, stagedSource, type WriteOutcome } from "./gameDataApi";
import {
  statusManagementApi,
  type StatusDraft,
  type StatusEntry,
} from "./statusManagementApi";
import { st as t } from "./statusManagementText";
import { getHelpDefinition } from "./status-help/recognition";
import { statusHelpDefinition } from "./status-help/runtime";
import { HelpContent } from "./StatusHelp";
import { convertFileSrc } from "@tauri-apps/api/core";
import "./statuses.css";

export function StatusesPanel({
  editing,
  draft,
  setDraft,
  onWritten,
}: {
  editing: boolean;
  draft: StatusDraft | null;
  setDraft: (draft: StatusDraft | null) => void;
  onWritten: (outcome: WriteOutcome) => void;
}) {
  const [entries, setEntries] = useState<StatusEntry[]>([]);
  const [revision, setRevision] = useState<number>();
  const [selected, setSelected] = useState("");
  const [query, setQuery] = useState("");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const [loaded, setLoaded] = useState(false);
  const [reload, setReload] = useState(0);
  const [validated, setValidated] = useState("");
  const [confirm, setConfirm] = useState<"SAVE" | "DELETE" | null>(null);
  const [references, setReferences] = useState<{ id: string; name: string }[]>(
    [],
  );
  const request = useRef(0);
  useEffect(() => {
    let live = true;
    const current = ++request.current;
    setLoaded(false);
    // Read identity before and after the list: no mixed-revision edit or deletion.
    const load = async () => {
      try {
        const before = await gameDataApi.revision();
        const list = await statusManagementApi.list();
        const after = await gameDataApi.revision();
        if (!live || current !== request.current) return;
        if (before.revision !== after.revision) {
          setReload((n) => n + 1);
          return;
        }
        setEntries(list);
        setRevision(after.revision);
        setLoaded(true);
      } catch (e) {
        if (live) setError(errorMessage(e));
      }
    };
    void load();
    return () => {
      live = false;
    };
  }, [reload]);
  const fingerprint = draft ? JSON.stringify(draft) : "";
  const active = entries.find((e) => e.id === selected);
  const discard = (value: StatusDraft | null) => {
    if (value?.icon?.kind === "STAGED")
      void gameDataApi
        .discardStaged([`${value.icon.sha256}.${value.icon.extension}`])
        .catch(() => undefined);
  };
  const change = (patch: Partial<StatusDraft>) => {
    if (draft) setDraft({ ...draft, ...patch });
    setValidated("");
    setConfirm(null);
    setError("");
  };
  const chooseIcon = async () => {
    setBusy(true);
    setError("");
    try {
      const image = await gameDataApi.pickImage();
      if (!image) return;
      if (!["image/png", "image/jpeg"].includes(image.media_type)) {
        await gameDataApi.discardStaged([image.staged_file]);
        setError(t("stIconError"));
        return;
      }
      // The same bytes may be selected twice; do not discard the newly staged file.
      if (draft?.icon?.kind === "STAGED" && draft.icon.sha256 !== image.sha256)
        discard(draft);
      change({ icon: stagedSource(image), builtin_icon: null });
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };
  const validate = async () => {
    if (!draft) return;
    const value = draft;
    setBusy(true);
    setError("");
    try {
      const refusal = await statusManagementApi.validate(value);
      if (refusal) setError(refusal.message);
      else setValidated(JSON.stringify(value));
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };
  const write = async () => {
    setBusy(true);
    setError("");
    try {
      const response =
        confirm === "SAVE" && draft
          ? await statusManagementApi.save(draft)
          : await statusManagementApi.delete(selected, revision!);
      if (response.refusal) {
        setError(response.refusal.message);
        return;
      }
      if (response.outcome) {
        if (confirm === "SAVE") {
          discard(draft);
          setSelected(draft!.id);
          setDraft(null);
        } else setSelected("");
        setValidated("");
        onWritten(response.outcome);
        setReload((n) => n + 1);
      }
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
      setConfirm(null);
    }
  };
  const deleteStatus = async () => {
    setBusy(true);
    setError("");
    try {
      setReferences(await statusManagementApi.references(selected));
      setConfirm("DELETE");
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  };
  const preview = draft
    ? statusHelpDefinition({
        ...draft,
        icon: draft.icon?.kind === "REGISTERED" ? draft.icon.asset : null,
      })
    : active
      ? active.description
        ? statusHelpDefinition(active)
        : (getHelpDefinition(active.id) ??
          statusHelpDefinition({
            ...active,
            description: t("stNoDescription"),
          }))
      : null;
  const stagedPreview =
    draft?.icon?.kind === "STAGED"
      ? convertFileSrc(
          `staged/${draft.icon.sha256}.${draft.icon.extension}`,
          "catalogue-asset",
        )
      : undefined;
  return (
    <section className="gdm-statuses" aria-label={t("stTitle")}>
      <h2>{t("stTitle")}</h2>
      <p className="muted">{t("stHint")}</p>
      {error && (
        <div className="error" role="alert">
          {error}
          <button
            onClick={() => {
              setError("");
              setReload((v) => v + 1);
            }}
          >
            {t("stRetry")}
          </button>
        </div>
      )}
      {!loaded && !error && <p role="status">{t("stLoading")}</p>}
      {!draft ? (
        <>
          <label>
            {t("stSearch")}
            <input
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
            />
          </label>
          <button
            disabled={!editing || busy || !loaded}
            onClick={() => {
              setError("");
              setDraft({
                base_revision: revision!,
                target_id: null,
                id: "status:custom_",
                name: "",
                description: "",
                category: "DEBUFF",
                aliases: [],
                default_magnitude: null,
                removal_policy: null,
                icon: null,
              });
            }}
          >
            {t("stNew")}
          </button>
          <div className="gdm-status-layout">
            <ul className="gdm-status-list">
              {entries
                .filter((e) =>
                  [e.id, e.name, ...e.aliases]
                    .join(" ")
                    .toLowerCase()
                    .includes(query.toLowerCase()),
                )
                .map((e) => (
                  <li key={e.id}>
                    <button
                      aria-pressed={selected === e.id}
                      onClick={() => {
                        setSelected(e.id);
                        setError("");
                        setConfirm(null);
                      }}
                    >
                      {e.name}
                      <small>
                        {e.custom ? t("stCustom") : t("stOriginal")}
                      </small>
                    </button>
                  </li>
                ))}
            </ul>
            {active && (
              <div>
                <h3>{active.name}</h3>
                <code>{active.id}</code>
                <p>{active.custom ? t("stCustom") : t("stOriginal")}</p>
                <p>
                  {t("stDefault")}:{" "}
                  {active.default_magnitude === null
                    ? t("stUnknown")
                    : `${active.default_magnitude}%`}
                </p>
                {
                  <>
                    <button
                      disabled={!editing || busy || !loaded}
                      onClick={() => {
                        setValidated("");
                        setDraft({
                          base_revision: revision!,
                          target_id: active.id,
                          id: active.id,
                          name: active.name,
                          description: active.description,
                          category: active.category,
                          aliases: active.aliases,
                          default_magnitude: active.default_magnitude,
                          removal_policy: active.removal_policy,
                          icon: active.icon
                            ? { kind: "REGISTERED", asset: active.icon }
                            : null,
                          builtin_icon: active.builtin_icon ?? null,
                        });
                      }}
                    >
                      {t("stEdit")}
                    </button>
                    {active.custom && (
                      <button
                        disabled={!editing || busy || !loaded}
                        onClick={() => void deleteStatus()}
                      >
                        {t("stDelete")}
                      </button>
                    )}
                  </>
                }
              </div>
            )}
          </div>
        </>
      ) : (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            void validate();
          }}
        >
          <fieldset disabled={!editing || busy}>
            <div className="gdf-grid">
              <label>
                {t("stName")}
                <input
                  required
                  value={draft.name}
                  onChange={(e) => {
                    const slug = (name: string) =>
                      `status:custom_${name
                        .normalize("NFKD")
                        .replace(/[\u0300-\u036f]/g, "")
                        .toLowerCase()
                        .replace(/[^a-z0-9]+/g, "_")
                        .replace(/^_|_$/g, "")}`;
                    change({
                      name: e.target.value,
                      ...(!draft.target_id && draft.id === slug(draft.name)
                        ? { id: slug(e.target.value) }
                        : {}),
                    });
                  }}
                />
              </label>
              <label>
                {t("stId")}
                <input
                  required
                  readOnly={draft.target_id !== null}
                  value={draft.id}
                  onChange={(e) => change({ id: e.target.value })}
                />
              </label>
              <label>
                {t("stCategory")}
                <select
                  value={draft.category}
                  onChange={(e) => change({ category: e.target.value })}
                >
                  <option value="BUFF">{t("stBuff")}</option>
                  <option value="DEBUFF">{t("stDebuff")}</option>
                  <option value="CONTROL">{t("stControl")}</option>
                </select>
              </label>
              <label>
                {t("stMagnitude")}
                <input
                  type="number"
                  min="0"
                  step="any"
                  value={draft.default_magnitude ?? ""}
                  onChange={(e) =>
                    change({
                      default_magnitude:
                        e.target.value === "" ? null : Number(e.target.value),
                    })
                  }
                />
              </label>
              <label>
                {t("stRemoval")}
                <select
                  value={draft.removal_policy ?? ""}
                  onChange={(e) =>
                    change({
                      removal_policy: (e.target.value ||
                        null) as StatusDraft["removal_policy"],
                    })
                  }
                >
                  {[
                    ["", t("stUnknown")],
                    ["CLEANSABLE", t("stCleansable")],
                    ["UNCLEANSABLE", t("stUncleansable")],
                    ["UNDISPELLABLE", t("stUndispellable")],
                    ["SPECIAL", t("stSpecial")],
                  ].map(([value, label]) => (
                    <option key={value} value={value}>
                      {label}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                {t("stAliases")}
                <textarea
                  rows={3}
                  value={draft.aliases.join("\n")}
                  onChange={(e) =>
                    change({ aliases: e.target.value.split("\n") })
                  }
                />
              </label>
            </div>
            <label>
              {t("stDescription")}
              <textarea
                required
                rows={4}
                value={draft.description}
                onChange={(e) => change({ description: e.target.value })}
              />
            </label>
            <p className="muted">{t("stValueHint")}</p>
            <button
              type="button"
              onClick={() =>
                change({ description: `${draft.description}{value}%` })
              }
            >
              {t("stInsertValue")}
            </button>
            <p className="muted">{t("stIconHint")}</p>
            <button type="button" onClick={() => void chooseIcon()}>
              {t("stChooseIcon")}
            </button>
            {(draft.icon || draft.builtin_icon) && (
              <button
                type="button"
                onClick={() => {
                  discard(draft);
                  change({ icon: null, builtin_icon: null });
                }}
              >
                {t("stRemoveIcon")}
              </button>
            )}
            <div className="gdf-row">
              <button type="submit">{t("stValidate")}</button>
              <button
                type="button"
                disabled={!validated || validated !== fingerprint}
                onClick={() => setConfirm("SAVE")}
              >
                {t("stSave")}
              </button>
            </div>
          </fieldset>
          {validated === fingerprint && <p role="status">{t("stValid")}</p>}
          <button
            type="button"
            disabled={busy}
            onClick={() => {
              discard(draft);
              setDraft(null);
              setValidated("");
              setError("");
            }}
          >
            {t("stCancel")}
          </button>
        </form>
      )}
      {preview && (
        <aside className="status-help-preview" aria-label={t("stPreview")}>
          <h3>{t("stPreview")}</h3>
          <HelpContent
            mention={{
              start: 0,
              end: preview.name.length,
              definition: preview,
            }}
            iconSource={stagedPreview}
          />
        </aside>
      )}
      {confirm && (
        <div
          role="alertdialog"
          aria-label={
            confirm === "SAVE" ? t("stConfirmSave") : t("stConfirmDelete")
          }
          className="gdd-confirm"
        >
          <strong>
            {confirm === "SAVE" ? t("stConfirmSave") : t("stConfirmDelete")}
          </strong>
          <p>
            {confirm === "SAVE"
              ? t("stConfirmSaveText")
              : t("stConfirmDeleteText")}
          </p>
          {confirm === "DELETE" && references.length > 0 && (
            <>
              <p>{t("stReferenced")}</p>
              <ul>
                {references.map((r) => (
                  <li key={r.id}>
                    {r.name} <code>{r.id}</code>
                  </li>
                ))}
              </ul>
            </>
          )}
          <button
            disabled={
              !editing ||
              busy ||
              (confirm === "DELETE" && references.length > 0)
            }
            onClick={() => void write()}
          >
            {confirm === "SAVE" ? t("stSave") : t("stDelete")}
          </button>
          <button disabled={busy} onClick={() => setConfirm(null)}>
            {t("stCancel")}
          </button>
        </div>
      )}
    </section>
  );
}
