//! Compact witnesses for the two independent sides of a matchup. Keep full provenance
//! once in the registry. Only receiver eligibility changes between witnesses.
use super::*;
use std::collections::BTreeMap;

#[derive(Debug, Serialize)]
pub struct Coverage {
    pub recipient_names: BTreeMap<ContentId, String>,
    pub allies: Vec<CoverageGroup>,
    pub enemies: Vec<CoverageGroup>,
}

#[derive(Debug, Serialize)]
pub struct CoverageGroup {
    pub profiles: Vec<PackageQuery>,
    pub a: CoverageTerms,
    pub b: CoverageTerms,
}

#[derive(Debug, Serialize)]
pub struct CoverageTerms {
    pub confirmed: Vec<String>,
    pub pending: Vec<Pending>,
}

#[derive(Debug, Serialize)]
pub struct Pending {
    pub contribution_ref: String,
    pub restrictions: Vec<String>,
}

fn choices<T: Copy>(used: bool, values: &[T]) -> Vec<Option<T>> {
    if used {
        values.iter().copied().map(Some).collect()
    } else {
        vec![None]
    }
}

fn summarize(registry: &[SourceOccurrence], query: &PackageQuery) -> CoverageTerms {
    let profile = query_package(registry, query.clone(), true);
    let mut confirmed: Vec<_> = profile
        .facts
        .numeric
        .iter()
        .flat_map(|r| &r.parts)
        .filter_map(|p| p.source["contribution_ref"].as_str().map(str::to_owned))
        .collect();
    let mut pending = vec![];
    for t in profile.residual_terms {
        // This stat is certified on the enemy itself, never on an allied receiver.
        if t.key.is_some() && t.restrictions.as_slice() == [RAW_ENEMY_POLICY] {
            confirmed.push(t.contribution_ref);
        } else {
            pending.push(Pending {
                contribution_ref: t.contribution_ref,
                restrictions: t.restrictions,
            });
        }
    }
    CoverageTerms { confirmed, pending }
}

fn axis(
    s: &CatalogueSnapshot,
    a: &FormationContext,
    b: &FormationContext,
    enemy: bool,
) -> Vec<CoverageGroup> {
    let side = if enemy { Side::Enemy } else { Side::Ally };
    let registry = |c: &FormationContext| {
        c.source_registry
            .iter()
            .filter(|o| o.effect.target.side == side)
            .cloned()
            .collect::<Vec<_>>()
    };
    let (left, right) = (registry(a), registry(b));
    let targets: Vec<_> = left
        .iter()
        .chain(&right)
        .map(|o| &o.effect.target)
        .collect();
    let natures = choices(targets.iter().any(|t| !t.natures.is_empty()), &NATURES);
    let roles = choices(targets.iter().any(|t| !t.roles.is_empty()), NinjaRole::ALL);
    let genders = choices(targets.iter().any(|t| !t.genders.is_empty()), Gender::ALL);
    let combats = choices(
        !enemy && targets.iter().any(|t| !t.combat_types.is_empty()),
        CombatType::ALL,
    );
    let identities = !enemy
        && targets.iter().any(|t| {
            !t.include_self
                || t.is_main_character.is_some()
                || !t.character_ids.is_empty()
                || !t.character_group_ids.is_empty()
        });
    let mut groups: BTreeMap<Vec<(bool, Vec<String>)>, CoverageGroup> = BTreeMap::new();
    let mut insert = |q: PackageQuery| {
        let signature = left
            .iter()
            .chain(&right)
            .map(|o| receiver_coverage(o, &q, enemy))
            .collect();
        groups
            .entry(signature)
            .or_insert_with(|| CoverageGroup {
                profiles: vec![],
                a: summarize(&left, &q),
                b: summarize(&right, &q),
            })
            .profiles
            .push(q);
    };
    for nature in natures {
        if identities {
            for c in &s.contents {
                if let Content::NinjaDefinition(n) = c {
                    insert(PackageQuery {
                        nature,
                        character_id: Some(n.id.clone()),
                        role: Some(n.role),
                        gender: n.gender,
                        combat_type: n.combat_type,
                        character_group_ids: Some(n.character_group_ids.clone()),
                        opponent: None,
                    });
                }
            }
        } else {
            for &role in &roles {
                for &gender in &genders {
                    for &combat_type in &combats {
                        let q = if enemy {
                            PackageQuery {
                                opponent: Some(OpponentScope {
                                    nature,
                                    role,
                                    gender,
                                }),
                                ..Default::default()
                            }
                        } else {
                            PackageQuery {
                                nature,
                                role,
                                gender,
                                combat_type,
                                ..Default::default()
                            }
                        };
                        insert(q);
                    }
                }
            }
        }
    }
    groups.into_values().collect()
}

pub(super) fn compare_coverage(
    s: &CatalogueSnapshot,
    a: &FormationContext,
    b: &FormationContext,
) -> Coverage {
    let allies = axis(s, a, b, false);
    let named = allies
        .iter()
        .flat_map(|g| &g.profiles)
        .any(|p| p.character_id.is_some());
    let recipient_names = s
        .contents
        .iter()
        .filter(|_| named)
        .filter_map(|c| match c {
            Content::NinjaDefinition(n) => Some((n.id.clone(), n.name.clone())),
            _ => None,
        })
        .collect();
    Coverage {
        recipient_names,
        allies,
        enemies: axis(s, a, b, true),
    }
}
