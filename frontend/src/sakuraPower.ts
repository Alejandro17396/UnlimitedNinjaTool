// Installed catalogues can still contain the original mistranslation.
export function sakuraPowerText(text: string): string {
  return text.replace(
    /After getting hit, reduce enemy Final Damage reduction\s*[-−](\d+)%/i,
    "After being attacked, decreases all enemies' Final Damage by $1%",
  );
}
