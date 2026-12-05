import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { t, useLocale } from "./i18n";
import { displayLabel } from "./i18n/presentation";
import { Media } from "./Media";
import { BonusText, DetailsPopover } from "./ItemDetailsPopover";
import { LoadoutPreview } from "./PiecePreview";
import { CompareButton } from "./Comparison";
import { NameDialog, ConfirmDialog } from "./SavedDialogs";
import { SortValues } from "./SortOrder";
import { useEvaluation } from "./useEvaluation";
import {
  equipmentBuilderApi,
  accessoryBuilderApi,
  savedEquipmentApi,
  savedAccessoryApi,
  errorMessage,
  type BuildCommon,
  type GeneratedCombination,
  type AccessoryGeneratedCombination,
  type GeneratedLoadout,
  type AccessoryGeneratedLoadout,
} from "./api";
import "./generatorWorkbench.css";

type Combo = GeneratedCombination | AccessoryGeneratedCombination;
type Variant = GeneratedLoadout | AccessoryGeneratedLoadout;
type Page = { variants: Variant[]; total: number; complete: boolean };
export interface BrowserState {
  selected: Record<number, string>;
  profiles: Record<string, number>;
  variants: Record<string, number>;
  windows: Record<string, Page>;
}
export const emptyBrowserState = (): BrowserState => ({
  selected: {},
  profiles: {},
  variants: {},
  windows: {},
});
export interface BrowserControls {
  ui: BrowserState;
  setUi: (change: (state: BrowserState) => BrowserState) => void;
}
type BrowserProps = BrowserControls & {
  items: Combo[];
  first: number;
  pager: ReactNode;
  load: (
    index: number,
    profile: number,
    page: number,
    limit: number,
  ) => Promise<Page>;
  onUse: (variant: Variant) => void;
  needsConfirm: (variant: Variant) => boolean;
};
const isAccessory = (v: Variant): v is AccessoryGeneratedLoadout =>
  "full_set" in v;
