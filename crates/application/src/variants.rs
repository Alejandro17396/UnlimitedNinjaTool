//! Cross-field validation beyond JSON Schema. Missing stages never inherit values.
use crate::AppResult;
use domain::*;
use std::collections::BTreeSet;

fn pieces(
    primary: &Stage,
    known: &[&PieceId],
    variants: Vec<(&Stage, &[PieceStatsVariant])>,
) -> AppResult<()> {
    let count = known.len();
    let known: BTreeSet<_> = known.iter().copied().collect();
    if known.len() != count {
        return Err("duplicate entity ID in set pieces".into());
    }
    let mut stages = BTreeSet::from([primary]);
    for (stage, values) in variants {
        if stage.0 == "UNSPECIFIED" || !stages.insert(stage) {
            return Err("Variant stage must be explicit and unique".into());
        }
        let ids: BTreeSet<_> = values.iter().map(|p| &p.piece_id).collect();
        if ids.len() != values.len() || ids != known {
            return Err("Variant must record every known piece exactly once".into());
        }
        for p in values {
            let stats: BTreeSet<_> = p.stats.iter().map(|s| &s.stat_id).collect();
            if p.stats.is_empty() || stats.len() != p.stats.len() {
                return Err("Variant piece stats must be nonempty and unique".into());
            }
        }
    }
    Ok(())
}
fn bonuses(stage: &Stage, bonuses: &[SetBonus]) -> AppResult<()> {
    let mut thresholds = BTreeSet::new();
    for b in bonuses {
        if &b.stage != stage || !thresholds.insert(b.required_pieces) {
            return Err("Variant bonus must match its stage and have a unique threshold".into());
        }
    }
    Ok(())
}
pub fn validate(content: &Content) -> AppResult<()> {
    match content {
        Content::EquipmentSetDefinition(d) => {
            pieces(
                &d.progression_stage_of_source,
                &d.pieces.iter().map(|p| &p.id).collect::<Vec<_>>(),
                d.variants
                    .iter()
                    .map(|v| (&v.stage, v.piece_stats.as_slice()))
                    .collect(),
            )?;
            for v in &d.variants {
                bonuses(&v.stage, &v.set_bonuses)?;
            }
        }
        Content::AccessorySetDefinition(d) => {
            pieces(
                &d.progression_stage_of_source,
                &d.pieces.iter().map(|p| &p.id).collect::<Vec<_>>(),
                d.variants
                    .iter()
                    .map(|v| (&v.stage, v.piece_stats.as_slice()))
                    .collect(),
            )?;
            for v in &d.variants {
                let mut pairs = BTreeSet::new();
                for b in &v.pair_bonuses {
                    let mut slots = b.required_slots;
                    slots.sort();
                    if b.stage != v.stage
                        || slots[0] == slots[1]
                        || !pairs.insert(slots)
                        || slots.iter().any(|s| {
                            !d.pieces
                                .iter()
                                .any(|p| p.slot == *s && p.attribute_family == b.category)
                        })
                    {
                        return Err("Invalid variant pair stage, category or slots".into());
                    }
                }
                if let Some(b) = &v.full_set_bonus {
                    bonuses(&v.stage, std::slice::from_ref(b))?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}
