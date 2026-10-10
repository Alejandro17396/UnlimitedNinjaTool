import { useEffect, useState } from "react";
import {
  catalogueExchangeApi as api,
  type PackagePreview,
  type PackageChange,
} from "./catalogueExchangeApi";
import { errorMessage } from "./api";
import type { WriteOutcome } from "./gameDataApi";
import { useLocale } from "./i18n";

const texts = {
  es: {
    title: "Actualizaciones",
    intro:
      "Comparte el catálogo completo o incorpora un paquete recibido. Incluye ninjas, equipos, accesorios, estados e imágenes. Las builds, colecciones y preferencias personales quedan fuera.",
    export: "Exportar catálogo…",
    import: "Importar actualización…",
    guide: "Guardar guía para IA…",
    guideHelp:
      "Elige dónde guardar la guía; no necesitas seleccionar ninguna entrada. Se crea una carpeta con instrucciones en español, esquema, ejemplos y el vocabulario de tu catálogo. Adjunta esos archivos a la IA y después dale el contenido nuevo para preparar un JSON individual.",
    format:
      "Se genera un único archivo .uncatalogue con todos los datos e imágenes. Puede ocupar bastante espacio; no necesitas descomprimirlo. La importación compara por identidad y conserva el contenido propio.",
    working: "Preparando datos e imágenes…",
    exported: "Catálogo exportado",
    guideSaved: "Guía guardada",
    entries: "definiciones",
    images: "imágenes",
    comparison: "Comparación con tu catálogo",
    added: "Añadir",
    updated: "Actualizar",
    conflicts: "Conservar edición local",
    unchanged: "Sin cambios",
    content: "Ninjas y sets",
    type: "Contenido",
    ninjas: "Ninjas",
    equipment: "Equipos",
    accessories: "Accesorios",
    statuses: "Estados",
    stats: "Estadísticas y relaciones",
    media: "Imágenes y asociaciones",
    conflictHelp:
      "Las diferencias en entradas modificadas localmente se conservan. Se aplican los demás cambios compatibles. No se borran entradas ni se copia qué contenido había archivado quien exportó el paquete.",
    noChanges: "Este paquete no contiene cambios pendientes compatibles.",
    allApplied: "Los cambios de este paquete ya están aplicados.",
    received: "Este paquete ya se aplicó.",
    apply: "Aplicar actualización",
    close: "Cerrar comparación",
    editing:
      "Activa la edición de datos para aplicar la actualización. Puedes exportar y comparar sin activarla.",
    confirm: "¿Aplicar estos cambios al catálogo?",
    backup:
      "Se creará un backup antes de guardar. Tus builds y colecciones se conservan.",
    cancel: "Cancelar",
    done: "Actualización aplicada. El catálogo ya está disponible en bibliotecas, constructores y generadores.",
  },
  en: {
    title: "Updates",
    intro:
      "Share the complete catalogue or import a package you received. Includes Ninjas, Equipment, Accessories, statuses and images. Personal builds, Collections and preferences are excluded.",
    export: "Export catalogue…",
    import: "Import update…",
    guide: "Save AI guide…",
    guideHelp:
      "Choose where to save the guide; no entry selection is needed. Creates a folder with English instructions, the schema, examples and your catalogue's vocabulary. Attach those files to an AI, then provide the new content to prepare an individual JSON definition.",
    format:
      "Creates a single .uncatalogue file with all data and images. It can be large; no extraction is needed. Import compares by identity and preserves your own content.",
    working: "Preparing data and images…",
    exported: "Catalogue exported",
    guideSaved: "Guide saved",
    entries: "definitions",
    images: "images",
    comparison: "Comparison with your catalogue",
    added: "Add",
    updated: "Update",
    conflicts: "Keep local edit",
    unchanged: "Unchanged",
    content: "Ninjas and sets",
    type: "Content",
    ninjas: "Ninjas",
    equipment: "Equipment",
    accessories: "Accessories",
    statuses: "Statuses",
    stats: "Statistics and relationships",
    media: "Images and associations",
    conflictHelp:
      "Differences in locally edited entries are kept. Other compatible changes are applied. Entries are not deleted and the exporter's archive choices are not copied.",
    noChanges: "This package has no compatible pending changes.",
    allApplied: "This package's changes are already applied.",
    received: "This package has already been applied.",
    apply: "Apply update",
    close: "Close comparison",
    editing:
      "Enable data editing to apply the update. Export and comparison are available with editing off.",
    confirm: "Apply these changes to the catalogue?",
    backup:
      "A backup is taken before saving. Your builds and Collections are preserved.",
    cancel: "Cancel",
    done: "Update applied. Libraries, Builders and Generators now use the catalogue.",
  },
};

