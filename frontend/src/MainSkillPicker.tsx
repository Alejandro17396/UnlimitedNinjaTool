import { useState } from "react";
import { mainSkill, mainSkills } from "./mainSkills";
import { Modal } from "./SavedDialogs";
import { t, useLocale } from "./i18n";

const icons = import.meta.glob<string>(
  "../../docs/evidencia/habilidades-main/*/*/icono.png",
  { eager: true, import: "default" },
);

export function MainSkillPicker({
  formationCard = false,
  value,
  onChange,
}: {
  formationCard?: boolean;
  value?: string | null;
  onChange: (id: string | null) => void;
}) {
  const es = useLocale() === "es";
  const title = es ? "Habilidad del main" : "Main skill";
  const none = es ? "Sin habilidad" : "No skill";
  const [open, setOpen] = useState(false);
  const [id, pick] = useState<string | null>(null);
  const active = mainSkill(value);
  const selected = mainSkill(id);
  function apply(next: string | null) {
    onChange(next);
    setOpen(false);
  }
  return (
    <>
      <button
        type="button"
        aria-haspopup="dialog"
        onClick={() => {
          pick(value ?? null);
          setOpen(true);
        }}
      >
        {formationCard && active && (
          <img
            className="fr-ability-icon"
            src={
              icons[
                `../../docs/evidencia/habilidades-main/${active.category}/${active.id}/icono.png`
              ]
            }
            alt=""
          />
        )}
        {formationCard ? (es ? "Cambiar habilidad" : "Change skill") : title} ·{" "}
        {active?.name ?? none}
      </button>
      {open && (
        <Modal title={title} role="dialog" onCancel={() => setOpen(false)}>
          <p>{es ? "Nivel máximo" : "Maximum level"}</p>
          <div className="main-skill-groups">
            {(["Attack", "Support", "Special"] as const).map((category, i) => (
              <section key={category}>
                <strong>
                  {es ? ["Ataque", "Apoyo", "Especial"][i] : category}
                </strong>
                <div className="main-talent-grid">
                  {mainSkills
                    .filter((s) => s.category === category)
                    .map((skill) => (
                      <button
                        key={skill.id}
                        aria-pressed={id === skill.id}
                        onClick={() => pick(skill.id)}
                      >
                        <img
                          alt=""
                          src={
                            icons[
                              `../../docs/evidencia/habilidades-main/${category}/${skill.id}/icono.png`
                            ]
                          }
                        />
                        {skill.name}
                      </button>
                    ))}
                </div>
              </section>
            ))}
          </div>
          {selected && <p>{es ? selected.summary : selected.description}</p>}
          <div className="modal-actions">
            <button onClick={() => apply(null)}>{none}</button>
            <button onClick={() => setOpen(false)}>{t("close")}</button>
            <button className="primary" onClick={() => apply(id)}>
              {es ? "Aplicar" : "Apply"}
            </button>
          </div>
        </Modal>
      )}
    </>
  );
}
