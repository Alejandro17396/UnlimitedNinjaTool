import type { ReactNode } from "react";
import type { Band } from "./strategicApi";
import { displayLabel } from "./i18n/presentation";

// Original Mechanical Impact label and badge, shared by all five profiles.
export const mechanicalBandLabel = (band: string) =>
  displayLabel(
    band === "NONE"
      ? "Baseline / unbanded"
      : band
          .toLowerCase()
          .replaceAll("_", " ")
          .replace(/^./, (c) => c.toUpperCase()),
  );

export function MechanicalBand({
  band,
  children,
}: {
  band: Band;
  children?: ReactNode;
}) {
  return (
    <span className={`gd-band gd-band-${band.toLowerCase()}`}>
      {children ?? mechanicalBandLabel(band)}
    </span>
  );
}
