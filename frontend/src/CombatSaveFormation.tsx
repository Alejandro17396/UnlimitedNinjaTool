import { useRef, useState } from "react";
import { errorMessage, savedFormationApi, type ManualFormation, type SavedFormation } from "./api";
import { t, useLocale } from "./i18n";
import { Modal, copyName } from "./SavedDialogs";

type Source = Pick<SavedFormation, "id" | "name">;

export function CombatSaveFormation({ team, source, onSaved, onCancel }: {
  team: ManualFormation;
  source?: Source;
  onSaved: (row: SavedFormation, team: ManualFormation) => void;
  onCancel: () => void;
}) {
  const es = useLocale() === "es";
  const [replace, setReplace] = useState(false);
  const [name, setName] = useState(source ? copyName(source.name) : "");
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const submitting = useRef(false);
  async function save() {
    if (submitting.current || (!replace && !name.trim())) return;
    submitting.current = true;
    setBusy(true);
    setError("");
    try {
      const row = replace && source
        ? await savedFormationApi.update(source.id, team)
        : await savedFormationApi.create(name.trim(), team);
      onSaved(row, team);
    } catch (e) {
      setError(errorMessage(e));
      submitting.current = false;
      setBusy(false);
    }
  }
  return (
    <Modal title={es ? "Guardar formación" : "Save formation"} role="dialog" onCancel={() => { if (!submitting.current) onCancel(); }}>
      <form onSubmit={e => { e.preventDefault(); void save(); }}>
        <fieldset disabled={busy} className="combat-save-options">
          <label><input type="radio" name="save-mode" checked={!replace} onChange={() => setReplace(false)} /> {es ? "Guardar como nueva" : "Save as new"}</label>
          {!replace && <label>{es ? "Nombre de la formación" : "Formation name"} <input required maxLength={80} value={name} onChange={e => setName(e.target.value)} /></label>}
          {source && <label><input type="radio" name="save-mode" checked={replace} onChange={() => setReplace(true)} /> {es ? "Sustituir" : "Replace"} «{source.name}»</label>}
        </fieldset>
        {error && <p role="alert">{error}</p>}
        <div className="modal-actions">
          <button type="button" disabled={busy} onClick={onCancel}>{t("svCancel")}</button>
          <button className="primary" disabled={busy || (!replace && !name.trim())}>
            {replace ? (es ? "Sustituir formación" : "Replace formation") : (es ? "Crear formación" : "Create formation")}
          </button>
        </div>
      </form>
    </Modal>
  );
}
