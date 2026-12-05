import { useState } from "react";
import { mainTalent, talents } from "./mainBuild";
import type { MainBuild } from "./api";
import { Modal } from "./SavedDialogs";
import { t, useLocale } from "./i18n";
import { Pager, usePaging } from "./Pager";

const icons = import.meta.glob<string>(
  "../../docs/evidencia/talentos-main/*/*/icono.png",
  { eager: true, import: "default" },
);
function icon(talent: (typeof talents)[number]) {
  return icons[
    "../../docs/evidencia/talentos-main/" +
      talent.rarity +
      "/" +
      talent.id +
      "/icono.png"
  ];
}
export function MainTalentPicker({
  formationCard = false,
  value,
  onChange,
}: {
  formationCard?: boolean;
  value?: MainBuild["talent"];
  onChange: (id: string | null) => void;
}) {
  const es = useLocale() === "es";
  const [open, setOpen] = useState(false);
  const selected = mainTalent(value);
  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        onClick={() => setOpen(true)}
      >
        {formationCard && selected && (
          <img className="fr-ability-icon" src={icon(selected)} alt="" />
        )}
        {formationCard
          ? es
            ? "Cambiar talento"
            : "Change talent"
          : es
            ? "Talento del main"
            : "Main talent"}{" "}
        · {selected?.name ?? (es ? "Sin talento" : "No talent")}
      </button>
      {open && (
        <TalentDialog
          selected={value}
          close={() => setOpen(false)}
          apply={(id) => {
            onChange(id);
            setOpen(false);
          }}
        />
      )}
    </>
  );
}
function TalentDialog({
  selected,
  close,
  apply,
}: {
  selected?: string | null;
  close: () => void;
  apply: (v: string | null) => void;
}) {
  const es = useLocale() === "es";
  const [tier, setTier] = useState(mainTalent(selected)?.rarity ?? "SR");
  const [pick, setPick] = useState(selected ?? null);
  const chosen = mainTalent(pick);
  const subset = talents.filter((t) => t.rarity === tier);
  const pages = usePaging(subset, 8, tier);
  const title = es ? "Talento del main" : "Main talent";
  return (
    <Modal title={title} role="dialog" onCancel={close}>
      <div className="combat-tabs">
        {["SR", "SSR", "UR"].map((r) => (
          <button key={r} aria-pressed={tier === r} onClick={() => setTier(r)}>
            {r}
          </button>
        ))}
      </div>
      <div className="main-talent-grid">
        {pages.slice.map((item) => (
          <button
            key={item.id}
            aria-pressed={pick === item.id}
            onClick={() => setPick(item.id)}
          >
            <img src={icon(item)} alt="" />
            {item.name}
          </button>
        ))}
      </div>
      <Pager {...pages} onPage={pages.setPage} label={title} />
      {chosen && (
        <section>
          <strong>{chosen.name}</strong>
          <p>{es ? chosen.summary : chosen.description}</p>
        </section>
      )}
      <div className="modal-actions">
        <button onClick={() => apply(null)}>
          {es ? "Sin talento" : "No talent"}
        </button>
        <button onClick={close}>{t("close")}</button>
        <button className="primary" onClick={() => apply(pick)}>
          {es ? "Aplicar" : "Apply"}
        </button>
      </div>
    </Modal>
  );
}