export function CatalogueUpdates({
  editing,
  onWritten,
}: {
  editing: boolean;
  onWritten: (outcome: WriteOutcome) => void;
}) {
  const language = useLocale();
  const text = texts[language];
  const [preview, setPreview] = useState<PackagePreview>();
  const [busy, setBusy] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState<{
    kind: "export" | "guide" | "done";
    path?: string;
    definitions?: number;
    images?: number;
  }>();
  useEffect(
    () => () => {
      void api.discard().catch(() => undefined);
    },
    [],
  );
  const run = async (work: () => Promise<void>) => {
    if (busy) return;
    setBusy(true);
    setError("");
    setMessage(undefined);
    try {
      await work();
    } catch (e) {
      setError(errorMessage(e));
      setPreview(undefined);
      setConfirm(false);
    } finally {
      setBusy(false);
    }
  };
  const close = () => {
    setPreview(undefined);
    setConfirm(false);
    void api.discard().catch(() => undefined);
  };
  const category = (change: PackageChange) =>
    change.area === "content"
      ? change.id.startsWith("ninja:")
        ? "ninjas"
        : change.id.startsWith("equipment_set:")
          ? "equipment"
          : "accessories"
      : change.area === "statuses"
        ? "statuses"
        : change.area === "asset" || change.area === "link"
          ? "media"
          : "stats";
  const categories = [
    "ninjas",
    "equipment",
    "accessories",
    "statuses",
    "stats",
    "media",
  ] as const;
  const group = (changes: PackageChange[], title: string) =>
    changes.length > 0 && (
      <details className="catalogue-change-list">
        <summary>
          {title} · {changes.length}
        </summary>
        <ul>
          {changes.map((change) => (
            <li key={`${change.area}:${change.id}`}>
              <strong>{change.name}</strong>{" "}
              <span className="muted">({text[category(change)]})</span>
            </li>
          ))}
        </ul>
      </details>
    );
  return (
    <section className="catalogue-updates" aria-label={text.title}>
      <h2>{text.title}</h2>
      <p>{text.intro}</p>
      <div className="gdm-actions">
        <button
          disabled={busy}
          onClick={() =>
            void run(async () => {
              const result = await api.export();
              if (result) setMessage({ kind: "export", ...result });
            })
          }
        >
          {text.export}
        </button>
        <button
          disabled={busy}
          onClick={() =>
            void run(async () => {
              const result = await api.preview();
              if (result) {
                setPreview(result);
                setConfirm(false);
              }
            })
          }
        >
          {text.import}
        </button>
        <button
          disabled={busy}
          onClick={() =>
            void run(async () => {
              const path = await api.guide();
              if (path) setMessage({ kind: "guide", path });
            })
          }
        >
          {text.guide}
        </button>
      </div>
      <p className="muted">{text.format}</p>
      <p className="muted">{text.guideHelp}</p>
      {busy && <p role="status">{text.working}</p>}
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      {message && (
        <div className="gdm-success" role="status">
          <strong>
            {message.kind === "done"
              ? text.done
              : message.kind === "export"
                ? text.exported
                : text.guideSaved}
          </strong>
          {message.path && (
            <p className="catalogue-export-path">{message.path}</p>
          )}
          {message.definitions !== undefined && (
            <p>
              {message.definitions} {text.entries} · {message.images}{" "}
              {text.images}
            </p>
          )}
        </div>
      )}
      {preview && (
        <div className="catalogue-package-preview">
          <h3>{text.comparison}</h3>
          <p>
            <strong>{preview.file_name}</strong>
          </p>
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>{text.type}</th>
                  <th>{text.added}</th>
                  <th>{text.updated}</th>
                  <th>{text.conflicts}</th>
                </tr>
              </thead>
              <tbody>
                {categories.map((area) => (
                  <tr key={area}>
                    <th scope="row">{text[area]}</th>
                    {[preview.added, preview.updated, preview.conflicts].map(
                      (changes, index) => (
                        <td key={index}>
                          {changes.filter((c) => category(c) === area).length}
                        </td>
                      ),
                    )}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="muted">
            {text.unchanged}: {preview.unchanged}
          </p>
          {group(preview.added, text.added)}
          {group(preview.updated, text.updated)}
          {group(preview.conflicts, text.conflicts)}
          {preview.conflicts.length > 0 && (
            <p className="notice">{text.conflictHelp}</p>
          )}
          {!preview.has_changes && (
            <p role="status">
              {preview.already_applied
                ? text.received
                : preview.conflicts.length > 0
                  ? text.noChanges
                  : text.allApplied}
            </p>
          )}
          {!editing && preview.has_changes && (
            <p className="notice">{text.editing}</p>
          )}
          <div className="gdm-actions">
            <button
              disabled={busy || !editing || !preview.has_changes}
              onClick={() => setConfirm(true)}
            >
              {text.apply}
            </button>
            <button disabled={busy} onClick={close}>
              {text.close}
            </button>
          </div>
          {confirm && (
            <div
              className="gdm-confirm"
              role="alertdialog"
              aria-label={text.confirm}
            >
              <h3>{text.confirm}</h3>
              <p>{text.backup}</p>
              <div className="gdm-actions">
                <button
                  disabled={busy || !editing}
                  onClick={() =>
                    void run(async () => {
                      const result = await api.apply(preview);
                      close();
                      setMessage({ kind: "done" });
                      onWritten(result);
                    })
                  }
                >
                  {text.apply}
                </button>
                <button disabled={busy} onClick={() => setConfirm(false)}>
                  {text.cancel}
                </button>
              </div>
            </div>
          )}
        </div>
      )}
    </section>
  );
}
