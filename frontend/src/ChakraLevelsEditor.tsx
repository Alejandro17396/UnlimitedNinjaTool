import { displayLabel } from "./i18n/presentation";
import { Nature } from "./Nature";
import { chakraNatures, type ChakraLevels, type ChakraNature } from "./api";

export function ChakraLevelsEditor({
  levels,
  withIcons = false,
  onChange,
}: {
  levels?: ChakraLevels;
  withIcons?: boolean;
  onChange: (nature: ChakraNature, level: number) => void;
}) {
  const controls = chakraNatures.map((nature) => (
    <label key={nature}>
      {withIcons ? (
        <Nature code={nature} label />
      ) : (
        displayLabel(nature[0] + nature.slice(1).toLowerCase())
      )}
      <select
        value={levels?.[nature] ?? 1}
        onChange={(event) =>
          onChange(nature, Number(event.currentTarget.value))
        }
      >
        {Array.from({ length: 15 }, (_, i) => (
          <option key={i + 1}>{i + 1}</option>
        ))}
      </select>
    </label>
  ));
  return withIcons ? <div className="fr-chakras">{controls}</div> : controls;
}
