import { useState } from "react";
import { useLocale } from "./i18n";
import { mainPortrait, mainPortraitUrl, portraitId, schools, variants } from "./mainPortraits";
import { Modal } from "./Media";

export function MainPortraitPicker({ value, onChange }: {
  value?: string | null;
  onChange: (id: string) => void;
}) {
  const [open, setOpen] = useState(false);
  const es = useLocale() === "es";
  const title = es ? "Retrato del main" : "Main portrait";
  const selected = mainPortrait(value);
  const groups = es ? ["Sin reencarnar", "Reencarnados"] : ["Base", "Reincarnated"];
  const genders = es ? ["Hombre", "Mujer"] : ["Male", "Female"];
  return <>
    <button type="button" className="main-portrait-trigger" aria-haspopup="dialog" onClick={() => setOpen(true)}>
      <img src={mainPortraitUrl(selected)} alt="" />{title}
    </button>
    {open && <Modal title={title} onClose={() => setOpen(false)}>
      <table className="main-portrait-options" aria-label={title}>
        <thead>
          <tr><td rowSpan={2} />{groups.map(group => <th key={group} colSpan={2}>{group}</th>)}</tr>
          <tr>{variants.map((variant, i) => <th key={i} scope="col">{genders[variant.gender === "hombre" ? 0 : 1]}</th>)}</tr>
        </thead>
        <tbody>{schools.map(school => <tr key={school}>
          <th scope="row">{school}</th>
          {variants.map(variant => {
            const id = portraitId(school, variant);
            const label = [school, groups[variant.form === "base" ? 0 : 1], genders[variant.gender === "hombre" ? 0 : 1]].join(" · ");
            return <td key={id}><button type="button" aria-label={label} title={label} aria-pressed={id === selected}
              onClick={() => { onChange(id); setOpen(false); }}>
              <img src={mainPortraitUrl(id)} alt="" />
            </button></td>;
          })}
        </tr>)}</tbody>
      </table>
    </Modal>}
  </>;
}
