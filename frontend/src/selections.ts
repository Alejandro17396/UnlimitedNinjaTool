import type { EquipmentSelection } from "./api";

/** The identity of a recorded piece at a stage; Equipment and Accessory options share it. */
export const selectionOf = (o: EquipmentSelection): EquipmentSelection => ({
  set_id: o.set_id,
  piece_id: o.piece_id,
  stage: o.stage,
});
export const sameSelection = (
  o: EquipmentSelection,
  s: EquipmentSelection | null,
) =>
  !!s &&
  o.set_id === s.set_id &&
  o.piece_id === s.piece_id &&
  o.stage === s.stage;
