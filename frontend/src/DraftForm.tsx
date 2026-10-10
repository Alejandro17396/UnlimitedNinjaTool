/** The Draft form: a PARTIAL editor of the Draft's JSON document. Each control reads one path of
 * the document and writes that path back; nothing is rebuilt from the controls, so every field
 * the form does not show (unknown fields, complex effects, notes, evidence, awakenings) stays as
 * it was. Identities of an existing definition (its ID, its pieces' IDs and slots, its stages)
 * are shown read-only in an Edit. */
import { useEffect, useState } from "react";
import {
  advancedReasons,
  effectSites,
  getAt,
  isObject,
  newAction,
  newStaticEffect,
  newStatusEffect,
  isStatusApplication,
  setStages,
  setAt,
  type EffectSite,
  type Json,
  type JsonObject,
  type Path,
} from "./draftDocument";
import type { DraftKind, DraftMode, DraftVocabulary } from "./gameDataApi";
import { t, tf, type MessageKey } from "./i18n";
import { st } from "./statusManagementText";
import { StatusText } from "./StatusHelp";

export interface FormContext {
  document: JsonObject;
  /** EDIT: the definition as stored, whose identities cannot change. */
  original: JsonObject | null;
  mode: DraftMode;
  kind: DraftKind;
  vocabulary: DraftVocabulary | undefined;
  set: (path: Path, value: Json | undefined) => void;
}

const asText = (value: Json | undefined) =>
  typeof value === "string" ? value : value == null ? "" : String(value);
const list = (value: Json | undefined): Json[] =>
  Array.isArray(value) ? value : [];
const label = (code: string) =>
  code
    .toLowerCase()
    .split("_")
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(" ");

function TextInput({
  name,
  ctx,
  path,
  optional = false,
  multiline = false,
  readOnly = false,
  hint,
}: {
  name: string;
  ctx: FormContext;
  path: Path;
  optional?: boolean;
  multiline?: boolean;
  readOnly?: boolean;
  hint?: string;
}) {
  const value = asText(getAt(ctx.document, path));
  const write = (next: string) =>
    ctx.set(path, optional && next === "" ? undefined : next);
  return (
    <label className="gdf-field">
      {name}
      {multiline ? (
        <textarea
          value={value}
          readOnly={readOnly}
          rows={3}
          onChange={(e) => write(e.target.value)}
        />
      ) : (
        <input
          value={value}
          readOnly={readOnly}
          placeholder={hint}
          onChange={(e) => write(e.target.value)}
        />
      )}
    </label>
  );
}

/** A number field that keeps what is being typed and writes only valid numbers. */
function NumberInput({
  name,
  ctx,
  path,
  optional = false,
  integer = false,
}: {
  name: string;
  ctx: FormContext;
  path: Path;
  optional?: boolean;
  integer?: boolean;
}) {
  const stored = getAt(ctx.document, path);
  const [text, setText] = useState(asText(stored));
  useEffect(() => {
    setText((current) =>
      Number(current) === stored && current !== "" ? current : asText(stored),
    );
  }, [stored]);
  const invalid =
    text !== "" &&
    (!Number.isFinite(Number(text)) ||
      (integer && !Number.isInteger(Number(text))));
  return (
    <label className="gdf-field">
      {name}
      <input
        inputMode="decimal"
        value={text}
        aria-invalid={invalid || undefined}
        onChange={(e) => {
          const next = e.target.value.trim();
          setText(e.target.value);
          if (next === "") {
            if (optional) ctx.set(path, undefined);
          } else if (
            Number.isFinite(Number(next)) &&
            (!integer || Number.isInteger(Number(next)))
          )
            ctx.set(path, Number(next));
        }}
      />
    </label>
  );
}

