//! Accessory side of Saved Loadouts: slot resolution and one summary line per canonical pair.
use crate::{
    catalogue::*, equipment_build::enum_text, presentation, preview::origin_stage,
    preview::stage_label, saved_loadouts::*,
};
use domain::*;
use engine::accessory_build::{
    BonusState, PairStatus, check_accessory_selection, evaluate_accessory_build,
};

impl SavedKind for ManualAccessoryLoadout {
    fn describe(&self, snapshot: &CatalogueSnapshot) -> Described {
        let definitions: Vec<&AccessorySetDefinition> = snapshot
            .contents
            .iter()
            .filter_map(|c| match c {
                Content::AccessorySetDefinition(d) => Some(d),
                _ => None,
            })
            .collect();
        let mut slots = vec![];
        let mut valid = true;
        for (slot, selection) in self.slots() {
            let code = enum_text(&slot);
            let slot_label = presentation::label(&code);
            let Some(s) = selection else {
                slots.push(SlotDto {
                    slot: code,
                    slot_label,
                    selection: None,
                    issue: None,
                });
                continue;
            };
            let set = definitions.iter().find(|d| d.id == s.set_id);
            let resolved = SelectionDto {
                set_id: s.set_id.0.clone(),
                set_name: set.map(|d| d.name.clone()),
                piece_id: s.piece_id.0.clone(),
                asset_id: asset_for(snapshot, &s.piece_id.0, AssetRole::ItemImage),
                // Named whenever the catalogue still knows the piece, even if its stage is gone.
                piece_name: set
                    .and_then(|d| d.pieces.iter().find(|p| p.id == s.piece_id))
                    .map(|p| p.name.clone()),
                stage: s.stage.0.clone(),
                stage_label: stage_label(&s.stage),
            };
            let issue = match check_accessory_selection(slot, s, &definitions) {
                Ok(_) => None,
                Err(issue) => {
                    valid = false;
                    Some(issue_dto(issue, &slot_label, &resolved))
                }
            };
            slots.push(SlotDto {
                slot: code,
                slot_label,
                selection: Some(resolved),
                issue,
            });
        }
        // The pair rules belong to the engine: the summary only reads the composition it reports
        // and never says a bonus is active. A loadout with issues has no meaningful summary.
        let summary = if valid {
            evaluate_accessory_build(self, &definitions, &snapshot.stats)
                .map(|built| {
                    built
                        .pairs
                        .iter()
                        .map(|pair| pair_line(pair, &definitions))
                        .collect()
                })
                .unwrap_or_default()
        } else {
            vec![]
        };
        Described { slots, summary }
    }
}

fn pair_line(pair: &PairStatus, definitions: &[&AccessorySetDefinition]) -> SummaryLineDto {
    let name = |id: &ContentId| {
        definitions
            .iter()
            .find(|d| d.id == *id)
            .map(|d| d.name.clone())
            .unwrap_or_else(|| id.0.clone())
    };
    let piece = |p: &engine::accessory_build::StatusPiece| {
        format!("{} {}", name(&p.set_id), origin_stage(&p.stage))
    };
    let label = Some(enum_text(&pair.category));
    match (&pair.state, pair.pieces.as_slice()) {
        (_, []) => SummaryLineDto {
            label,
            text: "Empty".into(),
            detail: None,
            state: "EMPTY",
        },
        (BonusState::MissingPieces { .. }, [only]) => SummaryLineDto {
            label,
            text: piece(only),
            detail: Some(format!(
                "{} only",
                presentation::label(&enum_text(&only.slot))
            )),
            state: "INCOMPLETE",
        },
        (BonusState::DifferentSets { .. }, [a, b]) => SummaryLineDto {
            label,
            text: format!("{} + {}", piece(a), piece(b)),
            detail: Some("Different sets: no pair bonus".into()),
            state: "MIXED_SETS",
        },
        (_, [a, b]) => SummaryLineDto {
            label,
            text: if a.stage == b.stage {
                piece(a)
            } else {
                format!(
                    "{} {} / {}",
                    name(&a.set_id),
                    origin_stage(&a.stage),
                    origin_stage(&b.stage)
                )
            },
            detail: None,
            state: "SAME_SET",
        },
        (_, pieces) => SummaryLineDto {
            label,
            text: pieces.iter().map(piece).collect::<Vec<_>>().join(" + "),
            detail: None,
            state: "INCOMPLETE",
        },
    }
}
