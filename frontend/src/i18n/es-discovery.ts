/** Existing Guided Discovery resources; Mechanical Impact's inline text is a later phase. */
export const discovery = {
  GuidedDiscovery: "Descubrimiento guiado",
  dscEyebrow: "Perfiles estratégicos",
  dscIntro:
    "Elige lo que necesitas. Un resultado debe alcanzar cada perfil seleccionado; Rust compara cada unidad con el resto del catálogo.",
  dscProfiles: "Perfiles",
  dscProfilesHint:
    "Selecciona uno o más · los resultados deben cumplirlos todos",
  dscProfile_TANKING: "Tanqueo",
  dscProfile_DAMAGE: "Daño",
  dscProfile_CONTROL: "Control",
  dscProfile_ANTI_CONTROL: "Anticontrol",
  dscProfileHelp_TANKING:
    "Mitigación y supervivencia: Defense, Avoid Injury, reducciones de daño, reducciones de Attack del enemigo, HP, escudos y curación.",
  dscProfileHelp_DAMAGE:
    "Amplificación de daño: Attack, Damage Rate, Final Damage, Crit, Ignore Defense, penetración, DoT y reducciones de Defense del enemigo.",
  dscProfileHelp_CONTROL:
    "Mide el apoyo para aplicar control, como aumentar Control Rate o reducir Control Resistance del enemigo. La aplicación directa de CC desde habilidades todavía no se puntúa completamente.",
  dscProfileHelp_ANTI_CONTROL:
    "Resistencia al control: CC Resistance para tu lado y reducciones de Control Rate del enemigo.",
  dscAnd: "y",
  dscKind: "Mostrar",
  dscKind_EQUIPMENT: "Equipamiento",
  dscKind_ACCESSORY: "Accesorios",
  dscRefine: "Afinar",
  dscMinBand: "Nivel mínimo",
  dscMinBandHelp:
    "Cada perfil seleccionado debe alcanzar este nivel. Moderado es el predeterminado; Alto conserva solo resultados claramente fuertes.",
  dscMinBandOption: "{band} o superior",
  dscStage: "Despertar / etapa",
  dscStageHelp:
    "Ninjas: despertar. Equipamiento y accesorios: etapa de refinamiento. Cada unidad se compara con el catálogo en su etapa máxima.",
  dscStage_BASE: "Base",
  dscStage_CURRENT: "Actual",
  dscStage_MAX: "Máximo",
  dscStageHelp_BASE: "La primera etapa de cada unidad.",
  dscStageHelp_CURRENT:
    "El despertar almacenado en tus Ninjas guardados (solo cuando coinciden).",
  dscStageHelp_MAX:
    "El despertar o etapa más alto de cada unidad (predeterminado).",
  dscTier: "Aportación",
  dscTierHelp:
    "Qué efectos cuentan. No es el despertar: decide si se leen efectos dependientes de formación o condicionales.",
  dscTier_GUARANTEED: "Garantizada",
  dscTier_BASE: "Según formación",
  dscTier_POTENTIAL: "Potencial",
  dscTierHelp_GUARANTEED:
    "Solo efectos que siempre se aplican a receptores sin restricciones (propio, todos los aliados, todos los enemigos).",
  dscTierHelp_BASE:
    "También efectos que necesitan la formación adecuada (aliados de una naturaleza, rol, género o grupo). Cada uno indica cuál. Predeterminado.",
  dscTierHelp_POTENTIAL:
    "También efectos condicionales, de habilidades o eventos con su valor registrado, probabilidad, activación y duración. Nunca se suman a los valores garantizados.",
  dscLens: "Punto de vista",
  dscLensHelp: "De quién se cuenta el beneficio.",
  dscLens_ALL: "Todos",
  dscLens_CARRIER: "Portador",
  dscLens_ENABLER: "Apoyo a aliados",
  dscLens_SUPPRESSOR: "Reducción a enemigos",
  dscLensHelp_ALL:
    "Todo lo que concede a sí mismo, a sus aliados y frente a enemigos.",
  dscLensHelp_CARRIER:
    "Lo que se concede efectivamente a sí mismo (para equipamiento y accesorios: a su portador).",
  dscLensHelp_ENABLER: "Lo que aporta a los aliados.",
  dscLensHelp_SUPPRESSOR: "Lo que reduce o aplica a los enemigos.",
  dscLibraryLink:
    "¿No sabes qué estadísticas necesitas? Prueba Descubrimiento guiado",
  dscAdvancedLink:
    "¿Necesitas estadísticas exactas? Usa los filtros avanzados de la biblioteca",
  dscBand_MINOR: "Menor",
  dscBand_MODERATE: "Moderado",
  dscBand_HIGH: "Alto",
  dscBand_VERY_HIGH: "Muy alto",
  dscBand_EXCEPTIONAL: "Excepcional",
  dscShape_SPECIALIST: "Especialista",
  dscShape_DUAL: "Dual",
  dscShape_GENERALIST: "Generalista",
  dscShape_PEAK: "Pico",
  dscShapeHelp_SPECIALIST: "Un eje destacado; los demás son modestos.",
  dscShapeHelp_DUAL: "Dos ejes fuertes.",
  dscShapeHelp_GENERALIST: "Tres o más ejes fuertes.",
  dscShapeHelp_PEAK: "Se apoya en su mejor eje.",
  dscHybrid: "Híbrido de {profiles}",
  dscHybridHelp:
    "Etiqueta derivada: dos o más perfiles alcanzan {band} o superior. No es un filtro.",
  dscBreadth: "sube un nivel por amplitud",
  dscNoProfile: "Elige uno o más perfiles para empezar.",
  dscNoProfileHint:
    "Por ejemplo Tanqueo, o Daño y Anticontrol juntos. Después puedes afinar el nivel, despertar, aportación y punto de vista.",
  dscLoading: "Comparando con el catálogo…",
  dscResultsHeadline:
    "{count} de {evaluated} {kind} alcanzan {profiles} ({band} o superior)",
  dscNoResults:
    "Ningún resultado de {kind} alcanza {profiles} en {band} o superior.",
  dscNoResultsHint:
    "Prueba menos perfiles, Moderado en lugar de Alto, o la aportación Potencial.",
  dscResultsPages: "Páginas de resultados",
  dscWhy: "¿Por qué?",
  dscWhyFor: "¿Por qué aparece {name}?",
  dscFormation: "Formación",
  dscFormationHelp:
    "Su mejor señal aquí necesita la formación adecuada (aliados de una naturaleza, rol, género o grupo).",
  dscConditional: "Condicional",
  dscConditionalHelp:
    "Su mejor señal aquí es condicional o procede de una habilidad o evento (Potencial).",
  dscRare: "Poco frecuente",
  dscRareHelp:
    "Una capacidad poco frecuente: muy pocas unidades la tienen para una comparación significativa. Se muestra aparte; nunca forma parte del nivel.",
  dscCounter: "Contramedida",
  dscCounterHelp:
    "Situacional: útil solo frente a una amenaza concreta. Se muestra aparte; nunca forma parte del nivel.",
  dscNotEvaluatedCount: "{count} líneas de texto no evaluadas",
  dscNotEvaluatedCountOne: "1 línea de texto no evaluada",
  dscSavedBuild: "desde configuraciones guardadas",
  dscCurrentResolved:
    "Actual usa el despertar almacenado en tus Ninjas guardados. Se evaluaron {count} Ninjas en su despertar guardado.",
  dscCurrentMissing: "{count} sin configuración guardada (no se muestran)",
  dscCurrentAmbiguous:
    "{count} con configuraciones guardadas en distintos despertares (no se muestran: no se elige una etapa automáticamente)",
  dscCurrentUnavailable:
    "{count} guardados en una etapa que el catálogo ya no contiene",
  dscCurrentUnsupported:
    "{kind} no tienen una etapa actual almacenada. Elige Base o Máximo.",
  dscCurrentNone:
    "Todavía no hay configuraciones de Ninja guardadas, por lo que ningún Ninja tiene un despertar Actual. Guarda una configuración en el constructor de Ninja o elige Base o Máximo.",
  dscShowNames: "Mostrar nombres",
  dscClose: "Cerrar",
  dscOpenInLibrary: "Abrir en la biblioteca",
  dscWelcome: "Elige un resultado y pulsa ¿Por qué? para ver qué lo sitúa ahí.",
  dscExplainLoading: "Leyendo la explicación…",
  dscNotInResults:
    "Esta unidad ya no aparece en los resultados actuales; la explicación conserva la etapa con la que se abrió.",
  dscAxes: "Qué forma el nivel",
  dscAxesNone: "Sin aportación a este perfil.",
  dscBelowTemplate: "En el valor típico o por debajo ({count})",
  dscBelowTemplateHelp:
    "La mayoría de las unidades tienen este valor: solo cuenta lo que lo supera, por lo que estas aportaciones no dan nivel.",
  dscComparison: "Cómo se compara",
  dscPopulation: "Comparado dentro de",
  dscUnits: "{n} de {universe} unidades lo tienen",
  dscMedian: "Mediana {median}",
  dscPercentile: "Posición {percentile}% (ajustada {shrunk}%)",
  dscRatio: "{ratio}× la mediana",
  dscBandBy: "Nivel por posición {rank} · por magnitud {size}",
  dscOutlier: "Valor atípico estadístico",
  dscTemplate:
    "Valor típico {baseline} ({share}% de unidades): solo cuenta el exceso",
  dscRareCapability: "Muy pocas unidades lo tienen: sin comparación",
  dscAlternatives: "{count} alternativas más débiles (no se suman)",
  dscAlternativesOne: "1 alternativa más débil (no se suma)",
  dscParts: "Se compone de",
  dscRareCapabilities: "Capacidades poco frecuentes",
  dscRareCapabilitiesHelp:
    "Señales que muy pocas unidades tienen para una comparación significativa. Se muestran, pero nunca forman parte del nivel.",
  dscCounters: "Contramedidas",
  dscCountersHelp:
    "Resistencias o formas de eludir efectos situacionales: útiles solo frente a una amenaza concreta, nunca forman parte del nivel.",
  dscCoverage:
    "Neutraliza {neutralized} de {n} fuentes · {population} (máximo {max})",
  dscNoCoverage: "Cobertura no calculada: la aritmética no está confirmada.",
  dscCategorical: "Inmunidades y otras contramedidas sin valor",
  dscCapabilities: "Enumeradas, no puntuadas",
  dscCapabilitiesHelp:
    "Capacidades como golpes, estados de protección o aplicación de CC se enumeran, pero no se puntúan en esta versión.",
  dscPenalties: "Costes",
  dscUnscored: "Registrado, no puntuado",
  dscChannels: "Canales de daño",
  dscChannelsHelp:
    "La mitigación y amplificación no son intercambiables entre daño directo, DoT y penetración.",
  dscChannel_DIRECT: "Directo",
  dscChannel_PIERCE: "Penetración",
  dscChannelNone: "sin efectos conocidos sobre este canal",
  dscUnverified: "Sin verificar: {axes}",
  dscUnverifiedHelp:
    "Su efecto sobre este canal es una cuestión abierta: no se cuenta en ningún sentido.",
  dscCarrier: "Lo que se concede a sí mismo",
  dscCarrierHelp:
    "Totales efectivos de lo que recibe la propia unidad de sus efectos estáticos simultáneos. Cada parte conserva su comparación; los totales no tienen nivel.",
  dscCarrierOrBuild:
    "{guaranteed}, o {best} con una configuración de {natures}",
  dscCarrierNone:
    "Nada de lo que se concede a sí mismo es estático en esta vista.",
  dscNotAdded: "Le alcanza, pero no se suma",
  dscNotAdded_NOT_SIMULTANEOUS: "condicional o evento",
  dscNotAdded_DEPENDS_ON_WEARER: "depende del portador",
  dscNotAdded_NOT_ADDITIVE: "no aditivo",
  dscTempo: "Tempo (secundario)",
  dscTempoHelp:
    "Speed, Punch y Fury. Se muestran como información; Tempo no es un perfil.",
  dscNotEvaluated: "No evaluado ({count})",
  dscNotEvaluatedHelp:
    "Texto que el motor sabe que no evalúa. El perfil puede estar incompleto para estas mecánicas.",
  dscNotEvaluated_UNCOVERED_SOURCE_TEXT: "Texto sin efecto estructurado",
  dscNotEvaluated_COVERAGE_UNVERIFIED: "Cobertura no verificable",
  dscNotEvaluated_SKILL_TEXT_ONLY: "Skill registrada solo como texto",
  dscNotEvaluated_EDITORIAL_NOTE: "Nota de mecánica pendiente",
  dscNotEvaluated_PENDING_SKILL_AWAKENING: "Despertar de Skill no aplicado",
  dscOutsideRequest:
    "{count} señales quedan fuera de la aportación y el punto de vista seleccionados.",
  dscAvailability_STATIC: "Siempre",
  dscAvailability_FORMATION: "Formación",
  dscAvailability_CONDITIONAL: "Condicional",
  dscAvailability_EVENT: "Evento",
  dscAvailability_TEXT_ONLY: "Solo texto",
  dscOtherProfiles: "Otros perfiles",
  dscError: "No se pudo calcular Descubrimiento guiado.",
} as const;
