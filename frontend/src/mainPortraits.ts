const images = import.meta.glob<string>("../../Retratos de los mains/*/*.png", {
  eager: true,
  import: "default",
});

export const schools = ["Genjutsu", "Taijutsu", "Ninjutsu"] as const;
export const variants = [
  { form: "base", gender: "hombre" },
  { form: "base", gender: "mujer" },
  { form: "reencarnado", gender: "hombre" },
  { form: "reencarnado", gender: "mujer" },
] as const;

export function portraitId(school: typeof schools[number], variant: typeof variants[number]) {
  return `main:portrait:${school.toLowerCase()}-${variant.gender}-${variant.form}`;
}

const urls = new Map<string, string>();
for (const school of schools) {
  for (const variant of variants) {
    const base = variant.form === "base";
    const group = base ? "Sin reencarnar" : "Reencarnados";
    const form = base || variant.gender === "hombre" ? variant.form : "reencarnada";
    const filename = `${school}-${variant.gender}-${form}.png`;
    urls.set(portraitId(school, variant), images[`../../Retratos de los mains/${group}/${filename}`]);
  }
}

const defaultId = portraitId("Genjutsu", variants[2]);
export const mainPortrait = (id?: string | null) => id && urls.has(id) ? id : defaultId;
export const mainPortraitUrl = (id: string) => urls.get(id);
