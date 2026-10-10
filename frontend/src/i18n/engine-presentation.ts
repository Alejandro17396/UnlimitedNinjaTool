import { locale, type Locale } from "./index";
import { displayLabel, uiText } from "./presentation";

/** Curated engine messages only. Catalogue prose and arbitrary user text are never translated here. */
const messages: Record<string, string> = {
  "Unknown selected bonus": "Bonificación seleccionada desconocida",
  "Too many equipment sets": "Demasiados conjuntos de equipamiento",
  "Too many accessory sets": "Demasiados conjuntos de accesorios",
  "Too many set stages": "Demasiadas etapas de conjuntos",
  "Piece stats unavailable": "Estadísticas de pieza no disponibles",
  "Stage unavailable": "Etapa no disponible",
  "Too many candidates in a slot": "Demasiados candidatos en una posición",
  "A page needs at least one result":
    "Una página necesita al menos un resultado",
  "The cursor does not belong to a combination of this query":
    "El cursor no pertenece a una combinación de esta consulta",
  "The ranking belongs to another query or pool":
    "La ordenación pertenece a otra consulta o grupo de candidatos",
  "A loadout activates more bonuses than the sets can grant":
    "Una configuración activa más bonificaciones de las que pueden proporcionar los conjuntos",
  "The profile does not match the criteria of the query":
    "El perfil no cumple los criterios de la consulta",
  "A profile uses exactly six pieces": "Un perfil usa exactamente seis piezas",
  "A profile lists each of its sets once":
    "Un perfil enumera cada conjunto una vez",
  "The profile uses a set that is not in the pool":
    "El perfil usa un conjunto que no está entre los candidatos",
  "The profile names more bonuses than a loadout can carry":
    "El perfil especifica más bonificaciones de las que puede llevar una configuración",
  "The profile names a bonus that the set does not record":
    "El perfil especifica una bonificación no registrada para el conjunto",
  "A profile names the bonus of each of the four pairs":
    "Un perfil especifica la bonificación de cada una de las cuatro parejas",
  "The pairs of a profile come in the order Force, Chakra, Agility, Power":
    "Las parejas de un perfil siguen el orden Fuerza, Chakra, Agilidad, Poder",
  "The profile names a pair bonus that the set does not record":
    "El perfil especifica una bonificación de pareja no registrada para el conjunto",
  "A full-set bonus needs all four pairs from its set":
    "Una bonificación de conjunto completo necesita las cuatro parejas de su conjunto",
  "The profile names a full-set bonus that the set does not record":
    "El perfil especifica una bonificación de conjunto completo no registrada para el conjunto",
  "Variant count overflow": "Desbordamiento de la cantidad de variantes",
  "General envelope requires fixed player Nature and no selected enemy":
    "La evaluación general requiere una naturaleza fija del jugador y ningún enemigo seleccionado",
  "Opponent coverage exceeds exact proof budget; no general value certified":
    "La cobertura de oponentes supera el límite de justificación exacta; no se certificó ningún valor general",
  "Too many independent group predicates to certify coverage":
    "Demasiadas condiciones independientes de grupos para certificar la cobertura",
  "No High layer": "Sin capa de nivel alto",
  Specialist: "Especialista",
  "Multiple strong layers": "Varias capas fuertes",
  "Generalist across evaluated layers": "Generalista en las capas evaluadas",
  "Requirements meeting the minimum first; then counts in Exceptional, Very High, High, Moderate and Minor, in that order. Stable order for remaining incomparable ties; no sum of magnitudes.":
    "Primero los requisitos que alcanzan el mínimo; después las cantidades en Excepcional, Muy alto, Alto, Moderado y Menor, en ese orden. Los empates restantes que no se pueden comparar conservan un orden estable; no se suman magnitudes.",
  "General floors are guaranteed nominal shifts in the applicable segment, not damage avoided. Nature is a controllable discovery hypothesis. Allies is one real compatible recipient, not team coverage. HP and counters do not raise Mitigation. CC Application/Boost use fixed scopes, versioned adaptive MAX references and coherent declarative witnesses. CC Boost bands describe comparative capacity; a confirmed minimum additionally requires compatible demonstrated conditions. Role positions are shown only for scalar values equal to this source's MAX benchmark value; never for lower joint witnesses or whole vectors.":
    "Los mínimos generales son variaciones nominales garantizadas en el segmento aplicable; no representan daño evitado. La naturaleza es una hipótesis controlable del descubrimiento. Aliados representa un destinatario real compatible, no la cobertura del equipo. HP y las respuestas no aumentan la mitigación. La aplicación y potenciación de control usan ámbitos fijos, referencias máximas adaptativas versionadas y casos declarados coherentes. Los niveles de potenciación de control describen capacidad comparativa; un mínimo confirmado también requiere condiciones compatibles demostradas. Las posiciones por rol se muestran solo para valores escalares iguales al valor de referencia máxima de este origen; nunca para casos conjuntos inferiores ni vectores completos.",
  "All active/alive logical enemy metadata combinations; None/unspecified and other identities/groups included. Class sizes are not probabilities. Unused dimensions cannot change applicability. Player context remains fixed; scenario atoms are never unioned.":
    "Todas las combinaciones lógicas de datos de enemigos activos/vivos; incluye sin naturaleza/sin especificar y otras identidades/grupos. Los tamaños de clase no son probabilidades. Las dimensiones no usadas no cambian la aplicabilidad. El contexto del jugador permanece fijo; nunca se unen las aportaciones de distintos escenarios.",
  "role: Vanguard / Assaulter / Support":
    "rol: Vanguardia / Asaltante / Soporte",
  "Nature: None / Fire / Water / Earth / Wind / Thunder":
    "naturaleza: Sin naturaleza / Fuego / Agua / Tierra / Viento / Rayo",
  "gender: unspecified / Male / Female":
    "género: Sin especificar / Masculino / Femenino",
  "combat type: unspecified / Taijutsu / Ninjutsu / Genjutsu":
    "tipo de combate: Sin especificar / Taijutsu / Ninjutsu / Genjutsu",
  "main character: false / true": "personaje principal: no / sí",
  "identity: each named ID plus other":
    "identidad: cada ID especificado y otros",
  "groups: all membership combinations, including none":
    "grupos: todas las combinaciones de pertenencia, incluida ninguna",
  "This Ninja has no registered combat type; weapon compatibility cannot be certified":
    "Este Ninja no tiene un tipo de combate registrado; no se puede certificar la compatibilidad del arma",
  "Any compatible loadout": "Cualquier configuración compatible",
  "Any compatible Equipment": "Cualquier equipamiento compatible",
  "Any valid loadout": "Cualquier configuración válida",
  "Compatible loadout family; refine to view structures":
    "Familia de configuraciones compatibles; afina para ver las estructuras",
  "Valid accessory family; refine to view structures":
    "Familia de accesorios válida; afina para ver las estructuras",
  "No Ninja context is eligible: the Awakening or Nature selection has nothing to evaluate":
    "No hay contextos de Ninja válidos: la selección de despertar o naturaleza no contiene nada que evaluar",
  "Complete builds exist, but none has a compatible contribution to this objective":
    "Existen configuraciones completas, pero ninguna tiene una aportación compatible con este objetivo",
  "No complete build exists in this universe: some Equipment or Accessory side cannot be filled":
    "No existe una configuración completa en este universo: no se puede completar el equipamiento o los accesorios",
  "The exact search exceeded its work limit; no maximum was certified":
    "La búsqueda exacta superó su límite de trabajo; no se certificó ningún máximo",
  "The search reached its retained-state memory limit; the remaining results are not certified":
    "La búsqueda alcanzó el límite de memoria para estados conservados; los resultados restantes no están certificados",
  "The requested index/count was not certified within its work budget":
    "El índice o cantidad solicitados no se certificaron dentro del límite de trabajo",
  "This recovery graph reached its retained-state budget":
    "El grafo de recuperación alcanzó su límite de estados conservados",
  "This lazy family index reached its retained-profile/state budget":
    "El índice de familias bajo demanda alcanzó su límite de perfiles o estados conservados",
  "This lazy family index reached its retained-state budget":
    "El índice de familias bajo demanda alcanzó su límite de estados conservados",
  "Canonical accumulation cannot be certified within its exact magnitude envelope":
    "No se puede certificar la acumulación canónica dentro de sus límites exactos de magnitud",
  "A contribution is off the exact decimal contract":
    "Una aportación queda fuera del contrato decimal exacto",
  "A projected primitive is outside the exact decimal contract":
    "Una aportación elemental proyectada queda fuera del contrato decimal exacto",
  "This projected decimal cannot yet certify canonical accumulation order":
    "Este decimal proyectado todavía no permite certificar el orden de acumulación canónica",
  "Non-finite objective contribution": "Aportación del objetivo no finita",
  "Objective contribution is out of range":
    "La aportación del objetivo está fuera de rango",
  "Invalid exact contribution": "Aportación exacta no válida",
  "Objective contribution overflow":
    "Desbordamiento de la aportación del objetivo",
  "Exact objective sum overflow":
    "Desbordamiento de la suma exacta del objetivo",
  "Projected sum overflow": "Desbordamiento de la suma proyectada",
  "Magnitude overflow": "Desbordamiento de magnitud",
  "Combined envelope overflow": "Desbordamiento de los límites combinados",
  "Canonical magnitude envelope overflow":
    "Desbordamiento de los límites canónicos de magnitud",
  "Envelope overflow": "Desbordamiento de los límites de magnitud",
  "Sort total overflow": "Desbordamiento del total de ordenación",
  "Unknown or non-additive contribution type":
    "Tipo de aportación desconocido o no aditivo",
  "Unknown Equipment set": "Conjunto de equipamiento desconocido",
  "Unknown Equipment piece": "Pieza de equipamiento desconocida",
  "Unknown Accessory set": "Conjunto de accesorios desconocido",
  "Unknown Accessory piece": "Pieza de accesorio desconocida",
  "Unknown Ninja identity": "Identidad de Ninja desconocida",
  "Unknown Combined Profile": "Perfil combinado desconocido",
  "Unknown family": "Familia desconocida",
  "Criteria must be finite": "Los criterios deben ser finitos",
  "Select explicit Equipment compositions":
    "Selecciona composiciones explícitas de equipamiento",
  "Every set contributes needs criteria":
    "Cada conjunto aporta requiere criterios",
  "Every set contributes needs relevance criteria":
    "Cada conjunto aporta requiere criterios de relevancia",
  "A composition must divide six slots into positive parts":
    "Una composición debe dividir las seis posiciones en partes positivas",
  "The search worker stopped unexpectedly":
    "El proceso de búsqueda se detuvo inesperadamente",
  "The search session was replaced or closed":
    "La sesión de búsqueda se sustituyó o se cerró",
  "The search session was closed": "Se cerró la sesión de búsqueda",
  "This accessory search expired; generate again":
    "Esta búsqueda de accesorios ha caducado; vuelve a generar",
  "This search has no continuation": "Esta búsqueda no se puede reanudar",
  "The accessory search reached its partition-state resource limit; remaining combinations are not certified":
    "La búsqueda de accesorios alcanzó el límite de estados conservados por partición; las combinaciones restantes no están certificadas",
  "The accessory search reached its retained-result resource limit; remaining combinations are not certified":
    "La búsqueda de accesorios alcanzó el límite de resultados conservados; las combinaciones restantes no están certificadas",
  "The accessory search reached its ordering-vector resource limit; remaining combinations are not certified":
    "La búsqueda de accesorios alcanzó el límite de valores de ordenación conservados; las combinaciones restantes no están certificadas",
  "This equipment search expired; generate again":
    "Esta búsqueda de equipos ha caducado; vuelve a generar",
  "The equipment search reached its partition-state resource limit; remaining combinations are not certified":
    "La búsqueda de equipos alcanzó el límite de estados conservados por partición; las combinaciones restantes no están certificadas",
  "The equipment search reached its retained-result resource limit; remaining combinations are not certified":
    "La búsqueda de equipos alcanzó el límite de resultados conservados; las combinaciones restantes no están certificadas",
  "The equipment search reached its ordering-vector resource limit; remaining combinations are not certified":
    "La búsqueda de equipos alcanzó el límite de valores de ordenación conservados; las combinaciones restantes no están certificadas",
  "The order needs more work than the ranking may do":
    "La ordenación necesita más trabajo del permitido",
  "This order needs more work than a search may do over these candidates, so the results keep the default order. Try fewer or simpler values (percentages cost far less than flat piece stats).":
    "Esta ordenación necesita más trabajo del permitido para estos candidatos, por lo que los resultados mantienen el orden predeterminado. Prueba con menos valores o con valores más sencillos (los porcentajes cuestan mucho menos que las estadísticas fijas de piezas).",
  "Profile pages support 1..25 items and offsets up to 100000":
    "Las páginas de perfiles admiten entre 1 y 25 elementos y desplazamientos de hasta 100000",
  "Concrete pages support 1..25 items":
    "Las páginas de configuraciones concretas admiten entre 1 y 25 elementos",
  "Family pages support 1..25 items":
    "Las páginas de familias admiten entre 1 y 25 elementos",
  "Concrete offset is outside this profile":
    "El desplazamiento de configuraciones concretas queda fuera de este perfil",
  "A batch must grant 1..2000000 operations":
    "Un lote debe conceder entre 1 y 2000000 operaciones",
  "Overlapping partitions or invalid count subtraction":
    "Particiones superpuestas o resta de cantidades no válida",
  "Expected an unsigned decimal string":
    "Se esperaba un decimal sin signo en forma de texto",
  "Local member overflow": "Desbordamiento de miembros locales",
  "Recovery graph lost a branch": "El grafo de recuperación perdió una rama",
  "Profile partition lost a branch": "La partición de perfiles perdió una rama",
  "A Family key is missing from the ranking table":
    "Falta una clave de familia en la tabla de ordenación",
  "A Family has no complete loadout":
    "Una familia no tiene ninguna configuración completa",
  "Canonical evaluator disagrees with Equipment Maximum":
    "El evaluador canónico no coincide con el máximo de equipamiento",
  "Canonical evaluator disagrees with Accessory Maximum":
    "El evaluador canónico no coincide con el máximo de accesorios",
  "the canonical evaluator reports issues in the build":
    "el evaluador canónico informa de problemas en la configuración",
  "an empty Equipment slot": "una posición de equipamiento vacía",
  "the Equipment composition is outside the scope":
    "la composición de equipamiento queda fuera del ámbito",
  "the canonical total is not the exact maximum":
    "el total canónico no es el máximo exacto",
  "This Ninja is not in the current catalogue":
    "Este Ninja no está en el catálogo actual",
  "This Equipment set is not in the current catalogue":
    "Este conjunto de equipamiento no está en el catálogo actual",
  "This Accessory set is not in the current catalogue":
    "Este conjunto de accesorios no está en el catálogo actual",
  "No piece of this set can be used at the allowed stages":
    "No se puede usar ninguna pieza de este conjunto en las etapas permitidas",
  "The catalogue has no candidates for this pool":
    "El catálogo no contiene candidatos para este grupo",
};

