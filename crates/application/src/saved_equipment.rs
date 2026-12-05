//! Equipment side of Saved Loadouts: slot resolution and the per-set summary.
use crate::{
    catalogue::*, equipment_build::enum_text, presentation, preview::stage_label, saved_loadouts::*,
};
use domain::*;
use engine::equipment_build::check_equipment_selection;

impl SavedKind for ManualEquipmentLoadout {
    fn describe(&self, snapshot: &CatalogueSnapshot) -> Described {
        let definitions: Vec<&EquipmentSetDefinition> = snapshot
            .contents
            .iter()
            .filter_map(|c| match c {
                Content::EquipmentSetDefinition(d) => Some(d),
                _ => None,
            })
            .collect();
        let mut slots = vec![];
        // Sets in the order of their first slot, with the stages seen in slot order.
        let mut sets: Vec<(String, usize, Vec<String>)> = vec![];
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
                    .map(|p| {
                        presentation::label(
                            &p.weapon_kind
                                .as_ref()
                                .map(enum_text)
                                .unwrap_or_else(|| enum_text(&p.slot)),
                        )
                    }),
                stage: s.stage.0.clone(),
                stage_label: stage_label(&s.stage),
            };
            let issue = match check_equipment_selection(slot, s, &definitions) {
                Ok((d, _)) => {
                    match sets.iter_mut().find(|(name, _, _)| *name == d.name) {
                        Some((_, count, stages)) => {
                            *count += 1;
                            if !stages.contains(&resolved.stage_label) {
                                stages.push(resolved.stage_label.clone());
                            }
                        }
                        None => sets.push((d.name.clone(), 1, vec![resolved.stage_label.clone()])),
                    }
                    None
                }
                Err(issue) => Some(issue_dto(issue, &slot_label, &resolved)),
            };
            slots.push(SlotDto {
                slot: code,
                slot_label,
                selection: Some(resolved),
                issue,
            });
        }
        Described {
            slots,
            summary: sets
                .into_iter()
                .map(|(name, count, stages)| SummaryLineDto {
                    label: None,
                    text: format!("{name} ×{count}"),
                    detail: Some(stages.join(", ")),
                    state: "SET",
                })
                .collect(),
        }
    }
}
