/** Guided Discovery (`gd*`): Strategic Profiles presented for players who do not know every stat. */
export const discovery = {
  GuidedDiscovery: "Guided Discovery",
  dscEyebrow: "Strategic profiles",
  dscIntro:
    "Choose what you need. A result must reach every selected profile; Rust compares each unit with the rest of the catalogue.",
  dscProfiles: "Profiles",
  dscProfilesHint: "Select one or more · results must meet all of them",
  dscProfile_TANKING: "Tanking",
  dscProfile_DAMAGE: "Damage",
  dscProfile_CONTROL: "Control",
  dscProfile_ANTI_CONTROL: "Anti-Control",
  dscProfileHelp_TANKING:
    "Mitigation and survivability: Defense, Avoid Injury, damage reductions, enemy Attack reductions, HP, shields and healing.",
  dscProfileHelp_DAMAGE:
    "Damage amplification: Attack, Damage Rate, Final Damage, crit, Ignore Defense, penetration, DoT and enemy defense reductions.",
  dscProfileHelp_CONTROL:
    "Measures support for landing crowd control, such as increasing Control Rate or reducing enemy Control Resistance. Direct CC application from skills is not fully scored yet.",
  dscProfileHelp_ANTI_CONTROL:
    "Resisting crowd control: CC Resistance for your side and reductions of the enemy's Control Rate.",
  dscAnd: "and",
  dscKind: "Show",
  dscKind_NINJA: "Ninjas",
  dscKind_EQUIPMENT: "Equipment",
  dscKind_ACCESSORY: "Accessories",
  dscKindCount: "{label} · {count}",
  dscRefine: "Refine",
  dscMinBand: "Minimum level",
  dscMinBandHelp:
    "Every selected profile must reach this level. Moderate is the default; High keeps only clearly strong results.",
  dscMinBandOption: "{band} or better",
  dscStage: "Awakening / stage",
  dscStageHelp:
    "Ninjas: awakening. Equipment and Accessories: refinement stage. Every unit is compared with the catalogue at its maximum stage.",
  dscStage_BASE: "Base",
  dscStage_CURRENT: "Current",
  dscStage_MAX: "Max",
  dscStageHelp_BASE: "The first stage of each unit.",
  dscStageHelp_CURRENT:
    "The awakening stored in your Saved Ninja Builds (only when they agree).",
  dscStageHelp_MAX: "The highest awakening or stage of each unit (default).",
  dscTier: "Contribution",
  dscTierHelp:
    "Which effects count. This is not the awakening: it decides whether formation-dependent or conditional effects are read.",
  dscTier_GUARANTEED: "Guaranteed",
  dscTier_BASE: "Formation-aware",
  dscTier_POTENTIAL: "Potential",
  dscTierHelp_GUARANTEED:
    "Only effects that always apply to unrestricted recipients (self, all allies, all enemies).",
  dscTierHelp_BASE:
    "Also effects that need the right formation (allies of a nature, role, gender or group). Each one says which. Default.",
  dscTierHelp_POTENTIAL:
    "Also conditional and skill or event effects at their recorded value, with chance, trigger and duration. They are never added to guaranteed values.",
  dscLens: "Point of view",
  dscLensHelp: "Whose benefit counts.",
  dscLens_ALL: "All",
  dscLens_CARRIER: "Carrier",
  dscLens_ENABLER: "Enabler",
  dscLens_SUPPRESSOR: "Suppressor",
  dscLensHelp_ALL:
    "Everything it gives to itself, its allies and against enemies.",
  dscLensHelp_CARRIER:
    "What it effectively gives to itself (for Equipment and Accessories: the wearer).",
  dscLensHelp_ENABLER: "What it contributes to allies.",
  dscLensHelp_SUPPRESSOR: "What it reduces or applies to enemies.",
  dscLibraryLink: "Not sure which stats you need? Try Guided Discovery",
  dscAdvancedLink: "Need exact stats? Use Advanced filters in the Library",
  dscBand_NONE: "—",
  dscBand_MINOR: "Minor",
  dscBand_MODERATE: "Moderate",
  dscBand_HIGH: "High",
  dscBand_VERY_HIGH: "Very High",
  dscBand_EXCEPTIONAL: "Exceptional",
  dscShape_SPECIALIST: "Specialist",
  dscShape_DUAL: "Dual",
  dscShape_GENERALIST: "Generalist",
  dscShape_PEAK: "Peak",
  dscShapeHelp_SPECIALIST: "One outstanding axis; the others are modest.",
  dscShapeHelp_DUAL: "Two strong axes.",
  dscShapeHelp_GENERALIST: "Three or more strong axes.",
  dscShapeHelp_PEAK: "Carried by its best axis.",
  dscHybrid: "{profiles} hybrid",
  dscHybridHelp:
    "Derived label: two or more profiles reach {band} or better. It is not a filter.",
  dscBreadth: "lifted one level by breadth",
  dscNoProfile: "Choose one or more profiles to start.",
  dscNoProfileHint:
    "For example Tanking, or Damage and Anti-Control together. You can refine the level, awakening, contribution and point of view afterwards.",
  dscLoading: "Comparing with the catalogue…",
  dscResultsHeadline:
    "{count} of {evaluated} {kind} reach {profiles} ({band} or better)",
  dscNoResults: "No {kind} reach {profiles} at {band} or better.",
  dscNoResultsHint:
    "Try fewer profiles, Moderate instead of High, or the Potential contribution.",
  dscResultsPages: "Result pages",
  dscWhy: "Why?",
  dscWhyFor: "Why is {name} listed?",
  dscFormation: "Formation",
  dscFormationHelp:
    "Its best signal here needs the right formation (allies of a nature, role, gender or group).",
  dscConditional: "Conditional",
  dscConditionalHelp:
    "Its best signal here is conditional or comes from a skill or event (Potential).",
  dscRare: "Rare",
  dscRareHelp:
    "A rare capability: too few units have it for a meaningful comparison. Shown apart; never part of the level.",
  dscCounter: "Counter",
  dscCounterHelp:
    "Situational: valuable only against a specific threat. Shown apart; never part of the level.",
  dscNotEvaluatedCount: "{count} text lines not evaluated",
  dscNotEvaluatedCountOne: "1 text line not evaluated",
  dscSavedBuild: "from saved builds",
  dscCurrentResolved:
    "Current uses the awakening stored in your Saved Ninja Builds. {count} Ninjas evaluated at their saved awakening.",
  dscCurrentMissing: "{count} without a saved build (not listed)",
  dscCurrentAmbiguous:
    "{count} with saved builds at different awakenings (not listed: no stage is chosen for you)",
  dscCurrentUnavailable: "{count} saved at a stage the catalogue no longer has",
  dscCurrentUnsupported:
    "{kind} have no stored current stage. Choose Base or Max.",
  dscCurrentNone:
    "No Saved Ninja Build exists yet, so no Ninja has a Current awakening. Save a build in the Ninja Builder, or choose Base or Max.",
  dscShowNames: "Show names",
  dscClose: "Close",
  dscOpenInLibrary: "Open in Library",
  dscWelcome: "Pick a result and press Why? to see what places it there.",
  dscExplainLoading: "Reading the explanation…",
  dscViewing: "{stage} · {tier} · {lens}",
  dscNotInResults:
    "This unit is not in the current results any more; the explanation keeps the stage it was opened with.",
  dscAxes: "What builds the level",
  dscAxesNone: "No contribution to this profile.",
  dscBelowTemplate: "At or below the typical value ({count})",
  dscBelowTemplateHelp:
    "Most units have this value: only the excess over it counts, so these contributions give no level.",
  dscValue: "{value}",
  dscComparison: "How it compares",
  dscPopulation: "Compared within",
  dscUnits: "{n} of {universe} units have it",
  dscMedian: "Median {median}",
  dscPercentile: "Rank {percentile}% (adjusted {shrunk}%)",
  dscRatio: "{ratio}× the median",
  dscBandBy: "Level by rank {rank} · by size {size}",
  dscOutlier: "Statistical outlier",
  dscTemplate:
    "Typical value {baseline} ({share}% of units): only the excess counts",
  dscRareCapability: "Too few units have it: no comparison",
  dscAlternatives: "{count} weaker alternatives (not added)",
  dscAlternativesOne: "1 weaker alternative (not added)",
  dscParts: "Adds up",
  dscRareCapabilities: "Rare capabilities",
  dscRareCapabilitiesHelp:
    "Signals too few units have for a meaningful comparison. Shown, never part of the level.",
  dscCounters: "Counters",
  dscCountersHelp:
    "Situational resistances or bypasses: valuable only against a specific threat, never part of the level.",
  dscCoverage:
    "Neutralizes {neutralized} of {n} sources · {population} (max {max})",
  dscNoCoverage: "Coverage not computed: the arithmetic is not confirmed.",
  dscCategorical: "Immunities and other counters without a value",
  dscCapabilities: "Listed, not scored",
  dscCapabilitiesHelp:
    "Capabilities such as hits, protection statuses or CC application are listed but not scored in this version.",
  dscPenalties: "Costs",
  dscUnscored: "Recorded but not scored",
  dscChannels: "Damage channels",
  dscChannelsHelp:
    "Mitigation and amplification are not interchangeable between direct damage, DoT and penetration.",
  dscChannel_DIRECT: "Direct",
  dscChannel_DOT: "DoT",
  dscChannel_PIERCE: "Penetration",
  dscChannelNone: "nothing known to act on it",
  dscUnverified: "Unverified: {axes}",
  dscUnverifiedHelp:
    "Their effect on this channel is an open question: not counted either way.",
  dscCarrier: "What it gives itself",
  dscCarrierHelp:
    "Effective totals of what the unit itself receives from its own simultaneous static effects. Each part keeps its own comparison; the totals have no level.",
  dscCarrierOrBuild: "{guaranteed}, or {best} with a {natures} build",
  dscCarrierNone: "Nothing it gives itself is static in this view.",
  dscNotAdded: "Reaches it but is not added",
  dscNotAdded_NOT_SIMULTANEOUS: "conditional or event",
  dscNotAdded_DEPENDS_ON_WEARER: "depends on the wearer",
  dscNotAdded_NOT_ADDITIVE: "not additive",
  dscTempo: "Tempo (secondary)",
  dscTempoHelp:
    "Speed, punch and fury. Shown for information; Tempo is not a profile.",
  dscNotEvaluated: "Not evaluated ({count})",
  dscNotEvaluatedHelp:
    "Text the engine knows it does not evaluate. The profile may be incomplete for these mechanics.",
  dscNotEvaluated_UNCOVERED_SOURCE_TEXT: "Text without a structured effect",
  dscNotEvaluated_COVERAGE_UNVERIFIED: "Coverage not verifiable",
  dscNotEvaluated_SKILL_TEXT_ONLY: "Skill recorded as text only",
  dscNotEvaluated_EDITORIAL_NOTE: "Pending mechanics note",
  dscNotEvaluated_PENDING_SKILL_AWAKENING: "Skill awakening not applied",
  dscOutsideRequest:
    "{count} signals are outside the selected contribution and point of view.",
  dscAvailability_STATIC: "Always",
  dscAvailability_FORMATION: "Formation",
  dscAvailability_CONDITIONAL: "Conditional",
  dscAvailability_EVENT: "Event",
  dscAvailability_TEXT_ONLY: "Text only",
  dscOtherProfiles: "Other profiles",
  dscError: "Guided Discovery could not be computed.",
} as const;
