import type { en } from "./en";
import { general } from "./es-general";
import { ninjaSaved } from "./es-ninja-saved";
import { generators } from "./es-generators";
import { library } from "./es-library";
import { collections } from "./es-collections";
import { formation } from "./es-formation";
import { discovery } from "./es-discovery";
import { gameData } from "./es-gameData";
import { comparisonEs } from "./comparison";

/** UI text only. Missing entries use English; game content keeps its own language. */
export const es = {
  ...comparisonEs,
  ...general,
  ...ninjaSaved,
  ...generators,
  ...library,
  ...collections,
  ...formation,
  ...discovery,
  ...gameData,
} satisfies Partial<Record<keyof typeof en, string>>;
