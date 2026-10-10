import type { OpponentScope } from "./api";
import { t } from "./i18n";
import { displayLabel } from "./i18n/presentation";

/** Opponent qualification for static CC equivalents, shared by all build contexts. */
export function OpponentContext({
  value,
  onChange,
}: {
  value?: OpponentScope | null;
  onChange: (value: OpponentScope | null) => void;
}) {
  const update = (patch: Partial<OpponentScope>) => {
    const next = {
      role: value?.role ?? null,
      nature: value?.nature ?? null,
      ...(value?.gender ? { gender: value.gender } : {}),
      ...patch,
    };
    if (!next.gender) delete next.gender;
    onChange(next.role || next.nature || next.gender ? next : null);
  };
  return (
    <fieldset>
      <legend>{t("nbOpponentContext")}</legend>
      <label>
        {t("nbEnemyRole")}{" "}
        <select
          aria-label={t("nbEnemyRole")}
          value={value?.role ?? ""}
          onChange={(e) => update({ role: e.target.value || null })}
        >
          <option value="">{t("nbUnspecified")}</option>
          {["SUPPORT", "ASSAULTER", "VANGUARD"].map((role) => (
            <option key={role} value={role}>
              {displayLabel(role)}
            </option>
          ))}
        </select>
      </label>{" "}
      <label>
        {t("nbEnemyNature")}{" "}
        <select
          aria-label={t("nbEnemyNature")}
          value={value?.nature ?? ""}
          onChange={(e) => update({ nature: e.target.value || null })}
        >
          <option value="">{t("nbUnspecified")}</option>
          {["NONE", "FIRE", "WATER", "EARTH", "WIND", "THUNDER"].map(
            (nature) => (
              <option key={nature} value={nature}>
                {displayLabel(nature)}
              </option>
            ),
          )}
        </select>
      </label>
      <label>
        {t("nbEnemyGender")}{" "}
        <select
          aria-label={t("nbEnemyGender")}
          value={value?.gender ?? ""}
          onChange={(e) =>
            update({
              gender: (e.target.value as OpponentScope["gender"]) || null,
            })
          }
        >
          <option value="">{t("nbUnspecified")}</option>
          <option value="MALE">{displayLabel("Male")}</option>
          <option value="FEMALE">{displayLabel("Female")}</option>
        </select>
      </label>
      <p className="muted">{t("nbOpponentHint")}</p>
    </fieldset>
  );
}
