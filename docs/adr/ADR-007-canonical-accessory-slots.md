# ADR-007 — Canonical accessory slots

**Decision:** Accessory pieces use the eight named game slots: Headband, Necklace, Pendant, Amulet, Bangle, Bracelet, Gloves and Ring.

Pair bonuses reference the two required slots explicitly. Attribute families remain useful metadata but `FORCE_1/FORCE_2`, etc. are not canonical slot IDs.

**Reason:** The game gives each accessory position a stable identity and set-specific piece name. This improves UI, imports, validation and saved loadouts.
