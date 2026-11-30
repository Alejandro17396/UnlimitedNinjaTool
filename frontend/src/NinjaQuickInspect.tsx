import { useMemo } from "react";
import { api, ninjaBuilderApi } from "./api";
import type { FormationVisualMember } from "./comparisonApi";
import { DetailsPopover } from "./ItemDetailsPopover";
import { Media } from "./Media";
import { ProseSections } from "./PlayerDetail";
import { useEvaluation } from "./useEvaluation";
import { t } from "./i18n";

function Text({ member }: { member: FormationVisualMember }) {
  const detail = useEvaluation(member.character_id, (id) =>
    api.detail("Ninjas", id),
  );
  const key = useMemo(
    () => ({ id: member.character_id, stage: member.profile.awakening_stage }),
    [member.character_id, member.profile.awakening_stage],
  );
  const resolved = useEvaluation(key, (k) =>
    ninjaBuilderApi.resolved(k.id, k.stage),
  );
  return (
    <>
      <h3>{member.name}</h3>
      <p>
        {t("fcCapturedAwakening")}: {member.profile.awakening_stage}
      </p>
      {detail.error && (
        <p role="alert">
          {detail.error} <button onClick={detail.retry}>{t("retry")}</button>
        </p>
      )}
      {!detail.result && !detail.error && (
        <p role="status">{t("loadingDetail")}</p>
      )}
      {resolved.error && (
        <p role="alert">
          {resolved.error}{" "}
          <button onClick={resolved.retry}>{t("retry")}</button>
        </p>
      )}
      {resolved.result && (
        <details>
          <summary>{t("fcActiveTalentGroups")}</summary>
          {resolved.result.talent.map((g, i) => (
            <p key={i}>{g.label}</p>
          ))}
          {resolved.result.removed_groups.map((g) => (
            <p key={g.group_id}>{g.label}</p>
          ))}
          {!!resolved.result.pending_patches && (
            <p>
              {t("fcPending")}: {resolved.result.pending_patches}
            </p>
          )}
        </details>
      )}
      {detail.result && <ProseSections prose={detail.result.player.prose} />}
    </>
  );
}

/** Uses the same catalogue prose and Rust awakening read model as Ninja Details. Lazy on open. */
export function NinjaQuickInspect({
  member,
  compact = false,
}: {
  member: FormationVisualMember;
  compact?: boolean;
}) {
  return (
    <DetailsPopover
      label={`${t("fcInspectNinja")}: ${member.name}`}
      className="formation-ninja-trigger"
      panelClassName="formation-ninja-inspect"
      hoverDelayMs={250}
      panelSize={{ width: 420, height: 440 }}
      content={<Text member={member} />}
    >
      {compact ? (
        <span aria-hidden="true">ⓘ</span>
      ) : (
        <>
          <Media id={member.asset_id} name={member.name} className="portrait" />
          <b>{member.name}</b>
        </>
      )}
    </DetailsPopover>
  );
}
