import { describe, expect, it } from "vitest";
import { distributeAid, highestHpCandidates, withCriticalOutcome, type AidMember } from "./combatAid";
import type { HitResult } from "./hitApi";

const member = (id: number, hp: number | null, rate: number | null): AidMember => ({
  id, hp, rate, key: "own-" + id, name: "Ninja " + id,
});
const hit = (id: number, damage: number | null, cases?: [number, number]): HitResult => ({
  id, damage, damage_cases: cases, critical: { damage: damage === null ? null : damage * 1.5 },
} as HitResult);
const battle = { aid: { target_share: .25, helper_share: .25 }, auras: [] };
describe("Aid on a direct hit", () => {
  it("distributes each selected post-shield critical before summing the helper's own hit and transfers", () => {
    const team = [member(0, 1000, 100), member(1, 200, 80), member(2, 300, 100)];
    const raw = [hit(0,100), hit(1,5), hit(2,400)];
    raw[1].critical = {...raw[1].critical!, damage:60, chance:20};
    raw[1].hp_before = 200;
    const outcome = raw.map(h => withCriticalOutcome(h, h.id !== 2));
    expect(outcome[1].hp_after).toBe(140);
    const result = distributeAid(outcome, team, team[0], new Set([1]), battle);
    expect(result.get(1)?.damage).toEqual([15,15]);
    expect(result.get(0)?.damage).toEqual([190,190]); // 75 self + 15 + 100
    expect(result.get(2)?.damage).toEqual([100,100]);
    expect(withCriticalOutcome(raw[1], false).damage).toBe(5);
    expect(withCriticalOutcome({...raw[1],critical:{...raw[1].critical, chance:0}}, true).damage).toBe(5);
  });
  it("uses the critical alternatives when the shielded damage is a range", () => {
    const target = hit(1,null,[120,80]);
    target.critical = {...target.critical!, chance:null, damage_cases:[230,170]};
    const outcome = withCriticalOutcome(target,true);
    expect(outcome.damage_cases).toEqual([230,170]);
    const team = [member(0,200,0),member(1,100,100)];
    expect(distributeAid([outcome],team,team[0],new Set(),battle).get(0)?.damage).toEqual([42.5,57.5]);
  });
  it("uses pre-hit HP for all transfers, even when the helper takes lethal damage", () => {
    const team = [member(0, 40, 100), member(1, 150, 30), member(2, 100, 25), member(3, 80, 0)];
    const hits = [hit(0,400), hit(1,100), hit(2,200), hit(3,400)];
    const [helper] = highestHpCandidates(team);
    const result = distributeAid(hits, team, helper, new Set([2,3]), battle);
    expect(result.get(0)?.damage).toEqual([100,100]);
    expect(result.get(1)?.damage).toEqual([250,250]);
    expect(result.get(1)?.received.map(t => t.damage)).toEqual([[100,100],[50,50]]);
    expect(result.get(2)?.critical).toEqual([75,75]);
    expect(result.has(3)).toBe(false);
    const self = distributeAid(hits, team, helper, new Set([1,2]), battle).get(1)!;
    expect(self.damage).toEqual([200,200]); // own 25 + own redirected 25 + 100 + 50
    expect(self.critical).toEqual([225,225]);
    expect(self.sent?.damage).toEqual([25,25]);
    const changed = team.map(m => m.id === 1 ? {...m,hp:0} : m);
    expect(highestHpCandidates(changed).map(m => m.id)).toEqual([2]);
  });
  it("includes the helper for single-target hits, and distinguishes missing HP from zero", () => {
    const team = [member(0, 80, 100), member(1, null, null), member(2, 0, 100)];
    expect(highestHpCandidates(team)).toEqual(team.slice(0,2));
    const subset = distributeAid([hit(0,400)], team, team[1], new Set(), battle);
    expect(subset.get(1)?.damage).toEqual([100,100]);
    expect(distributeAid([hit(1,null)], team, team[0], new Set([1]), battle).get(0)?.damage).toBeNull();
    expect(highestHpCandidates([member(0,0,50)])).toEqual([]);
  });
  it("preserves mutually exclusive aura outcomes when adding redirected shares", () => {
    const team = [member(0, 100, 80), member(1, 50, 100), member(2, 50, 100)];
    const ranked = {key:"aura", candidates:["own-1","own-2"], recipient:null, automatic:null, source:"test", points:50};
    const result = distributeAid([hit(1,null,[400,200]), hit(2,null,[800,400])],
      team, team[0], new Set(), {...battle, auras:[ranked]});
    expect(result.get(0)?.damage).toEqual([200,250]);
  });
});