const stageName = (s: string) => displayLabel(s);
function groups(c: Combo) {
  const result = new Map<
    string,
    { name: string; id: string; count: number; image?: string | null }
  >();
  const slots = c.profiles[0]?.representative.slots ?? [];
  for (const s of c.sets) {
    const old = result.get(s.set_id);
    const count = "pieces" in s ? s.pieces : s.slots.length;

    if (old) old.count += count;
    else
      result.set(s.set_id, {
        name: s.set_name,
        id: s.set_id,
        count,
        image: slots.find((p) => p.set_id === s.set_id)?.asset_id,
      });
  }
  return [...result.values()];
}
function CombinationImages({ combo }: { combo: Combo }) {
  if ("single_set" in combo) {
    const pieces = combo.profiles[0]?.representative.slots ?? [];
    return (
      <span className="gx-groups gx-four-pairs">
        {(["FORCE", "CHAKRA", "AGILITY", "POWER"] as const).map((family) => {
          const pair = combo.sets.find((p) => p.family === family);
          if (!pair) return <span key={family} />;
          const piece = pieces.find(
            (p) => p.pair_family === family && p.set_id === pair.set_id,
          );
          return (
            <span className="gx-pair-label" key={family} data-family={family}>
              <Media
                id={piece?.asset_id}
                name={pair.set_name + " · " + displayLabel(pair.family_label)}
                className="gx-set-img"
              />
              <span>
                <em className="gx-family">{displayLabel(pair.family_label)}</em>
                {pair.set_name} <b>×{pair.slots.length}</b>
              </span>
            </span>
          );
        })}
      </span>
    );
  }
  return (
    <span className="gx-groups">
      {groups(combo).map((g) => (
        <span key={g.id}>
          <Media id={g.image} name={g.name} className="gx-set-img" />
          <span>
            {g.name} <b>×{g.count}</b>
          </span>
        </span>
      ))}
    </span>
  );
}
function Stepper({
  label,
  n,
  total,
  complete,
  onChange,
}: {
  label: string;
  n: number;
  total: number;
  complete: boolean;
  onChange: (n: number) => void;
}) {
  return (
    <div className="gx-step">
      <span>{label}</span>
      <button
        aria-label={label + " −"}
        disabled={n <= 1}
        onClick={() => onChange(n - 1)}
      >
        ‹
      </button>
      <b>
        {n.toLocaleString()} / {total.toLocaleString()}
        {complete ? "" : "+"}
      </b>
      <button
        aria-label={label + " +"}
        disabled={n >= total}
        onClick={() => onChange(n + 1)}
      >
        ›
      </button>
    </div>
  );
}
export function GeneratorBrowser({
  items,
  first,
  pager,
  load,
  onUse,
  needsConfirm,
  ui,
  setUi,
}: BrowserProps) {
  const es = useLocale() === "es";
  const id = ui.selected[first];
  const choose = (id: string) =>
    setUi((s) => ({ ...s, selected: { ...s.selected, [first]: id } }));
  const index = Math.max(
      0,
      items.findIndex((i) => i.id === id),
    ),
    combo = items[index];
  if (!combo) return null;
  return (
    <div className="gx-board">
      <section className="gx-index">
        <header>
          <h2>{es ? "Combinaciones" : "Combinations"}</h2>
          <small>
            {first}–{first + items.length - 1}
          </small>
        </header>
        <ol className="gx-list" start={first}>
          {items.map((c, i) => (
            <li
              key={c.id}
              aria-label={(es ? "Combinación " : "Combination ") + (first + i)}
            >
              <button aria-pressed={i === index} onClick={() => choose(c.id)}>
                <CombinationImages combo={c} />
                <small>
                  {c.profile_count.toLocaleString()}
                  {c.complete ? "" : "+"}{" "}
                  {c.profile_count === 1
                    ? es
                      ? "perfil"
                      : "profile"
                    : es
                      ? "perfiles"
                      : "profiles"}{" "}
                  · {c.variant_count.toLocaleString()}
                  {c.complete ? "" : "+"}{" "}
                  {c.variant_count === 1
                    ? es
                      ? "variante"
                      : "variant"
                    : es
                      ? "variantes"
                      : "variants"}
                </small>
              </button>
            </li>
          ))}
        </ol>
        {pager}
      </section>
      <Inspector
        key={combo.id}
        {...{ combo, index, load, onUse, needsConfirm, ui, setUi }}
      />
    </div>
  );
}
function Inspector({
  combo,
  index,
  load,
  onUse,
  needsConfirm,
  ui,
  setUi,
}: Omit<BrowserProps, "items" | "first" | "pager"> & {
  combo: Combo;
  index: number;
}) {
  const es = useLocale() === "es";
  const pos = Math.min(
      ui.profiles[combo.id] ?? 0,
      Math.max(0, combo.profiles.length - 1),
    ),
    profile = combo.profiles[pos];
  const id = JSON.stringify([combo.id, profile?.id]);
  const n = ui.variants[id] ?? 1;
  const limit = "single_set" in combo ? 6 : 4,
    page = Math.ceil(n / limit);
  const key = JSON.stringify([id, page]);
  const single = profile?.variants.complete && profile.variants.count === 1;
  const cached = ui.windows[key];
  const request = useMemo(
    () => ({ index, pos, page, limit, key }),
    [index, pos, page, limit, key],
  );
  const data = useEvaluation(
    profile && !single && !cached ? request : undefined,
    (r) => load(r.index, r.pos, r.page, r.limit),
  );
  const loaded = cached ?? (!data.pending ? data.result : undefined);
  useEffect(() => {
    if (!cached && !single && loaded)
      setUi((s) => ({ ...s, windows: { ...s.windows, [key]: loaded } }));
  }, [cached, single, loaded, key, setUi]);
  const total = single ? 1 : (loaded?.total ?? profile?.variants.count ?? 0);
  useEffect(() => {
    if (loaded && n > Math.max(1, total))
      setUi((s) => ({
        ...s,
        variants: { ...s.variants, [id]: Math.max(1, total) },
      }));
  }, [loaded, n, total, id, setUi]);
  const variant = single
    ? profile.representative
    : loaded?.variants[(n - 1) % limit];
  function selectProfile(number: number) {
    setUi((s) => ({
      ...s,
      profiles: { ...s.profiles, [combo.id]: number - 1 },
    }));
  }
  function selectVariant(number: number) {
    setUi((s) => ({ ...s, variants: { ...s.variants, [id]: number } }));
  }
  return (
    <section className="gx-inspect">
      <header>
        <h2>
          {groups(combo)
            .map((g) => g.name + " ×" + g.count)
            .join(" · ")}
        </h2>
      </header>
      {profile && (
        <div className="gx-steppers">
          <Stepper
            label={es ? "Perfil de bonos" : "Bonus profile"}
            n={pos + 1}
            total={combo.profiles.length}
            complete={combo.complete}
            onChange={selectProfile}
          />
          <Stepper
            label={es ? "Variante de piezas" : "Piece variant"}
            n={n}
            total={total}
            complete={loaded?.complete ?? profile.variants.complete}
            onChange={selectVariant}
          />
        </div>
      )}
      {data.error && (
        <p role="alert">
          {data.error} <button onClick={data.retry}>{t("retry")}</button>
        </p>
      )}
      {variant ? (
        <VariantView
          tradeoffs={profile.variants.has_tradeoffs}
          variant={variant}
          n={n}
          onUse={onUse}
          needsConfirm={needsConfirm}
        />
      ) : (
        <p role="status">{t("egVariantsLoading")}</p>
      )}
    </section>
  );
}
function VariantView({
  variant: v,
  tradeoffs,
  n,
  onUse,
  needsConfirm,
}: {
  variant: Variant;
  tradeoffs: boolean;
  n: number;
  onUse: (v: Variant) => void;
  needsConfirm: (v: Variant) => boolean;
}) {
  const es = useLocale() === "es",
    ac = isAccessory(v);
  const ev = useEvaluation(v, async (v): Promise<BuildCommon> =>
    isAccessory(v)
      ? accessoryBuilderApi.evaluate(v.loadout)
      : equipmentBuilderApi.evaluate(v.loadout),
  );
  const result = ev.pending ? undefined : ev.result;
  const [tab, setTab] = useState("stats"),
    [dialog, setDialog] = useState<"save" | "use">(),
    [busy, setBusy] = useState(false),
    [error, setError] = useState(""),
    [notice, setNotice] = useState("");
  const restore = useRef<HTMLElement | null>(null);
  useEffect(() => {
    setNotice("");
    setDialog(undefined);
    setError("");
  }, [v.key]);
  const bonuses = ac
    ? v.bonuses.map((b) => ({
        title: [
          b.set_name,
          b.kind === "FULL_SET" ? "8" : displayLabel(b.category ?? ""),
          stageName(b.stage),
        ].join(" · "),
        text: b.text,
      }))
    : v.bonuses.map((b) => ({
        title: [b.set_name, "×" + b.threshold, stageName(b.text.stage)].join(
          " · ",
        ),
        text: b.text,
      }));
  const tile = (p: Variant["slots"][number]) => {
    const title = p.set_name + " · " + displayLabel(p.name);
    return (
      <div key={p.slot} className="gx-tile">
        <DetailsPopover
          label={title}
          className="gx-trigger"
          panelClassName="builder-preview"
          panelSize={{ width: 440, height: 480 }}
          content={
            <LoadoutPreview
              preview={
                v.previews.find((s) => s.slot === p.slot) ??
                result?.previews.find((s) => s.slot === p.slot)
              }
              current={{ piece_id: p.piece_id, stage: p.stage, title }}
            />
          }
        >
          <Media id={p.asset_id} name={title} className="gx-piece-img" />
        </DetailsPopover>
        <span>
          <b>{displayLabel(p.slot[0] + p.slot.slice(1).toLowerCase())}</b>
          <small>{p.set_name}</small>
          <em className="gx-stage" data-stage={p.stage}>
            {stageName(p.stage)}
          </em>
        </span>
      </div>
    );
  };
  return (
    <>
      {ac ? (
        <div className="gx-pairs">
          {v.pairs.map((p) => (
            <div key={p.family}>
              <h3>
                {displayLabel(p.category ?? p.family ?? "")}{" "}
                <span>
                  {p.active ? stageName(p.stage_label ?? p.stage ?? "") : "—"}
                </span>
              </h3>
              <div>
                {v.slots.filter((s) => s.pair_family === p.family).map(tile)}
              </div>
            </div>
          ))}
        </div>
      ) : (
        <div className="gx-gear">{v.slots.map(tile)}</div>
      )}
      <div className="gx-bonuses">
        {bonuses.map((b) => (
          <span key={b.title}>{b.title}</span>
        ))}
      </div>
      <div className="gx-criteria">
        {v.criteria.map((c, i) => (
          <div key={i} className={c.matched ? "matched" : ""}>
            <span>
              {c.matched ? "✓ " : ""}
              {displayLabel(c.stat_label)}
            </span>
            <strong>{c.calculated_text ?? t("egNoContribution")}</strong>
            <small>
              {c.comparator_symbol} {c.required_text}
            </small>
          </div>
        ))}
      </div>
      <div className="gx-tabs">
        {[
          ["stats", es ? "Todas las estadísticas" : "All stats"],
          ["bonuses", es ? "Bonos y efectos" : "Bonuses and effects"],
          ["criteria", es ? "Origen de los criterios" : "Criterion sources"],
        ].map(([id, name]) => (
          <button key={id} aria-pressed={tab === id} onClick={() => setTab(id)}>
            {name}
          </button>
        ))}
      </div>
      <div className="gx-readout" aria-busy={ev.pending}>
        {tab === "stats" &&
          (result ? (
            <div className="gx-metrics">
              {result.summary.map((r, i) => (
                <div key={i}>
                  <span>{displayLabel(r.stat)}</span>
                  <strong>{r.value}</strong>
                </div>
              ))}
            </div>
          ) : (
            <p>
              {ev.error ?? t("ebEvaluating")}{" "}
              {ev.error && <button onClick={ev.retry}>{t("retry")}</button>}
            </p>
          ))}
        {tab === "bonuses" && (
          <>
            {tradeoffs && <p>{t("egTradeoffs")}</p>}
            {bonuses.map((b) => (
              <details key={b.title}>
                <summary>{b.title}</summary>
                <BonusText bonus={b.text} />
              </details>
            ))}
            {result?.conditional_effects.map((e) => (
              <details key={e.id}>
                <summary>
                  {e.source} · {displayLabel(e.timing)}
                </summary>
                <p>{e.reason}</p>
              </details>
            ))}
            {!bonuses.length && !result?.conditional_effects.length && (
              <p>{t("ebBonusEmpty")}</p>
            )}
          </>
        )}
        {tab === "criteria" && (
          <>
            {v.criteria.map((c, i) => (
              <div key={i}>
                <b>
                  {displayLabel(c.stat_label)} · {c.calculated_text}
                </b>
                {c.contributions.map((p, j) => (
                  <p key={j}>
                    {displayLabel(p.label)} · {stageName(p.stage_label)} ·{" "}
                    {p.value}
                  </p>
                ))}
              </div>
            ))}
          </>
        )}
      </div>
      <SortValues values={v.sort_values} />
      <div className="gx-actions">
        <CompareButton
          recipe={
            isAccessory(v)
              ? { type: "ACCESSORY_BUILD", loadout: v.loadout }
              : { type: "EQUIPMENT_BUILD", loadout: v.loadout }
          }
          origin="GENERATOR"
          name={v.slots[0]?.set_name + " · " + n}
        />
        <button
          onClick={(e) => {
            restore.current = e.currentTarget;
            if (needsConfirm(v)) setDialog("use");
            else onUse(v);
          }}
        >
          {t(ac ? "agOpen" : "egOpen")}
        </button>
        <button
          onClick={(e) => {
            restore.current = e.currentTarget;
            setDialog("save");
          }}
        >
          {t(ac ? "agSaveAs" : "egSaveAs")}
        </button>
      </div>
      {notice && <small role="status">{notice}</small>}
      {dialog === "use" && (
        <ConfirmDialog
          title={t(ac ? "agReplaceTitle" : "egReplaceTitle")}
          body={t(ac ? "agReplaceBody" : "egReplaceBody")}
          confirm={t("egReplace")}
          busy={false}
          error=""
          restore={restore}
          onCancel={() => setDialog(undefined)}
          onConfirm={() => onUse(v)}
        />
      )}
      {dialog === "save" && (
        <NameDialog
          title={t(ac ? "agSaveAs" : "egSaveAs")}
          initial=""
          confirm={t("svSave")}
          busy={busy}
          error={error}
          restore={restore}
          onCancel={() => setDialog(undefined)}
          onSubmit={async (name) => {
            setBusy(true);
            try {
              if (isAccessory(v))
                await savedAccessoryApi.create(name, v.loadout);
              else await savedEquipmentApi.create(name, v.loadout);
              setNotice((es ? "Guardado · " : "Saved · ") + name);
              setDialog(undefined);
            } catch (e) {
              setError(errorMessage(e));
            } finally {
              setBusy(false);
            }
          }}
        />
      )}
    </>
  );
}
