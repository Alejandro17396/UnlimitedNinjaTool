import type { NatureCode } from "./api";
import { displayLabel } from "./i18n/presentation";
const natureImages = import.meta.glob<string>("./assets/chakra/*.png", {
  eager: true,
  import: "default",
});
export function Nature({
  code,
  label = false,
}: {
  code: NatureCode;
  label?: boolean;
}) {
  const image = natureImages["./assets/chakra/" + code + ".png"];
  const name = displayLabel(
    code === "NONE" ? "Unassigned" : code[0] + code.slice(1).toLowerCase(),
  );
  return (
    <span className="combat-nature" title={name}>
      {image && <img src={image} alt={label ? "" : name} />}
      {label && name}
    </span>
  );
}