function SelectInput({
  name,
  ctx,
  path,
  options,
  optional = false,
  readOnly = false,
  onPick,
}: {
  name: string;
  ctx: FormContext;
  path: Path;
  options: { value: string; label: string }[];
  optional?: boolean;
  readOnly?: boolean;
  onPick?: (value: string) => void;
}) {
  const value = asText(getAt(ctx.document, path));
  const known = options.some((o) => o.value === value);
  return (
    <label className="gdf-field">
      {name}
      <select
        value={value}
        disabled={readOnly}
        onChange={(e) => {
          const next = e.target.value;
          if (onPick) onPick(next);
          else ctx.set(path, optional && next === "" ? undefined : next);
        }}
      >
        {(optional || value === "") && (
          <option value="">{t("gdFormNone")}</option>
        )}
        {value !== "" && !known && (
          <option value={value}>{tf("gdEffectUnknown", { id: value })}</option>
        )}
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </select>
    </label>
  );
}
const codes = (values: string[] | undefined) =>
  (values ?? []).map((value) => ({ value, label: label(value) }));
const choices = (values: { id: string; label: string }[] | undefined) =>
  (values ?? []).map((c) => ({ value: c.id, label: `${c.label} (${c.id})` }));

/** `original_text.text`: editable when present; added with an explicit button. */
function OriginalText({ ctx, path }: { ctx: FormContext; path: Path }) {
  const original = getAt(ctx.document, path);
  if (!isObject(original))
    return (
      <button
        type="button"
        onClick={() =>
          ctx.set(path, {
            text: "",
            language: "en",
            provenance: "Game Data Manager",
          })
        }
      >
        {t("gdFormAddOriginalText")}
      </button>
    );
  return (
    <TextInput
      name={t("gdFormOriginalText")}
      ctx={ctx}
      path={[...path, "text"]}
      multiline
    />
  );
}

function IdField({ ctx, path }: { ctx: FormContext; path: Path }) {
  const locked = ctx.mode === "EDIT";
  return (
    <>
      <TextInput name={t("gdFormId")} ctx={ctx} path={path} readOnly={locked} />
      {locked && <p className="muted gdf-note">{t("gdFormIdLocked")}</p>}
    </>
  );
}

// ---- Effects (static MODIFY_STAT / ADD_IMMUNITY only).

function StatSelect({
  ctx,
  path,
  name = t("gdFormStat"),
}: {
  ctx: FormContext;
  path: Path;
  name?: string;
}) {
  return (
    <SelectInput
      name={name}
      ctx={ctx}
      path={path}
      options={choices(ctx.vocabulary?.stats)}
    />
  );
}

