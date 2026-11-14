use super::*;
use std::collections::BTreeSet;

/// Indices refer only to the two row arrays of the same comparison and Nature policy.
/// The original and layer rows retain each side's terms, witness and signed components.
#[derive(Debug, Serialize)]
pub struct LayerLink {
    pub original_group: usize,
    pub audience: Audience,
    pub layer: &'static str,
    pub beneficiary: Audience,
    pub complete: bool,
    pub cases: Vec<[usize; 2]>,
}

type Predicate = (bool, String);
type Region = BTreeSet<(bool, Predicate)>;

fn region(row: &Row) -> Region {
    [
        (true, &row.context.included),
        (false, &row.context.excluded),
    ]
    .into_iter()
    .flat_map(|(hit, predicates)| {
        predicates
            .iter()
            .map(move |p| (hit, (p.opponent, json!(p.target).to_string())))
    })
    .collect()
}

fn known(row: &Row) -> bool {
    !row.context.proof_limited
        && row.outcome != "UNKNOWN"
        && [&row.a, &row.b]
            .iter()
            .all(|v| !v.unknown && v.value.is_some_and(f64::is_finite))
}

fn same_contributions(original: &Amount, layer: &Amount, members: &BTreeSet<usize>) -> bool {
    original
        .parts
        .iter()
        .copied()
        .eq(layer.parts.iter().copied().filter(|i| members.contains(i)))
        && (original.natures.is_empty()
            || layer.natures.is_empty()
            || original.natures.iter().any(|n| layer.natures.contains(n)))
}

pub(super) fn layer_links(
    groups: &BTreeMap<Key, Entries>,
    stats: &[Row],
    layers: &[Row],
    facts: [&Facts; 2],
) -> Vec<LayerLink> {
    let mut originals = BTreeMap::<(usize, Audience), Vec<usize>>::new();
    for (i, r) in stats.iter().enumerate() {
        if let Some(group) = r.comparison_group {
            originals.entry((group, r.audience)).or_default().push(i);
        }
    }
    let mut by_layer = BTreeMap::<(&str, Audience), Vec<usize>>::new();
    for (i, r) in layers.iter().enumerate() {
        by_layer.entry((&r.stat, r.audience)).or_default().push(i);
    }
    let layer_regions: Vec<_> = layers.iter().map(region).collect();
    let mut links = vec![];
    for (group, (key, entries)) in groups.iter().enumerate() {
        if key.op != Operation::AddPercentPoints {
            continue;
        }
        let Some((basis, _)) = damage_layer(&key.stat, key.enemy, 0.) else {
            continue;
        };
        // The nominal projection pools policy groups. Keep separately qualified
        // originals if their distinct policies apply to this same recipient.
        let members = entries
            .each_ref()
            .map(|es| es.iter().map(|e| e.index).collect::<BTreeSet<_>>());
        for audience in [Audience::Own, Audience::Allies, Audience::Enemies] {
            let Some(ids) = originals.get(&(group, audience)) else {
                continue;
            };
            let partitions: BTreeMap<_, _> = ids.iter().map(|&i| (region(&stats[i]), i)).collect();
            let dimensions: BTreeSet<_> = partitions
                .keys()
                .flat_map(|r| r.iter().map(|(_, p)| p))
                .collect();
            for beneficiary in [Audience::Own, Audience::Allies] {
                if audience != Audience::Enemies && audience != beneficiary {
                    continue;
                }
                let Some(children) = by_layer.get(&(basis, beneficiary)) else {
                    continue;
                };
                let separate_policies = groups.keys().enumerate().any(|(other, k)| {
                    k.stat == key.stat
                        && k.op == key.op
                        && k.enemy == key.enemy
                        && k.policy != key.policy
                        && originals.contains_key(&(other, audience))
                });
                let mut complete = !separate_policies
                    && partitions.len() == ids.len()
                    && ids.iter().all(|&i| known(&stats[i]));
                let mut cases = vec![];
                let mut seen = BTreeSet::new();
                for &j in children {
                    let row = &layers[j];
                    let context = &layer_regions[j];
                    // A layer can refine a statistical partition with extra ally/enemy
                    // predicates. Match the original partition, including its negations.
                    let projected = context
                        .iter()
                        .filter(|(_, p)| dimensions.contains(p))
                        .cloned()
                        .collect();
                    let Some(&i) = partitions.get(&projected) else {
                        complete = false;
                        continue;
                    };
                    cases.push([i, j]);
                    seen.insert(i);
                    let original = &stats[i];
                    complete &= known(row)
                        && same_contributions(&original.a, &row.a, &members[0])
                        && same_contributions(&original.b, &row.b, &members[1]);
                    // An opponent captured for a more constrained layer can prune whole
                    // regions that the original statistic did not restrict.
                    if facts.iter().any(|f| f.opponent.is_some())
                        && context.iter().any(|(_, p)| p.0 && !dimensions.contains(p))
                    {
                        complete = false;
                    }
                }
                links.push(LayerLink {
                    original_group: group,
                    audience,
                    layer: basis,
                    beneficiary,
                    complete: complete && seen.len() == ids.len(),
                    cases,
                });
            }
        }
    }
    links
}