const templates: [
  RegExp,
  (match: RegExpMatchArray, language: Locale) => string,
][] = [
  [/^Reduce (.+)%$/, (m) => `Reducción de ${m[1]}%`],
  [
    /^Unknown (equipment|accessory) set (.+)$/,
    (m) =>
      `Conjunto de ${m[1] === "equipment" ? "equipamiento" : "accesorios"} desconocido: ${m[2]}`,
  ],
  [
    /^A search takes at most (\d+) criteria$/,
    (m) => `Una búsqueda admite como máximo ${m[1]} criterios`,
  ],
  [
    /^A composition divides the (\d+) slots between sets: (.+)$/,
    (m) =>
      `Una composición divide las ${m[1]} posiciones entre conjuntos: ${m[2]}`,
  ],
  [
    /^Candidate (\d+) is not a valid selection: (.+)$/,
    (m) => `El candidato ${m[1]} no es una selección válida: ${m[2]}`,
  ],
  [
    /^The (.+) slot is empty$/,
    (m, language) => `La posición ${displayLabel(m[1], language)} está vacía`,
  ],
  [
    /^(.+) is not a candidate of the (.+) slot$/,
    (m, language) =>
      `${m[1]} no es un candidato para la posición ${displayLabel(m[2], language)}`,
  ],
  [
    /^The pieces of the (.+) pair belong to two sets$/,
    (m, language) =>
      `Las piezas de la pareja de ${displayLabel(m[1], language)} pertenecen a dos conjuntos`,
  ],
  [
    /^The (.+) pair of the loadout is not an active pair of this pool$/,
    (m, language) =>
      `La pareja de ${displayLabel(m[1], language)} de la configuración no está activa entre estos candidatos`,
  ],
  [
    /^Pair bonus of (.+) does not use a canonical accessory pair$/,
    (m) =>
      `La bonificación de pareja de ${m[1]} no usa una pareja canónica de accesorios`,
  ],
  [
    /^Collection “(.+)” has no members, so there is nothing to search$/,
    (m) =>
      `La colección “${m[1]}” no tiene miembros, por lo que no hay nada que buscar`,
  ],
  [
    /^None of the (\d+) members of Collection “(.+)” can be used with the current catalogue, so there is nothing to search$/,
    (m) =>
      `Ninguno de los ${m[1]} miembros de la colección “${m[2]}” se puede usar con el catálogo actual, por lo que no hay nada que buscar`,
  ],
  [
    /^No static contribution type is registered for (.+)$/,
    (m) => `No hay un tipo de aportación estática registrado para ${m[1]}`,
  ],
  [/^Unknown stat (.+)$/, (m) => `Estadística desconocida: ${m[1]}`],
  [
    /^Contribution (.+) is outside the exact six-decimal contract$/,
    (m) =>
      `La aportación ${m[1]} queda fuera del contrato exacto de seis decimales`,
  ],
  [
    /^The work budget ran out after (\d+) of (\d+) contexts \(the work to prepare each context's gear grows with the contexts that differ in role, nature or identity effects\)\. Narrow the Ninjas, Awakenings or Natures\.$/,
    (m) =>
      `El límite de trabajo se agotó tras ${m[1]} de ${m[2]} contextos (el trabajo de preparar el equipamiento aumenta con los contextos que difieren en rol, naturaleza o efectos de identidad). Reduce la selección de Ninjas, despertares o naturalezas.`,
  ],
  [
    /^The witness disagrees with the exact search: (.+)$/,
    (m, language) =>
      `El caso obtenido no coincide con la búsqueda exacta: ${engineText(m[1], language)}`,
  ],
  [
    /^Stage (.+) is not registered for this set$/,
    (m) => `La etapa ${m[1]} no está registrada para este conjunto`,
  ],
  [
    /^Candidate (\d+): (unknown set|unknown piece|.+)$/,
    (m) =>
      `Candidato ${m[1]}: ${m[2] === "unknown set" ? "conjunto desconocido" : m[2] === "unknown piece" ? "pieza desconocida" : m[2]}`,
  ],
  [
    /^Missing (.+)$/,
    (m, language) =>
      `Falta: ${m[1]
        .split(/, | and /)
        .map((x) => displayLabel(x, language))
        .join(", ")}`,
  ],
  [/^Incompatible sets: (.+)$/, (m) => `Conjuntos incompatibles: ${m[1]}`],
  [
    /^No (\d+)-piece bonus is recorded for this stage combination$/,
    (m) =>
      `No hay una bonificación de ${m[1]} piezas registrada para esta combinación de etapas`,
  ],
];

export function engineText(
  value: string | null | undefined,
  language: Locale = locale,
): string {
  if (!value || language !== "es") return value ?? "";
  if (Object.hasOwn(messages, value)) return messages[value];
  for (const [pattern, translate] of templates) {
    const match = value.match(pattern);
    if (match) return translate(match, language);
  }
  // API errors prepend a localized category to the engine's original message.
  const colon = value.indexOf(": ");
  if (colon > 0) {
    const detail = value.slice(colon + 2);
    const translated = engineText(detail, language);
    if (translated !== detail)
      return `${value.slice(0, colon + 2)}${translated}`;
  }
  return value;
}

/** A collection's own name is preserved, even if it resembles a translatable UI label. */
export function sourceLabel(value: string, language: Locale = locale): string {
  if (language !== "es") return value;
  const labels: Record<string, string> = {
    "All Ninjas": "Todos los Ninjas",
    "All Equipment": "Todo el equipamiento",
    "All Accessories": "Todos los accesorios",
    "Frozen pool": "Grupo de candidatos fijado",
  };
  if (Object.hasOwn(labels, value)) return labels[value];
  return value.replace(/^Collection: /, "Colección: ");
}

export function scopeLabel(value: string, language: Locale = locale): string {
  if (language !== "es") return value;
  // Parse the known DTO grammar before splitting: collection names may themselves contain " · ".
  const ninja = value.match(
    /^Ninjas (.*?) · Equipment (.*?) \((.*?)\) · Accessories (.*?) · (Active Pairs|All complete loadouts) · (Set bonuses|Total Accessories) · (Any valid combination|Every set contributes)$/,
  );
  if (ninja)
    return `Ninjas ${sourceLabel(ninja[1], language)} · Equipamiento ${sourceLabel(ninja[2], language)} (${ninja[3]}) · Accesorios ${sourceLabel(ninja[4], language)} · ${[ninja[5], ninja[6], ninja[7]].map((part) => uiText(part, language)).join(" · ")}`;
  const gear = value.match(
    /^(.*?) · (All compositions|Standard compositions|Selected compositions: .+|Active Pairs · (?:Set bonuses|Total Accessories) · (?:Any valid combination|Every set contributes to the selected criteria))$/,
  );
  if (gear)
    return `${sourceLabel(gear[1], language)} · ${scopeLabel(gear[2], language)}`;
  return value
    .split(" · ")
    .map((part) => {
      const source = part.match(
        /^(Ninjas|Equipment|Accessories) (All Ninjas|All Equipment|All Accessories|Collection: .+|Frozen pool)(.*)$/,
      );
      if (source)
        return `${uiText(source[1], language)} ${sourceLabel(source[2], language)}${source[3]}`;
      const compositions = part.match(/^(?:Selected )?[Cc]ompositions: (.+)$/);
      if (compositions)
        return `Composiciones seleccionadas: ${compositions[1]}`;
      return sourceLabel(part, language) !== part
        ? sourceLabel(part, language)
        : uiText(part, language);
    })
    .join(" · ");
}

/** Generated provenance labels: preserve entity names, translate only known final fragments. */
export function contributionLabel(
  value: string,
  language: Locale = locale,
): string {
  if (language !== "es") return value;
  return value
    .replace(
      / · Talent · (Base|Awakening \d+)$/,
      (_, stage: string) => ` · Talento · ${displayLabel(stage, language)}`,
    )
    .replace(/ · Normal attack$/, " · Ataque normal")
    .replace(/ · Skill (skill:.+)$/, (_, id: string) => ` · Habilidad ${id}`)
    .replace(
      / (Force|Chakra|Agility|Power) pair$/,
      (_, family: string) =>
        ` Pareja de ${displayLabel(family, language).toLowerCase()}`,
    )
    .replace(
      / · (Talent|Skill|Normal Attack)( Awakening (\d+))?$/,
      (_, kind: string, awakening: string | undefined, number: string) =>
        ` · ${displayLabel(kind, language)}${awakening ? ` · Despertar ${number}` : ""}`,
    )
    .replace(
      /(\d+)-piece( bonus)?$/,
      (_, number: string, bonus: string | undefined) =>
        `${bonus ? "Bonificación de " : ""}${number} piezas`,
    );
}
