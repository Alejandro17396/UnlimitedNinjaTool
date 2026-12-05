import { useEffect, useRef, useState } from "react";
import { api, errorMessage, type Category, type Detail } from "./api";
import type {
  CandidateEntity,
  CollectionMember,
  StagePolicy,
} from "./collectionsApi";
import { NinjaLibraryOverview } from "./ninja-library/NinjaLibraryOverview";
import { StagePolicySelect } from "./AddToCollection";
import { t, tf } from "./i18n";
import { Media } from "./Media";
import { PopoverProvider } from "./PopoverProvider";
import { BonusReading, stageName } from "./set-library/SetReader";

export function CollectionPreviewIcon({
  id,
  name,
  inspect,
  selected,
  ninja,
}: {
  id?: string | null;
  name: string;
  inspect: () => void;
  selected: boolean;
  ninja: boolean;
}) {
  return (
    <button
      className="collection-set-icon"
      type="button"
      aria-label={tf(ninja ? "coInspectNinja" : "coInspectSet", { name })}
      aria-pressed={selected}
      onPointerEnter={(e) => {
        if (e.pointerType === "mouse") inspect();
      }}
      onFocus={inspect}
      onClick={inspect}
    >
      <Media id={id} name={name} className="avatar" />
    </button>
  );
}

export function CollectionPreview({
  category,
  entity,
  member,
  busy,
  onPolicy,
}: {
  category: Category;
  entity?: CandidateEntity;
  member?: CollectionMember;
  busy: boolean;
  onPolicy: (policy: StagePolicy) => void;
}) {
  const cache = useRef(new Map<string, Promise<Detail>>());
  const [detail, setDetail] = useState<Detail>();
  const [failure, setFailure] = useState<{ id: string; message: string }>();
  const [attempt, retry] = useState(0);
  const id = entity?.content_id;
  const ninja = category === "Ninjas";
  const title = t(ninja ? "coNinjaProfile" : "coSetBonuses");
  useEffect(() => {
    if (!id) return;
    let active = true;
    setFailure(undefined);
    let request = cache.current.get(id);
    if (!request) {
      request = api.detail(category, id);
      cache.current.set(id, request);
    }
    request
      .then((data) => {
        if (active) setDetail(data);
      })
      .catch((e) => {
        if (cache.current.get(id) === request) cache.current.delete(id);
        if (active) setFailure({ id, message: errorMessage(e) });
      });
    return () => {
      active = false;
    };
  }, [category, id, attempt]);
  return (
    <aside
      key={id}
      className={
        ninja
          ? "collection-set-preview ninja-preview"
          : "collection-set-preview set-reader"
      }
      aria-label={title}
    >
      {entity ? (
        <>
          <header>
            <Media
              id={entity.portrait_id}
              name={entity.name}
              className="avatar"
            />
            <div>
              <small>{title}</small>
              <h3>{entity.name}</h3>
            </div>
          </header>
          {detail?.id === id && detail ? (
            ninja ? (
              <PopoverProvider scope={detail.id}>
                <NinjaLibraryOverview detail={detail} />
              </PopoverProvider>
            ) : (
              <PreviewBonuses
                key={id}
                detail={detail}
                preferred={
                  member?.stage_policy?.type === "EXACT_STAGE"
                    ? member.stage_policy.stage
                    : undefined
                }
              />
            )
          ) : failure?.id === id && failure ? (
            <p>
              {failure.message}{" "}
              <button onClick={() => retry((i) => i + 1)}>{t("retry")}</button>
            </p>
          ) : (
            <small>{t("loading")}</small>
          )}
          {!ninja &&
            member &&
            (member.registered_stages.length > 1 ||
              member.stage_policy?.type === "EXACT_STAGE") && (
              <details key={`policy-${id}`} className="collection-set-policy">
                <summary>{t("coGeneratorSettings")}</summary>
                <StagePolicySelect
                  label={tf("coPolicy", { name: entity.name })}
                  stages={member.registered_stages}
                  value={member.stage_policy}
                  disabled={busy}
                  onChange={onPolicy}
                />
              </details>
            )}
        </>
      ) : (
        <p className="muted">
          {t(ninja ? "coSelectNinja" : "coSelectPreview")}
        </p>
      )}
    </aside>
  );
}

function PreviewBonuses({
  detail,
  preferred,
}: {
  detail: Detail;
  preferred?: string;
}) {
  const { player } = detail;
  const [picked, setPicked] = useState(preferred);
  const variant =
    player.variants.find((v) => v.stage === picked) ?? player.variants[0];
  const stage = variant?.stage ?? player.bonuses.find((b) => b.stage)?.stage;
  return (
    <PopoverProvider scope={detail.id + "/" + stage}>
      <div className="collection-preview-stage">
        <small>{t("coBonusPreview")}</small>
        {player.variants.length > 1 ? (
          <div
            className="set-switch"
            role="group"
            aria-label={t("coBonusPreview")}
          >
            {player.variants.map((v) => (
              <button
                key={v.stage}
                aria-pressed={v.stage === stage}
                onClick={() => setPicked(v.stage)}
              >
                {stageName(v.stage)}
              </button>
            ))}
          </div>
        ) : (
          <span>{stage ? stageName(stage) : t("stageNotRecorded")}</span>
        )}
      </div>
      {(variant?.bonuses ?? player.bonuses).map((b, i) => (
        <BonusReading
          key={b.heading + i}
          current={b}
          total={false}
          compare={false}
          only={false}
          showSource={false}
        />
      ))}
    </PopoverProvider>
  );
}
