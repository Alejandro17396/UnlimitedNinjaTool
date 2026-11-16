# Create Unlimited Ninja content with an AI

## Save and use this guide

In Manage Game Data → Updates, click **Save AI guide…** and choose a destination folder,
for example your Desktop. The application creates an `UnlimitedNinja-AI-Guide` folder there
with this guide and its supporting files. You do not need to select a Ninja or set first.
The instructions are saved in English when the interface is in English, and in Spanish
when the interface is in Spanish. JSON identifiers and game content keep their original values.

Give the AI the whole exported folder, especially this document, `content.schema.json`,
`vocabulary.json`, `registry.json` and the example for the type of content you want to create.
It does not need the repository or development tools. Then provide the game's text or readable
screenshots. The exported vocabulary and registry reflect that installation's current catalogue.

## Message you can copy to the AI

> Read the attached guide, schema, vocabulary, registry and examples. I want a JSON file
> to import one definition into Unlimited Ninja's Manage Game Data. First confirm that you
> understand the contract and ask me for the Ninja, Equipment or Accessories content.
> Transcribe the information faithfully. Ask about any uncertain number, stage, target or
> mechanic before producing the final JSON. Do not invent statistics, formulas, statuses
> or effects. Return a valid JSON file without comments or Markdown wrappers. Outside the
> file, list remaining questions and any mechanics preserved as text but not structured.

## What is imported

Each JSON file contains one complete definition: a Ninja (`ninja_definition`), an Equipment set
(`equipment_set_definition`) or an Accessories set (`accessory_set_definition`). Use
`schema_version: "0.4"`. Import JSON creates a draft: nothing is saved until you validate,
preview and apply it. It does not accept a full catalogue, lists of definitions or embedded images.
Import `.uncatalogue` packages from Updates, rather than Import JSON.

The examples are real existing definitions, rather than empty templates. Their values explain
the structure; never use them to fill unknown data for another character or set.
Importing an example without changing its IDs will identify an existing entry.

## Identity and references

- New content: `ninja:custom:<slug>`, `equipment_set:custom:<slug>` or
  `accessory_set:custom:<slug>`. Choose a stable slug without spaces or accents.
- New pieces: `equipment_piece:custom:<set>_<piece>` and
  `accessory_piece:custom:<set>_<piece>`. Every piece needs its own identity.
- Use skill and effect IDs that are unique and consistent within the definition. Update internal
  references when copying examples; do not leave the example character's IDs in new content.
- To correct an existing entry, keep its IDs, including piece and skill IDs. Choose to import
  as an edit in Import JSON, and review the change before applying it.
- An entry's identity is its ID. Its visible name alone does not establish identity.
- `stat_id`, `status_id` and equivalent references must exist in `registry.json` and the exported
  vocabulary. Do not translate identifiers or enum values.

## Interpret the source data

The schema defines required fields, types and accepted values. The examples explain the structure
but do not cover every mechanic. Use `vocabulary.json` for slots, roles, combat types, natures,
triggers, targets, operations and other current options.

Keep the original text in the corresponding example's presentation/evidence fields
(talent, skill, awakenings and bonuses). Do not replace the complete text with an effect list.

In the opening self attribute group of a BASE ninja talent, “HP” listed alongside Force,
Agility or Chakra means Power, regardless of its position in the list. Keep the original
English. Map an explicit group percentage to each listed attribute. When it is missing,
record the group in `talent.unquantified_self_attributes` and omit numeric actions for
that group. Separate self HP bonuses and allied HP bonuses keep their stated values.
If an optional field is unknown, omit it when the schema permits; do not invent zero or `null`.
For unknown required fields, ask before generating the final file.

### Ninjas

See `example-ninja.json`. Include available identity, role, combat, attribute and growth data,
talent, skills and awakenings. The release date is the character's release in the game, rather
than a publication date or the date the JSON was created.
A normal attack and an ability called "Normal Skill" are not automatically the same concept.
Represent awakening improvements as in the example: do not add a total value as if it were
an extra increment. Ask whether a number replaces a previous value or adds to it.

### Equipment

See `example-equipment.json`. One definition groups the set, all available pieces, their stats,
allowed weapons and bonuses by piece count. Do not confuse alternative weapons with the number
of slots in a build. Preserve BASE/R1/R2 stages and values only when documented.
Do not manufacture an intermediate stage.

### Accessories

See `example-accessories.json`. Respect the eight slots, attribute families, specific pairs
and their bonuses. The complete-set bonus may be absent; the example/schema accepts `null`
to express that absence. Do not invent an eight-piece bonus.
Refinement variants must preserve each stage's own values.

### Structured effects and limits

- A percentage contribution uses the contract's operation and unit; for example,
  `ADD_PERCENT_POINTS` with `20` represents 20 percentage points, rather than `0.20`.
- Distinguish Self, All allies and All enemies contributions. Use the exact target without
  assuming that "allies" includes Self when the model separates them.
- A representable permanent effect may use `ALWAYS` and `FULL` support. An effect conditional
  on releasing a skill, being attacked, HP, probability or duration must not become permanent.
- `calculation_support` describes what the engine can calculate. Do not declare `FULL`
  for a mechanic that is only transcribed or unsupported.
- Do not invent formulas converting Force/Chakra/Agility/Power into final HUD values.
- Do not equate mechanics without evidence: resistance and immunity, Attack Reduction
  and Weaken Enemy Attack, or similar-looking statuses may be different concepts.
- Preserve an unrepresentable mechanic as text and describe its limitation outside the JSON
  and in editorial notes consistent with the examples. Do not invent new action types.
- If a required status is missing, the user must register it in Statuses first and export
  the guide/vocabulary again. This version has no individual JSON import for statuses.

## Import and add images

1. Save the AI's output as a UTF-8 `.json` file.
2. Open Manage Game Data, enable editing and go to Ninjas, Equipment or Accessories.
3. Click Import JSON and select the file (or paste its JSON).
4. Review validation. Fix errors; review warnings and unmodelled mechanics.
5. In Images, select the portrait, card or piece images you have. You can also add them later
   by editing the entry. Do not put paths from your computer into the JSON.
6. Review Preview and apply. Check the entry in the Library and its effects before sharing it.
7. In Updates, Export catalogue creates a complete package with data and images. Other users
   import it, review the comparison and apply compatible changes.

## Before sharing

Check numbers, targets, stages and original text against the source. A JSON file that satisfies
the schema can still misinterpret a description. An entry appearing in the Library does not mean
that all its combat mechanics are calculated. The application takes a backup before applying
changes; personal builds and Collections are outside catalogue packages.