function SimpleEffect({ ctx, path }: { ctx: FormContext; path: Path }) {
  const effect = getAt(ctx.document, path) as JsonObject;
  const actions = list(effect.actions);
  const roles = list(getAt(effect, ["target", "roles"]));
  const firstStat = ctx.vocabulary?.stats[0]?.id ?? "";
  const firstMechanic = ctx.vocabulary?.immunity_mechanics[0]?.id ?? "";
  return (
    <div className="gdf-effect" data-testid="simple-effect">
      <div className="gdf-row">
        <code>{asText(effect.id)}</code>
        <button type="button" onClick={() => ctx.set(path, undefined)}>
          {t("gdEffectRemove")}
        </button>
      </div>
      <div className="gdf-grid">
        <SelectInput
          name={t("gdEffectTarget")}
          ctx={ctx}
          path={[...path, "target", "side"]}
          options={codes(ctx.vocabulary?.sides)}
        />
        <label className="gdf-check">
          <input
            type="checkbox"
            checked={getAt(effect, ["target", "include_self"]) === true}
            onChange={(e) =>
              ctx.set(
                [...path, "target", "include_self"],
                e.target.checked ? true : undefined,
              )
            }
          />
          {t("gdEffectIncludeSelf")}
        </label>
        <fieldset className="gdf-roles">
          <legend>{t("gdEffectRoles")}</legend>
          {(ctx.vocabulary?.roles ?? []).map((role) => (
            <label key={role} className="gdf-check">
              <input
                type="checkbox"
                checked={roles.includes(role)}
                onChange={(e) => {
                  const next = e.target.checked
                    ? [...roles, role]
                    : roles.filter((r) => r !== role);
                  ctx.set(
                    [...path, "target", "roles"],
                    next.length ? next : undefined,
                  );
                }}
              />
              {label(role)}
            </label>
          ))}
        </fieldset>
        <SelectInput
          name={t("gdEffectSupport")}
          ctx={ctx}
          path={[...path, "calculation_support"]}
          options={codes(ctx.vocabulary?.calculation_supports)}
        />
      </div>
      {actions.map((action, a) => {
        const at = [...path, "actions", a];
        const type = asText(getAt(action, ["type"]));
        return (
          <div className="gdf-action" key={a} data-testid="effect-action">
            <SelectInput
              name={t("gdEffectAction")}
              ctx={ctx}
              path={[...at, "type"]}
              options={[
                { value: "MODIFY_STAT", label: "MODIFY_STAT" },
                { value: "ADD_IMMUNITY", label: "ADD_IMMUNITY" },
              ]}
              onPick={(next) =>
                next !== type &&
                ctx.set(
                  at,
                  newAction(
                    next as "MODIFY_STAT" | "ADD_IMMUNITY",
                    firstStat,
                    firstMechanic,
                  ),
                )
              }
            />
            {type === "MODIFY_STAT" ? (
              <>
                <StatSelect ctx={ctx} path={[...at, "stat_id"]} />
                <SelectInput
                  name={t("gdEffectOperation")}
                  ctx={ctx}
                  path={[...at, "operation"]}
                  options={codes(ctx.vocabulary?.operations)}
                />
                <NumberInput
                  name={t("gdFormValue")}
                  ctx={ctx}
                  path={[...at, "value"]}
                />
                <SelectInput
                  name={t("gdEffectStacking")}
                  ctx={ctx}
                  path={[...at, "stacking_rule"]}
                  options={codes(ctx.vocabulary?.stacking_rules)}
                  optional
                />
                <SelectInput
                  name={t("gdEffectCap")}
                  ctx={ctx}
                  path={[...at, "cap_policy"]}
                  options={codes(ctx.vocabulary?.cap_policies)}
                  optional
                />
              </>
            ) : (
              <>
                <SelectInput
                  name={t("gdEffectMechanic")}
                  ctx={ctx}
                  path={[...at, "mechanic_id"]}
                  options={choices(ctx.vocabulary?.immunity_mechanics)}
                />
                <NumberInput
                  name={t("gdEffectImmunityValue")}
                  ctx={ctx}
                  path={[...at, "value"]}
                  optional
                />
              </>
            )}
            {actions.length > 1 && (
              <button type="button" onClick={() => ctx.set(at, undefined)}>
                {t("gdFormRemove")}
              </button>
            )}
          </div>
        );
      })}
      <button
        type="button"
        onClick={() =>
          ctx.set(
            [...path, "actions", actions.length],
            newAction("MODIFY_STAT", firstStat, firstMechanic),
          )
        }
      >
        {t("gdEffectAddAction")}
      </button>
      <TextInput
        name={t("gdEffectSourceText")}
        ctx={ctx}
        path={[...path, "source_text"]}
        optional
        multiline
      />
    </div>
  );
}

function AdvancedEffect({
  effect,
  reasons,
}: {
  effect: Json;
  reasons: string[];
}) {
  const actions = list(getAt(effect, ["actions"]))
    .map((a) => asText(getAt(a, ["type"])))
    .join(", ");
  return (
    <div className="gdf-effect gdf-advanced" data-testid="advanced-effect">
      <code>{asText(getAt(effect, ["id"]))}</code>
      <span>
        {asText(getAt(effect, ["trigger"]))} · {actions}
      </span>
      {typeof getAt(effect, ["source_text"]) === "string" && (
        <span className="muted">{asText(getAt(effect, ["source_text"]))}</span>
      )}
      <p className="muted gdf-note">
        {tf("gdEffectAdvanced", { reasons: reasons.join(", ") })}
      </p>
    </div>
  );
}

