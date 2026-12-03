import { chakraNatures, type ChakraLevels, type ChakraNature } from "./api";
import { displayLabel } from "./i18n/presentation";

export function ChakraLevelsEditor({ levels, onChange }: {
  levels?: ChakraLevels;
  onChange: (nature: ChakraNature, level: number) => void;
}) {
  return chakraNatures.map(nature => (
    <label key={nature}>
      {displayLabel(nature[0] + nature.slice(1).toLowerCase())}
      <select value={levels?.[nature] ?? 1}
        onChange={event => onChange(nature, Number(event.currentTarget.value))}>
        {Array.from({ length: 15 }, (_, i) => <option key={i + 1}>{i + 1}</option>)}
      </select>
    </label>
  ));
}
