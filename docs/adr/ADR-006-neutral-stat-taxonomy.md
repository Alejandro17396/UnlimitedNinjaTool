# ADR-006 — Neutral stat taxonomy

**Decision:** Do not encode FORCE/CHAKRA/AGILITY/POWER as “base” and Physical/Strategy Attack/Defense, Speed and HP as “derived”.

Use neutral kinds (`ATTRIBUTE`, `COMBAT_STAT`, etc.) and explicit `CONTRIBUTES_TO` relationships with unknown formulas.

**Reason:** The game allows direct modification of combat stats as well as indirect contribution through attributes. Calling one side “derived” would encode an implementation assumption we cannot currently verify.