function EffectsEditor({ ctx, site }: { ctx: FormContext; site: EffectSite }) {
  const effects = list(getAt(ctx.document, site.path));
  return (
    <section className="gdf-site" aria-label={site.label}>
      <h4>{site.label}</h4>
      {effects.length === 0 && <p className="muted">{t("gdEffectNone")}</p>}
      {effects.map((effect, i) => {
        const reasons = advancedReasons(effect);
        return isStatusApplication(effect) ? (
          <StatusApplicationEditor key={i} ctx={ctx} path={[...site.path, i]} />
        ) : reasons.length === 0 ? (
          <SimpleEffect key={i} ctx={ctx} path={[...site.path, i]} />
        ) : (
          <AdvancedEffect key={i} effect={effect} reasons={reasons} />
        );
      })}
      <button
        type="button"
        onClick={() =>
          ctx.set(
            [...site.path, effects.length],
            newStaticEffect(ctx.document, ctx.vocabulary?.stats[0]?.id ?? ""),
          )
        }
      >
        {t("gdEffectAdd")}
      </button>
      <button
        type="button"
        disabled={!ctx.vocabulary?.statuses.length}
        onClick={() =>
          ctx.set(
            [...site.path, effects.length],
            newStatusEffect(
              ctx.document,
              ctx.vocabulary?.statuses[0]?.id ?? "",
            ),
          )
        }
      >
        {st("stApplyAction")}
      </button>
    </section>
  );
}

function StatusApplicationEditor({
  ctx,
  path,
}: {
  ctx: FormContext;
  path: Path;
}) {
  const action = [...path, "actions", 0];
  const statusId = asText(getAt(ctx.document, [...action, "status_id"]));
  const name =
    ctx.vocabulary?.statuses.find((s) => s.id === statusId)?.label ?? statusId;
  const magnitude = getAt(ctx.document, [...action, "magnitude"]);
  return (
    <div className="gdf-effect" data-testid="status-application-editor">
      <code>{asText(getAt(ctx.document, [...path, "id"]))}</code>
      <p className="muted">{st("stEffectHint")}</p>
      <div className="gdf-grid">
        <SelectInput
          name={st("stStatus")}
          ctx={ctx}
          path={[...action, "status_id"]}
          options={choices(ctx.vocabulary?.statuses)}
        />
        <NumberInput
          name={st("stSourceStrength")}
          ctx={ctx}
          path={[...action, "magnitude"]}
          optional
        />
        <NumberInput
          name={st("stDuration")}
          ctx={{
            ...ctx,
            set: (at, value) => {
              if (typeof value === "number") {
                // Both declarations describe this single status application's duration.
                const doc = setAt(ctx.document, at, value);
                const updated = getAt(doc, path);
                if (isObject(updated))
                  ctx.set(path, {
                    ...updated,
                    lifetime: { type: "TIMED", duration_rounds: value },
                  });
              }
            },
          }}
          path={[...action, "duration_rounds"]}
          integer
        />
        <SelectInput
          name={st("stTrigger")}
          ctx={ctx}
          path={[...path, "trigger"]}
          options={codes(ctx.vocabulary?.triggers)}
        />
        <SelectInput
          name={st("stSide")}
          ctx={ctx}
          path={[...path, "target", "side"]}
          options={codes(ctx.vocabulary?.sides)}
        />
        <SelectInput
          name={st("stSelection")}
          ctx={ctx}
          path={[...path, "target", "selection"]}
          options={codes(ctx.vocabulary?.selections)}
        />
        <NumberInput
          name={st("stChance")}
          ctx={ctx}
          path={[...path, "chance"]}
          optional
        />
      </div>
      <TextInput
        name={st("stSource")}
        ctx={ctx}
        path={[...path, "source_text"]}
        optional
        multiline
      />
      <p>
        <StatusText
          text={name}
          reference={{
            status_id: statusId,
            magnitude: typeof magnitude === "number" ? magnitude : undefined,
          }}
        />
      </p>
      <button type="button" onClick={() => ctx.set(path, undefined)}>
        {st("stEffectRemove")}
      </button>
    </div>
  );
}

