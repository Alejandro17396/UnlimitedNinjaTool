import type { HitReport, HitResult } from "./hitApi";

type Battle = NonNullable<HitReport["battle"]>;
export type Amount = [number, number] | null;
export type AidMember = { id: number; key: string; name: string; hp: number | null; rate: number | null };
export type AidTransfer = { name: string; damage: Amount };
export type AidResult = {
  damage: Amount;
  critical: Amount;
  sent?: AidTransfer;
  received: AidTransfer[];
};

// Choose the outcome of the original direct hit before distributing any shares.
export function withCriticalOutcome(hit: HitResult, selected: boolean): HitResult {
  const c = hit.critical;
  if (!selected || !c || c.chance === 0 || (c.damage == null && !c.damage_cases)) return hit;
  return {
    ...hit,
    damage: c.damage,
    damage_cases: c.damage_cases,
    before_shield: c.before_shield,
    before_shield_cases: c.before_shield_cases,
    hp_after: hit.hp_before == null || c.damage == null ? null : Math.max(0, hit.hp_before - c.damage),
  };
}

/** Every assist on a single hit uses the same pre-impact absolute HP snapshot. */
export function highestHpCandidates(team: AidMember[]) {
  const maximum = Math.max(0, ...team.map(m => m.hp ?? 0));
  return team.filter(m => m.hp === null || (m.hp > 0 && m.hp === maximum));
}

type Term = { member: AidMember; hit: HitResult; fraction: number };
function total(terms: Term[], auras: Battle["auras"], criticalTarget?: number): Amount {
  let low = 0, high = 0;
  const alternatives = new Map<Battle["auras"][number], Map<string, number>>();
  for (const {member, hit, fraction} of terms) {
    const result = criticalTarget === member.id ? hit.critical : hit;
    if (!result) return null;
    const cases = result.damage_cases;
    if (!cases) {
      if (result.damage == null) return null;
      low += result.damage * fraction;
      high += result.damage * fraction;
      continue;
    }
    // Both amounts refer to one ranked aura. At most one of its candidates receives it.
    const aura = auras.find(a => !a.recipient && a.candidates.includes(member.key));
    if (aura) {
      low += cases[0] * fraction;
      high += cases[0] * fraction;
      const deltas = alternatives.get(aura) ?? new Map<string, number>();
      deltas.set(member.key, (deltas.get(member.key) ?? 0) + (cases[1] - cases[0]) * fraction);
      alternatives.set(aura, deltas);
    } else {
      low += Math.min(...cases) * fraction;
      high += Math.max(...cases) * fraction;
    }
  }
  for (const [aura, deltas] of alternatives) {
    const values = aura.candidates.map(key => deltas.get(key) ?? 0);
    low += Math.min(...values);
    high += Math.max(...values);
  }
  return [low, high];
}

export function distributeAid(
  hits: HitResult[], team: AidMember[], helper: AidMember | undefined,
  selected: ReadonlySet<number>, battle: Pick<Battle, "aid" | "auras">,
) {
  const result = new Map<number, AidResult>();
  if (!helper) return result;
  const incoming: Term[] = [];
  for (const hit of hits) {
    const member = team.find(m => m.id === hit.id);
    if (!member || member.hp === 0 || member.rate === 0 ||
        !((member.rate ?? 0) >= 100 || selected.has(member.id))) continue;
    const own = [{member, hit, fraction: battle.aid.target_share}];
    const share = {member, hit, fraction: battle.aid.helper_share};
    incoming.push(share);
    result.set(member.id, {
      damage: total(own, battle.auras), critical: total(own, battle.auras, member.id),
      sent: {name: helper.name, damage: total([share], battle.auras)}, received: [],
    });
  }
  if (incoming.length) {
    const own = hits.find(h => h.id === helper.id);
    const selfAid = result.get(helper.id)?.sent;
    const directShare = selfAid ? battle.aid.target_share : 1;
    const terms = own ? [...incoming, {member: helper, hit: own, fraction: directShare}] : incoming;
    result.set(helper.id, {
      damage: total(terms, battle.auras), critical: own ? total(terms, battle.auras, helper.id) : null,
      sent: selfAid,
      received: incoming.map(t => ({name: t.member.name, damage: total([t], battle.auras)})),
    });
  }
  return result;
}

export function formatAmount(amount: Amount, format: (n: number) => string, unknown: string) {
  return amount ? [...new Set(amount.map(format))].join(" / ") : unknown;
}
