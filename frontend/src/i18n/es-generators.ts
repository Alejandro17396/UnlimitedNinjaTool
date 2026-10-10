export const generators = {
  EquipmentGenerator: "Generador de equipamiento",
  egEyebrow: "GENERADOR / EQUIPAMIENTO",
  egIntro:
    "Encuentra configuraciones completas de seis piezas cuyo total cumple tus criterios, entre todas las combinaciones de los candidatos.",
  egNotice:
    "Búsqueda exacta, no una recomendación: se comprueba cada combinación legal y se muestran las que cumplen los criterios en un orden fijo, sin clasificación ni mejor configuración. Independiente: solo se cuentan aportaciones que no necesitan un Ninja; se excluyen los efectos activados por eventos y los que dependen de un Ninja, rol o naturaleza.",
  egPool:
    "Candidatos: {source} — {count} piezas en sus etapas registradas, {space} configuraciones posibles.",
  egCriteria: "Criterios",
  egCriterionCount: "{count} criterio",
  egCriteriaCount: "{count} criterios",
  egCriteriaHint:
    "Cada criterio se comprueba contra el total de toda la configuración: estadísticas de las piezas y todas las bonificaciones de conjunto que activan. Los valores fijos y los porcentajes se mantienen separados.",
  egGenerate: "Generar combinaciones",
  egTooMany: "Una búsqueda admite como máximo {max} criterios.",
  egResults: "Combinaciones generadas",
  egShowingFor: "Se muestran combinaciones donde {query}.",
  egSearching: "Buscando…",
  gsProgressLabel: "Progreso de búsqueda",
  gsProgress: "{complete} de {total} bloques de búsqueda completados",
  gsRunning: "Búsqueda en curso",
  gsCancelled: "Búsqueda cancelada · resultados parciales",
  gsIncomplete: "Búsqueda incompleta · límite de recursos o error de cálculo",
  gsOrdering: "Todos los bloques explorados. Calculando el orden definitivo…",
  gsPartialResults:
    "Estas son las combinaciones encontradas hasta ahora. Pueden aparecer más; los totales no son definitivos.",
  gsFinalOrderApplied:
    "Búsqueda completada: se ha aplicado el orden definitivo y la vista ha vuelto a la página 1.",
  gsOrderPending:
    "Puedes recorrer las combinaciones encontradas por orden de descubrimiento. Al terminar se aplicará el orden definitivo.",
  gsIncompleteResults:
    "La búsqueda se detuvo. Solo se muestran las combinaciones encontradas; no se puede descartar que falten resultados.",
  gsOrderIncomplete:
    "Las páginas contienen las combinaciones encontradas. Su orden global no es definitivo; vuelve a generar con menos candidatos o criterios más restrictivos.",
  gsCombinationsFoundOne: "1 combinación estructural encontrada hasta ahora",
  gsCombinationsFound:
    "{count} combinaciones estructurales encontradas hasta ahora",
  gsCancel: "Cancelar búsqueda",
  gsResume: "Reanudar búsqueda",
  gsResumeNote: "El progreso se conserva. Reanudar continúa el mismo cálculo.",
  egLoadingDetails: "Cargando detalles de la combinación…",
  egFoundAll: "Se buscaron todos los candidatos.",
  gsCombinationsOne: "1 combinación estructural",
  gsCombinations: "{count} combinaciones estructurales",
  gsCombinationsPartialOne:
    "1 combinación estructural encontrada antes del límite de trabajo",
  gsCombinationsPartial:
    "{count} combinaciones estructurales encontradas antes del límite de trabajo",
  gsPartialEmpty:
    "La búsqueda alcanzó su límite de trabajo antes de confirmar una combinación. Eso no significa que no exista ninguna.",
  egOrderCombinations:
    "Las combinaciones se ordenan por tus criterios, en el orden en que los definiste, usando los totales de sus perfiles de etapa (mayores primero para ≥ y >, menores primero para ≤ y <). Los empates se resuelven con una clave fija; las etapas y reencarnaciones nunca ordenan las combinaciones.",
  egOrderPartial:
    "La búsqueda alcanzó su límite de trabajo antes de cubrir toda la consulta: pueden faltar combinaciones estructurales; las páginas solo cubren las encontradas, en un orden parcial que no es definitivo.",
  egLevels:
    "Tres niveles: una combinación estructural solo indica qué conjuntos participan y cuántas piezas aporta cada uno; sus perfiles de etapa son los resultados mecánicamente distintos que producen las etapas y reencarnaciones; cada perfil representa sus variantes concretas, la pieza y etapa exactas de cada ranura.",
  egProfilesOne: "1 perfil de etapa",
  egProfilesMany: "{count} perfiles de etapa",
  egProfilesAtLeast: "al menos {count} perfiles de etapa",
  egCountsAtLeast:
    "Los recuentos marcados como «al menos» proceden de una búsqueda que alcanzó su límite.",
  egNoResults: "Ninguna combinación de los candidatos cumple estos criterios.",
  egNoCandidates:
    "No hay candidatos para la ranura {slots}: no se puede formar una configuración completa.",
  egLoadoutTitle: "Combinación {n}",
  egProfileTitle: "Perfil de etapa {n}",
  egBonuses: "Bonificaciones de conjunto activas",
  egBonusChip: "{set} {threshold} piezas · {stage}",
  egNoBonuses: "No hay bonificaciones de conjunto activas.",
  egTotals: "Totales de tus criterios",
  egNoContribution: "Sin aportación",
  egContributions: "{count} aportaciones",
  egOpen: "Abrir en el constructor de equipamiento",
  egSaveAs: "Guardar como configuración",
  egSavedNotice: "Se guardó «{name}» en Configuraciones guardadas.",
  egReplaceTitle:
    "¿Sustituir la configuración del constructor de equipamiento?",
  egReplaceBody:
    "El constructor de equipamiento ya contiene otra configuración. Abrir este resultado la sustituye por una copia; el resultado permanece aquí.",
  egReplace: "Sustituir y abrir",
  egLoading: "Cargando opciones del generador...",
  egErrCriteria: "Criterios no válidos",
  egErrSort: "Orden no válido",
  egErrLimit: "Tamaño de página no válido",
  egErrCursor: "La búsqueda ya no puede continuar",
  egErrSuperseded: "Una búsqueda más reciente sustituyó esta",
  egErrPool: "Candidatos no válidos",
  egErrEvaluation: "La evaluación falló",
  egErrProfile: "Perfil de etapa no válido",
  egErrPage: "Página no válida",
  egComposition: "Composición",
  egCompositionStandard: "Composiciones estándar",
  egCompositionAdvanced: "Composiciones avanzadas",
  egCompositionAdvancedCount: "{count} seleccionadas",
  egCompositionWarning:
    "Las composiciones adicionales pueden aumentar mucho el espacio y el tiempo de búsqueda.",
  egCompositionNone: "Selecciona al menos una composición para buscar.",
  egCompositionHint: "Cómo se reparten las seis piezas entre conjuntos.",
  egVariantsOne: "1 variante concreta",
  egVariantsCount: "{count} variantes concretas",
  egVariantsAtLeast: "al menos {count} variantes concretas",
  egShowProfiles: "Mostrar perfiles de etapa",
  egHideProfiles: "Ocultar perfiles de etapa",
  egProfilesTitle: "Perfiles de etapa",
  egProfilesHint:
    "Resultados mecánicamente distintos de esta combinación: las bonificaciones de conjunto realmente activas en su etapa efectiva y los totales de tus criterios. Ninguno se oculta porque otro parezca mejor.",
  egProfilesOrder:
    "Ordenados por tus criterios; los empates se resuelven por progresión: primero los perfiles con bonificaciones efectivas en etapas superiores y después una clave fija.",
  egProfileBonuses: "Bonificaciones efectivas",
  egShowMoreProfiles: "Mostrar más perfiles de etapa ({count} más)",
  egShowVariants: "Mostrar variantes concretas",
  egHideVariants: "Ocultar variantes concretas",
  egVariantsTitle: "Variantes concretas",
  egVariantsHint:
    "Los mismos conjuntos, bonificaciones activas y totales de criterios. Difieren en qué ranura contiene cada conjunto, o en estadísticas y etapas de piezas que no cambian nada de lo anterior. No se descarta ninguna.",
  egVariantNumber: "Variante {n}",
  egVariantsLoading: "Cargando variantes concretas…",
  egVariantsOrder:
    "Ordenadas por tus criterios; los empates se resuelven por progresión: primero más piezas en etapas superiores y después una clave fija. Un orden de listado, no un veredicto.",
  egVariantsShowing: "Mostrando {from}–{to} de {total}",
  egVariantsShowingMin: "Mostrando {from}–{to} de al menos {total}",
  egVariantPages: "Páginas de variantes concretas",
  egFirstPage: "Primera",
  egPreviousPage: "Anterior",
  egNextPage: "Siguiente",
  egLastPage: "Última",
  egPageOf: "Página {page} de {pages}",
  egPageOfAtLeast: "Página {page} de al menos {pages}",
  egOpenVariant: "Abrir variante {n} en el constructor de equipamiento",
  egSaveVariant: "Guardar variante {n} como configuración",
  egPieceLabel: "Variante {n}: {title} — vista previa contextual",
  egTradeoffs:
    "Las variantes compensan unas estadísticas con otras: ninguna es mejor en todas.",
  AccessoryGenerator: "Generador de accesorios",
  agEyebrow: "GENERADOR / ACCESORIOS",
  agIntro:
    "Encuentra configuraciones completas de ocho accesorios, con las cuatro parejas activas, cuyo total cumple tus criterios, entre todas las combinaciones de los candidatos.",
  agNotice:
    "Búsqueda exacta, no una recomendación: se comprueba cada combinación legal y se muestran las que cumplen los criterios en un orden fijo, sin clasificación ni mejor configuración. Solo parejas activas: las dos piezas de cada pareja pertenecen al mismo conjunto y activan una bonificación registrada. Independiente: solo se cuentan aportaciones que no necesitan un Ninja; se excluyen los efectos activados por eventos y los que dependen de un Ninja, rol o naturaleza.",
  agPool:
    "Candidatos: {source} — {count} piezas de {sets} conjuntos en sus etapas registradas, {space} configuraciones posibles.",
  agLoading: "Cargando opciones del generador...",
  agCriteriaHint:
    "Cada criterio se comprueba contra toda la configuración, midiendo la fuente de aportación elegida abajo. Los valores fijos y los porcentajes se mantienen separados.",
  agSearchSettings: "Ajustes de búsqueda",
  agCombinationPages: "Páginas de combinaciones estructurales",
  agPageCounts: "En esta página: {profiles} · {variants}",
  agProfileNavigation: "Navegación de perfiles de etapa",
  agVariantNavigation: "Navegación de variantes concretas",
  agPreviousProfile: "Perfil anterior",
  agNextProfile: "Perfil siguiente",
  agPreviousVariant: "Variante anterior",
  agNextVariant: "Variante siguiente",
  agProfileOf: "Perfil {position} de {total}",
  agProfileOfMin: "Perfil {position} de al menos {total}",
  agVariantOf: "Variante {position} de {total}",
  agVariantOfMin: "Variante {position} de al menos {total}",
  agSummaryPair: "{set} ×1 pareja",
  agSummaryPairs: "{set} ×{count} parejas",
  agHideVariant: "Ocultar variante",
  agShowVariant: "Mostrar variante",
  agSource: "Fuente de aportación",
  agSourceBonuses: "Bonificaciones de conjunto",
  agSourceBonusesHint:
    "Bonificaciones de parejas activas + bonificación activa del conjunto completo. Las estadísticas de piezas se excluyen de los criterios.",
  agSourceTotal: "Aportación total de accesorios",
  agSourceTotalHint:
    "Estadísticas de piezas + bonificaciones de parejas activas + bonificación activa del conjunto completo.",
  agSourceDropped:
    "Se quitaron {count} criterios que indicaban una estadística que esta fuente no puede aportar.",
  agRelevance: "Relevancia",
  agRelevanceAny: "Cualquier combinación válida",
  agRelevanceAnyHint:
    "Toda configuración completa de parejas activas que cumpla los criterios.",
  agRelevanceEvery: "Todos los conjuntos aportan",
  agRelevanceEveryHint:
    "Cada conjunto distinto usado debe aportar favorablemente a al menos un criterio solicitado.",
  agResultsFor:
    "Se muestran combinaciones donde {query} · {source} · {relevance}.",
  agLevels:
    "Tres niveles: una combinación estructural solo indica el conjunto de cada una de las cuatro parejas (Force, Chakra, Agility, Power); sus perfiles de etapa son los resultados mecánicamente distintos que producen las etapas; cada perfil representa sus variantes concretas, la pieza y etapa exactas de cada ranura.",
  agOrderCombinations:
    "Las combinaciones se ordenan por tus criterios, en el orden en que los definiste, usando los totales de sus perfiles de etapa (mayores primero para ≥ y >, menores primero para ≤ y <). Los empates se resuelven con una clave fija (los conjuntos de Force, Chakra, Agility y Power); las etapas nunca ordenan las combinaciones.",
  agNoCandidates:
    "Los candidatos no pueden activar la pareja {pairs}: no se puede formar una configuración completa de parejas activas.",
  agFullSetBadge: "Conjunto completo",
  agFullSetChip: "Conjunto completo · {set} · {stage}",
  agNoFullSet: "No hay una bonificación de conjunto completo activa.",
  agProfilesHint:
    "Resultados mecánicamente distintos de esta combinación: la etapa de cada bonificación de pareja y de conjunto completo realmente activas, y los totales de tus criterios. Ninguno se oculta porque otro parezca mejor.",
  agProfilesOrder:
    "Ordenados por tus criterios; los empates se resuelven por progresión: primero los perfiles con bonificaciones efectivas en etapas superiores y después una clave fija.",
  agFirstProfileCriteria: "Criterios · Perfil 1",
  agProfileBonuses: "Bonificaciones efectivas",
  agVariantsHint:
    "Los mismos conjuntos, bonificaciones activas y totales de criterios. Difieren en la etapa de cada pieza o en estadísticas de piezas que los criterios no consultan. No se descarta ninguna.",
  agVariantsOrder:
    "Ordenadas por tus criterios; los empates se resuelven por progresión: primero más piezas en etapas superiores y después una clave fija. Un orden de listado, no un veredicto.",
  agOpen: "Abrir en el constructor de accesorios",
  agOpenVariant: "Abrir variante {n} en el constructor de accesorios",
  agSaveVariant: "Guardar variante {n} como configuración de accesorios",
  agSaveAs: "Guardar como configuración de accesorios",
  agReplaceTitle: "¿Sustituir la configuración del constructor de accesorios?",
  agReplaceBody:
    "El constructor de accesorios ya contiene otra configuración. Abrir este resultado la sustituye por una copia; el resultado permanece aquí.",
  agPieceLabel: "Variante {n}: {title} — vista previa contextual",
  agPairActive: "Activa · {set} {stage}",
  agStage: "Etapa",
  ngProgressLabel: "Progreso de búsqueda de ninjas",
  ngRunning: "Búsqueda en curso",
  ngCancelled: "Búsqueda cancelada · resultados parciales",
  ngComplete: "Búsqueda finalizada",
  ngIncomplete: "Búsqueda incompleta",
  ngContextProgress: "{complete} de {total} contextos certificados",
  ngContextStates:
    "Pendientes: {pending} · Parcialmente resueltos: {partial} · Completos con builds: {solved} · Completos sin builds: {empty} · Sin certificar: {unresolved}",
  ngCancelSearch: "Cancelar búsqueda",
  ngResumeSearch: "Reanudar búsqueda",
  ngResumeNote:
    "El progreso se conserva. Reanudar continúa desde el mismo cálculo.",
  ngResourceLimit:
    "Algunos contextos no se pudieron certificar. Consulta sus motivos; estos conteos son desconocidos.",
  ngPartialResults:
    "Estas son las builds encontradas hasta ahora. Pueden faltar otros ninjas y builds; los conteos pendientes no son definitivos.",
  ngUnresolvedNinjas: "Ninjas con contextos sin resolver",
  ngPendingNinja: "Pendiente o parcialmente resuelto",
  ngUncertifiedNinja: "Sin certificar · consulta los motivos de los contextos",
  ngFoundResults: "Ninjas encontrados hasta ahora",
  ngNoFoundYet:
    "Todavía no se han encontrado builds. La búsqueda no ha terminado.",
  ngFoundCounts:
    "Encontradas hasta ahora: {families} familias · {builds} builds. Los conteos definitivos están pendientes.",
  ngAwaitingOrder:
    "La ordenación solicitada se aplicará al finalizar la búsqueda. La navegación de familias espera a esa ordenación.",
} as const;