function Section({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) {
  return (
    <fieldset className="gdf-section">
      <legend>{title}</legend>
      {children}
    </fieldset>
  );
}

// ---- Ninja.

const attributes = ["force", "chakra", "agility", "power"] as const;

function NinjaForm({ ctx }: { ctx: FormContext }) {
  const doc = ctx.document;
  const groups = list(doc.character_group_ids).map(asText).join(", ");
  const [groupText, setGroupText] = useState(groups);
  useEffect(() => setGroupText(groups), [groups]);
  return (
    <>
      <Section title={t("gdFormIdentity")}>
        <IdField ctx={ctx} path={["id"]} />
        <TextInput name={t("gdFormName")} ctx={ctx} path={["name"]} />
      </Section>
      <Section title={t("gdFormClassification")}>
        <div className="gdf-grid">
          <SelectInput
            name={t("gdFormRole")}
            ctx={ctx}
            path={["role"]}
            options={codes(ctx.vocabulary?.roles)}
          />
          <SelectInput
            name={t("gdFormCombatType")}
            ctx={ctx}
            path={["combat_type"]}
            options={codes(ctx.vocabulary?.combat_types)}
            optional
          />
          <SelectInput
            name={t("gdFormGender")}
            ctx={ctx}
            path={["gender"]}
            options={codes(ctx.vocabulary?.genders)}
            optional
          />
          <TextInput
            name={t("gdFormRating")}
            ctx={ctx}
            path={["rating"]}
            optional
          />
          <NumberInput
            name={t("gdFormReleaseYear")}
            ctx={ctx}
            path={["release_year"]}
            optional
            integer
          />
          <NumberInput
            name={t("gdFormReleaseMonth")}
            ctx={ctx}
            path={["release_month"]}
            optional
            integer
          />
        </div>
        <label className="gdf-field">
          {t("gdFormGroups")}
          <input
            value={groupText}
            placeholder={t("gdFormGroupsHint")}
            list="gdf-groups"
            onChange={(e) => {
              setGroupText(e.target.value);
              const next = e.target.value
                .split(",")
                .map((g) => g.trim())
                .filter(Boolean);
              ctx.set(["character_group_ids"], next.length ? next : undefined);
            }}
          />
          <datalist id="gdf-groups">
            {(ctx.vocabulary?.character_groups ?? []).map((g) => (
              <option key={g} value={g} />
            ))}
          </datalist>
        </label>
      </Section>
      <Section title={t("gdFormAttributes")}>
        {isObject(doc.base_attributes) ? (
          <>
            <div className="gdf-attributes">
              {attributes.map((a) => (
                <div key={a} className="gdf-attribute">
                  <strong>{label(a)}</strong>
                  <NumberInput
                    name={`${label(a)} · ${t("gdFormValue")}`}
                    ctx={ctx}
                    path={["base_attributes", a, "value"]}
                  />
                  <NumberInput
                    name={`${label(a)} · ${t("gdFormGrowth")}`}
                    ctx={ctx}
                    path={["base_attributes", a, "growth"]}
                  />
                </div>
              ))}
            </div>
            <button
              type="button"
              onClick={() => ctx.set(["base_attributes"], undefined)}
            >
              {t("gdFormRemoveAttributes")}
            </button>
          </>
        ) : (
          <button
            type="button"
            onClick={() =>
              ctx.set(
                ["base_attributes"],
                Object.fromEntries(
                  attributes.map((a) => [a, { value: 0, growth: 0 }]),
                ),
              )
            }
          >
            {t("gdFormAddAttributes")}
          </button>
        )}
      </Section>
      <Section title={t("gdFormBiography")}>
        <TextInput
          name={t("gdFormBiography")}
          ctx={ctx}
          path={["biography"]}
          optional
          multiline
        />
      </Section>
      <Section title={t("gdFormTalent")}>
        <TextInput
          name={t("gdFormTalentName")}
          ctx={ctx}
          path={["talent", "name"]}
        />
        <OriginalText ctx={ctx} path={["talent", "original_text"]} />
      </Section>
      {list(doc.skills).length > 0 && (
        <Section title={t("gdFormSkills")}>
          {list(doc.skills).map((skill, i) => (
            <div key={i} className="gdf-skill">
              <code>{asText(getAt(skill, ["id"]))}</code>
              <TextInput
                name={t("gdFormSkillName")}
                ctx={ctx}
                path={["skills", i, "name"]}
              />
              <OriginalText ctx={ctx} path={["skills", i, "original_text"]} />
            </div>
          ))}
        </Section>
      )}
      <Section title={t("gdFormEffects")}>
        {effectSites(doc, ctx.kind).map((site) => (
          <EffectsEditor key={site.path.join("/")} ctx={ctx} site={site} />
        ))}
      </Section>
    </>
  );
}

// ---- Equipment and Accessory sets.

function StatsEditor({
  ctx,
  path,
  stage,
}: {
  ctx: FormContext;
  path: Path;
  stage: string;
}) {
  const stats = list(getAt(ctx.document, path));
  return (
    <div className="gdf-stats" aria-label={tf("gdFormStats", { stage })}>
      {stats.map((_, s) => (
        <div key={s} className="gdf-row">
          <StatSelect ctx={ctx} path={[...path, s, "stat_id"]} />
          <NumberInput
            name={t("gdFormValue")}
            ctx={ctx}
            path={[...path, s, "value"]}
          />
          <button
            type="button"
            onClick={() => ctx.set([...path, s], undefined)}
          >
            {t("gdFormRemove")}
          </button>
        </div>
      ))}
      <button
        type="button"
        onClick={() =>
          ctx.set([...path, stats.length], {
            stat_id: ctx.vocabulary?.stats[0]?.id ?? "",
            value: 0,
          })
        }
      >
        {t("gdFormAddStat")}
      </button>
    </div>
  );
}

function SetForm({ ctx }: { ctx: FormContext }) {
  const doc = ctx.document;
  const equipment = ctx.kind === "equipment_set_definition";
  const stages = setStages(doc);
  const [selected, setSelected] = useState<number | null>(null);
  const [newStage, setNewStage] = useState("");
  const [copied, setCopied] = useState(false);
  const stage = stages.find((s) => s.variant === selected) ?? stages[0];
  const originalStages = new Set(
    ctx.original ? setStages(ctx.original).map((s) => s.label) : [],
  );
  const originalPieces = new Map(
    list(ctx.original?.pieces).map((p) => [
      asText(getAt(p, ["id"])),
      asText(getAt(p, ["slot"])),
    ]),
  );
  const pieces = list(doc.pieces);
  const base: Path = stage.variant === null ? [] : ["variants", stage.variant];
  const pieceStats = (piece: Json, index: number): Path | null => {
    if (stage.variant === null) return ["pieces", index, "stats"];
    const entries = list(getAt(doc, [...base, "piece_stats"]));
    const at = entries.findIndex(
      (e) => getAt(e, ["piece_id"]) === getAt(piece, ["id"]),
    );
    return at < 0 ? null : [...base, "piece_stats", at, "stats"];
  };
  const addStage = () => {
    const name = newStage.trim();
    if (!name || stages.some((s) => s.label === name)) return;
    const variants = list(doc.variants);
    const variant: JsonObject = {
      stage: name,
      piece_stats: pieces.map((p) => ({
        piece_id: getAt(p, ["id"]) ?? "",
        stats: getAt(p, ["stats"]) ?? [],
      })),
      ...(equipment
        ? { set_bonuses: [] }
        : { pair_bonuses: [], full_set_bonus: null }),
    };
    ctx.set(["variants"], [...variants, variant]);
    setSelected(variants.length);
    setNewStage("");
    setCopied(true);
  };
  const lockedStage = ctx.mode === "EDIT" && originalStages.has(stage.label);
  return (
    <>
      <Section title={t("gdFormIdentity")}>
        <IdField ctx={ctx} path={["id"]} />
        <TextInput name={t("gdFormName")} ctx={ctx} path={["name"]} />
        <TextInput
          name={t("gdFormSourceStage")}
          ctx={ctx}
          path={["progression_stage_of_source"]}
          readOnly={
            ctx.mode === "EDIT" &&
            originalStages.has(asText(doc.progression_stage_of_source))
          }
        />
      </Section>
      <Section title={t("gdFormStage")}>
        <div className="gdf-row">
          <label className="gdf-field">
            {t("gdFormStage")}
            <select
              value={stage.variant === null ? "" : String(stage.variant)}
              onChange={(e) =>
                setSelected(
                  e.target.value === "" ? null : Number(e.target.value),
                )
              }
            >
              {stages.map((s) => (
                <option
                  key={s.variant ?? "source"}
                  value={s.variant === null ? "" : String(s.variant)}
                >
                  {s.label}
                </option>
              ))}
            </select>
          </label>
          <label className="gdf-field">
            {t("gdFormNewStage")}
            <input
              value={newStage}
              onChange={(e) => setNewStage(e.target.value)}
            />
          </label>
          <button type="button" onClick={addStage} disabled={!newStage.trim()}>
            {t("gdFormAddStage")}
          </button>
        </div>
        {lockedStage && (
          <p className="muted gdf-note">{t("gdFormStageLocked")}</p>
        )}
        {copied && <p className="notice">{t("gdFormStageCopied")}</p>}
      </Section>
      <Section title={t("gdFormPieces")}>
        {pieces.map((piece, i) => {
          const id = asText(getAt(piece, ["id"]));
          const existing = ctx.mode === "EDIT" && originalPieces.has(id);
          const statsPath = pieceStats(piece, i);
          return (
            <div key={i} className="gdf-piece" data-testid="draft-piece">
              <div className="gdf-grid">
                <TextInput
                  name={t("gdFormId")}
                  ctx={ctx}
                  path={["pieces", i, "id"]}
                  readOnly={existing}
                />
                <SelectInput
                  name={t("gdFormSlot")}
                  ctx={ctx}
                  path={["pieces", i, "slot"]}
                  options={codes(
                    equipment
                      ? ctx.vocabulary?.equipment_slots
                      : ctx.vocabulary?.accessory_slots,
                  )}
                  readOnly={existing}
                />
                {equipment ? (
                  getAt(piece, ["slot"]) === "WEAPON" && (
                    <SelectInput
                      name={t("gdFormWeaponKind")}
                      ctx={ctx}
                      path={["pieces", i, "weapon_kind"]}
                      options={codes(ctx.vocabulary?.weapon_kinds)}
                    />
                  )
                ) : (
                  <>
                    <TextInput
                      name={t("gdFormPieceName")}
                      ctx={ctx}
                      path={["pieces", i, "name"]}
                    />
                    <SelectInput
                      name={t("gdFormFamily")}
                      ctx={ctx}
                      path={["pieces", i, "attribute_family"]}
                      options={codes(ctx.vocabulary?.attribute_families)}
                    />
                  </>
                )}
              </div>
              <h5>{tf("gdFormStats", { stage: stage.label })}</h5>
              {statsPath ? (
                <StatsEditor ctx={ctx} path={statsPath} stage={stage.label} />
              ) : (
                <>
                  <p className="muted">{t("gdFormNoStatsAtStage")}</p>
                  <button
                    type="button"
                    onClick={() => {
                      const entries = list(
                        getAt(doc, [...base, "piece_stats"]),
                      );
                      ctx.set([...base, "piece_stats", entries.length], {
                        piece_id: id,
                        stats: [],
                      });
                    }}
                  >
                    {t("gdFormAddStatsAtStage")}
                  </button>
                </>
              )}
            </div>
          );
        })}
      </Section>
      {equipment ? (
        <EquipmentBonuses ctx={ctx} base={base} stage={stage.label} />
      ) : (
        <AccessoryBonuses ctx={ctx} base={base} stage={stage.label} />
      )}
    </>
  );
}

function BonusTexts({ ctx, path }: { ctx: FormContext; path: Path }) {
  return (
    <>
      <TextInput
        name={t("gdFormBonusText")}
        ctx={ctx}
        path={[...path, "source_text"]}
        optional
        multiline
      />
      <TextInput
        name={t("gdFormDisplayText")}
        ctx={ctx}
        path={[...path, "display_text"]}
        optional
        multiline
      />
    </>
  );
}

function EquipmentBonuses({
  ctx,
  base,
  stage,
}: {
  ctx: FormContext;
  base: Path;
  stage: string;
}) {
  const bonuses = list(getAt(ctx.document, [...base, "set_bonuses"]));
  const sites = effectSites(
    ctx.document,
    ctx.kind,
    base.length ? (base[1] as number) : null,
  );
  return (
    <Section title={tf("gdFormBonuses", { stage })}>
      {bonuses.map((_, i) => {
        const at = [...base, "set_bonuses", i];
        return (
          <div key={i} className="gdf-bonus" data-testid="draft-bonus">
            <div className="gdf-row">
              <NumberInput
                name={t("gdFormRequiredPieces")}
                ctx={ctx}
                path={[...at, "required_pieces"]}
                integer
              />
              <button type="button" onClick={() => ctx.set(at, undefined)}>
                {t("gdFormRemove")}
              </button>
            </div>
            <BonusTexts ctx={ctx} path={at} />
            {sites[i] && <EffectsEditor ctx={ctx} site={sites[i]} />}
          </div>
        );
      })}
      <button
        type="button"
        onClick={() =>
          ctx.set([...base, "set_bonuses", bonuses.length], {
            required_pieces: 2,
            stage,
            effects: [],
          })
        }
      >
        {t("gdFormAddBonus")}
      </button>
    </Section>
  );
}

function AccessoryBonuses({
  ctx,
  base,
  stage,
}: {
  ctx: FormContext;
  base: Path;
  stage: string;
}) {
  const pairs = list(getAt(ctx.document, [...base, "pair_bonuses"]));
  const fullSet = getAt(ctx.document, [...base, "full_set_bonus"]);
  const sites = effectSites(
    ctx.document,
    ctx.kind,
    base.length ? (base[1] as number) : null,
  );
  const canonical = new Map(ctx.vocabulary?.accessory_pairs ?? []);
  return (
    <>
      <Section title={tf("gdFormPairBonuses", { stage })}>
        {pairs.map((pair, i) => {
          const at = [...base, "pair_bonuses", i];
          const slots = list(getAt(pair, ["required_slots"])).map(asText);
          return (
            <div key={i} className="gdf-bonus" data-testid="draft-bonus">
              <div className="gdf-row">
                <SelectInput
                  name={t("gdFormCategory")}
                  ctx={ctx}
                  path={[...at, "category"]}
                  options={codes(ctx.vocabulary?.attribute_families)}
                  onPick={(family) => {
                    // The pair structure follows the family: its canonical two slots.
                    ctx.set([...at, "category"], family);
                    const pairSlots = canonical.get(family);
                    if (pairSlots)
                      ctx.set([...at, "required_slots"], [...pairSlots]);
                  }}
                />
                <span className="muted">{slots.map(label).join(" + ")}</span>
              </div>
              <BonusTexts ctx={ctx} path={at} />
              {sites[i] && <EffectsEditor ctx={ctx} site={sites[i]} />}
            </div>
          );
        })}
      </Section>
      <Section title={t("gdFormFullSet")}>
        {isObject(fullSet) ? (
          <div className="gdf-bonus">
            <NumberInput
              name={t("gdFormRequiredPieces")}
              ctx={ctx}
              path={[...base, "full_set_bonus", "required_pieces"]}
              integer
            />
            <BonusTexts ctx={ctx} path={[...base, "full_set_bonus"]} />
            {sites[pairs.length] && (
              <EffectsEditor ctx={ctx} site={sites[pairs.length]} />
            )}
            <button
              type="button"
              onClick={() => ctx.set([...base, "full_set_bonus"], null)}
            >
              {t("gdFormRemoveFullSet")}
            </button>
          </div>
        ) : (
          <>
            <p className="muted">{t("gdFormNoFullSet")}</p>
            <button
              type="button"
              onClick={() =>
                ctx.set([...base, "full_set_bonus"], {
                  required_pieces: 8,
                  stage,
                  effects: [],
                })
              }
            >
              {t("gdFormAddFullSet")}
            </button>
          </>
        )}
      </Section>
    </>
  );
}

export function DraftForm({ ctx }: { ctx: FormContext }) {
  return (
    <div className="gdf" aria-label={t("gdPanelFORM" as MessageKey)}>
      {ctx.kind === "ninja_definition" ? (
        <NinjaForm ctx={ctx} />
      ) : (
        <SetForm ctx={ctx} />
      )}
    </div>
  );
}
