import { Nature } from "./Nature";
import type { RefObject } from "react";
import {
  FORMATION_POSITIONS,
  type FormationMember,
  type FormationMemberResult,
  type ManualFormation,
} from "./api";
import { t, tf } from "./i18n";
import { mainTalent, mainName } from "./mainBuild";
import { mainPortrait } from "./mainPortraits";
import { Media } from "./Media";

const titleCase = (code: string) =>
  code.charAt(0) + code.slice(1).toLowerCase();

/**
 * `MAIN | MEMBER 1 | MEMBER 2 | MEMBER 3 | MEMBER 4`, always visible. The Main occupies a permanent Assaulter slot. The four positions
 * are order and presentation, never a mechanical position. Selecting a member only changes which
 * one the editor below shows; it evaluates nothing. Everything shown about a member comes from the
 * draft (what was chosen) or from Rust's last answer for THAT member (who it is and whether it
 * needs attention); a member that has no answer yet shows none.
 */
export function FormationStrip({
  formation,
  selected,
  results,
  pending,
  addRef,
  onSelect,
  onAdd,
  onMove,
  onRemove,
}: {
  formation: ManualFormation;
  selected: number | null;
  /** Rust's latest answer per member identity. */
  results: Map<number, FormationMemberResult>;
  /** An answer for a newer configuration is on its way. */
  pending: boolean;
  addRef: RefObject<HTMLButtonElement | null>;
  onSelect: (memberId: number) => void;
  onAdd: () => void;
  onMove: (memberId: number, to: number) => void;
  onRemove: (memberId: number, opener: HTMLElement | null) => void;
}) {
  return (
    <section className="formation-strip" aria-label={t("fbStrip")}>
      <article className="strip-main" aria-label={t("fbMain")}>
        <button
          className="strip-select"
          type="button"
          aria-label={mainName(formation)}
          aria-pressed={selected === 0}
          onClick={() => onSelect(0)}
        >
          <Media
            name={mainName(formation)}
            id={mainPortrait(formation.main?.portrait)}
            className="strip-portrait"
          />
          <b>{mainName(formation)}</b>
          <small>
            {mainTalent(formation.main?.talent)?.name ?? t("battleCenter")}
          </small>
        </button>
      </article>
      <ol className="strip-members">
        {Array.from({ length: FORMATION_POSITIONS }, (_, position) => {
          const member = formation.members[position];
          return member ? (
            <MemberCard
              key={member.member_id}
              member={member}
              position={position}
              selected={member.member_id === selected}
              result={results.get(member.member_id)}
              pending={pending}
              first={position === 0}
              last={position === FORMATION_POSITIONS - 1}
              onSelect={() => onSelect(member.member_id)}
              onMove={(to) => onMove(member.member_id, to)}
              onRemove={(opener) => onRemove(member.member_id, opener)}
            />
          ) : (
            <li key={`empty-${position}`} className="strip-slot empty">
              <span className="eyebrow">
                {tf("fbMemberN", { n: position + 1 })}
              </span>
              <button type="button" onClick={onAdd}>
                {t("fbAddSlot")}
              </button>
            </li>
          );
        })}
      </ol>
      <button
        ref={addRef}
        type="button"
        className="primary strip-add"
        onClick={onAdd}
      >
        {t("fbAdd")}
      </button>
    </section>
  );
}

function MemberCard({
  member,
  position,
  selected,
  result,
  pending,
  first,
  last,
  onSelect,
  onMove,
  onRemove,
}: {
  member: FormationMember;
  position: number;
  selected: boolean;
  result: FormationMemberResult | undefined;
  pending: boolean;
  first: boolean;
  last: boolean;
  onSelect: () => void;
  onMove: (to: number) => void;
  onRemove: (opener: HTMLElement | null) => void;
}) {
  const { profile } = member.build;
  const ninja = result?.ninja;
  const name = ninja?.name ?? t("fbMemberLoading");
  const nature =
    ninja && ninja.nature.code === profile.nature
      ? ninja.nature.label
      : titleCase(profile.nature);
  const awakening =
    ninja && ninja.awakening.stage === profile.awakening_stage
      ? ninja.awakening.label
      : profile.awakening_stage;
  const needs = result?.status === "NEEDS_ATTENTION";
  const equipped = Object.values(member.build.equipment).filter(Boolean).length;
  const accessories = Object.values(member.build.accessories).filter(
    Boolean,
  ).length;
  return (
    <li
      className={selected ? "strip-slot member selected" : "strip-slot member"}
    >
      <button
        type="button"
        className="strip-select"
        aria-pressed={selected}
        aria-label={tf("fbSelectMember", { n: position + 1, name })}
        onClick={onSelect}
      >
        <Media id={ninja?.portrait_id} name={name} className="strip-portrait" />
        <span className="strip-text">
          <span className="eyebrow">
            {tf("fbMemberN", { n: position + 1 })}
          </span>
          <b className="formation-member-name">
            {name}
            {profile.nature !== "NONE" && <Nature code={profile.nature} />}
          </b>
          <small className="muted">
            {[ninja?.role.label, nature, awakening].filter(Boolean).join(" · ")}
          </small>
          <small>
            {equipped}/6 · {accessories}/8
            {needs && (
              <span className="tag warn">{t("nbStatusAttention")}</span>
            )}
            {pending && <span className="tag">{t("fbMemberEvaluating")}</span>}
          </small>
        </span>
      </button>
      <span className="strip-tools">
        <button
          type="button"
          disabled={first}
          aria-label={tf("fbMoveEarlier", { name })}
          title={t("fbMoveEarlierTip")}
          onClick={() => onMove(position - 1)}
        >
          ◀
        </button>
        <button
          type="button"
          disabled={last}
          aria-label={tf("fbMoveLater", { name })}
          title={t("fbMoveLaterTip")}
          onClick={() => onMove(position + 1)}
        >
          ▶
        </button>
        <button
          type="button"
          aria-label={tf("fbRemoveLabel", { name })}
          onClick={(e) => onRemove(e.currentTarget)}
        >
          ✕
        </button>
      </span>
    </li>
  );
}
