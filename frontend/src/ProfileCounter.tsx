import { RankInput } from "./RankInput";
import { useEffect, useRef, useState } from "react";
import { useLocale } from "./i18n";
import { errorMessage } from "./api";
import { ninjaGeneratorApi, type ProfilePage } from "./ninjaGeneratorApi";

export function ProfileCounter({
  session,
  family,
  page,
  index,
  next,
  move,
}: {
  session: string;
  family: number;
  page?: ProfilePage;
  index: number;
  next: boolean;
  move: (d: bigint) => void;
}) {
  const es = useLocale() === "es";
  const [known, setKnown] = useState(0),
    [total, setTotal] = useState<string | null>(null),
    [busy, setBusy] = useState(false),
    [issue, setIssue] = useState("");
  const job = useRef(0);
  useEffect(
    () => () => {
      job.current++;
    },
    [],
  );
  const lower = page
    ? page.offset + page.items.length + (page.has_more && !page.issue ? 1 : 0)
    : 0;
  const exact = page?.count.value ?? total,
    floor = Math.max(known, lower);
  useEffect(() => {
    if (page?.count.value != null) setTotal(page.count.value);
    setKnown((prev) => Math.max(prev, lower));
  }, [page, lower]);
  const stop = () => {
    job.current++;
    setBusy(false);
  };
  async function count() {
    const id = ++job.current;
    setBusy(true);
    setIssue("");
    let offset = Math.max(0, floor - 1);
    try {
      while (id === job.current && offset <= 100000) {
        const result = await ninjaGeneratorApi.profiles(
          session,
          family,
          offset,
          25,
        );
        if (id !== job.current) return;
        if (result.count.value !== null) {
          setTotal(result.count.value);
          return;
        }
        setKnown((old) =>
          Math.max(
            old,
            offset +
              result.items.length +
              (result.has_more && !result.issue ? 1 : 0),
          ),
        );
        if (result.issue || !result.items.length || !result.has_more) {
          setIssue(result.issue ?? (es ? "Recuento parcial" : "Partial count"));
          return;
        }
        offset += result.items.length;
      }
      if (id === job.current)
        setIssue(
          es
            ? "Se alcanzó el límite de paginación."
            : "Reached the paging limit.",
        );
    } catch (e) {
      if (id === job.current) setIssue(errorMessage(e));
    } finally {
      if (id === job.current) setBusy(false);
    }
  }
  const name = es ? "Perfil de bonos" : "Bonus profile";
  return (
    <div className="nx-step nx-profile-counter">
      <b>{name}</b>
      <div>
        <button
          aria-label={(es ? "Anterior · " : "Previous · ") + name}
          disabled={!index}
          onClick={() => move(-1n)}
        >
          ‹
        </button>
        <RankInput
          key={index}
          label={name}
          index={BigInt(index)}
          maximum={BigInt(exact ?? floor)}
          exact={exact != null}
          onMove={move}
        />
        <button
          aria-label={(es ? "Siguiente · " : "Next · ") + name}
          disabled={!next}
          onClick={() => move(1n)}
        >
          ›
        </button>
      </div>
      {exact == null && (
        <button className="nx-count-action" onClick={busy ? stop : count}>
          {busy
            ? es
              ? "Parar recuento"
              : "Stop counting"
            : es
              ? "Contar todos"
              : "Count all"}
        </button>
      )}
      {issue && <small role="status">{issue}</small>}
    </div>
  );
}
