import { locale, type Locale } from "./index";
import { mechanicalSpanish } from "./es-mechanical";

/** Display labels only. Never use these strings as query values, identities or sort keys. */
const labels: Record<string, string> = {
  "On Attacked": "Al recibir un ataque",
  "On Skill": "Al usar la habilidad",
  "After Skill": "Después de usar la habilidad",
  "per activation": "por activación",
  "per target": "por destinatario",
  Force: "Fuerza",
  Chakra: "Chakra",
  Agility: "Agilidad",
  Power: "Poder",
  "Physical Attack": "Ataque físico",
  "Strategy Attack": "Ataque estratégico",
  "Physical Defense": "Defensa física",
  "Strategy Defense": "Defensa estratégica",
  Speed: "Velocidad",
  HP: "HP",
  Attack: "Ataque",
  Defense: "Defensa",
  "Damage Rate": "Tasa de daño",
  "Final Damage": "Daño final",
  "Final Damage Reduction": "Reducción de daño final",
  "Avoid Injury Rate": "Tasa de evitar daño",
  "Control Rate": "Tasa de control",
  "CC Resistance": "Resistencia al control",
  "Control Resistance": "Resistencia al control",
  "Resistance to Ignore Defense": "Resistencia a ignorar defensa",
  "Reflect Resistance": "Resistencia al reflejo",
  "Attack Reduction Resistance": "Resistencia a la reducción de ataque",
  "Punch Rate": "Tasa de golpe (Punch Rate)",
  "Crit Rate": "Probabilidad de crítico",
  "Block Rate": "Probabilidad de bloqueo",
  "S.Attack": "Ataque especial",
  "Weaken Enemy Attack": "Debilitamiento del ataque enemigo",
  "Aid Rate": "Tasa de apoyo",
  "Hit Rate": "Precisión",
  "Ignore Defense": "Ignorar defensa",
  "Crit Damage": "Daño crítico",
  "Continuous Recovery": "Recuperación continua",
  "Crit Resistance": "Resistencia al crítico",
  "Final Damage Received": "Daño final recibido",
  "Physical Defense Shield": "Escudo de defensa física",
  "Strategy Defense Shield": "Escudo de defensa estratégica",
  "Resistance to Defense Shield": "Resistencia al escudo de defensa",
  "Crit Damage Resistance": "Resistencia al daño crítico",
  "DoT Damage": "Daño periódico",
  "Penetration Damage": "Daño de penetración",
  "Penetration Damage Resistance": "Resistencia al daño de penetración",
  "Special Crit": "Crítico especial",
  "Special Crit Resistance": "Resistencia al crítico especial",
  "S.Block": "Bloqueo especial",
  "Special Block Resistance": "Resistencia al bloqueo especial",
  "Counter Rate": "Probabilidad de contraataque",
  "Dodge Rate": "Probabilidad de esquiva",
  "Disable resistance": "Resistencia a la inhabilitación",
  "Seal resistance": "Resistencia al sellado",
  "S.Block damage resistance": "Resistencia al daño de bloqueo especial",
  Weapon: "Arma",
  Armor: "Armadura",
  Headband: "Banda",
  Cloak: "Capa",
  Boots: "Botas",
  Belt: "Cinturón",
  Necklace: "Collar",
  Pendant: "Colgante",
  Amulet: "Amuleto",
  Bangle: "Brazalete",
  Bracelet: "Pulsera",
  Gloves: "Guantes",
  Ring: "Anillo",
  WEAPON: "Arma",
  ARMOR: "Armadura",
  HEADBAND: "Banda",
  CLOAK: "Capa",
  BOOTS: "Botas",
  BELT: "Cinturón",
  NECKLACE: "Collar",
  PENDANT: "Colgante",
  AMULET: "Amuleto",
  BANGLE: "Brazalete",
  BRACELET: "Pulsera",
  GLOVES: "Guantes",
  RING: "Anillo",
  FORCE: "Fuerza",
  CHAKRA: "Chakra",
  AGILITY: "Agilidad",
  POWER: "Poder",
  FIRE: "Fuego",
  WATER: "Agua",
  EARTH: "Tierra",
  WIND: "Viento",
  THUNDER: "Rayo",
  NONE: "Sin naturaleza",
  Fire: "Fuego",
  Water: "Agua",
  Earth: "Tierra",
  Wind: "Viento",
  Thunder: "Rayo",
  Unassigned: "Sin naturaleza",
  SUPPORT: "Soporte",
  ASSAULTER: "Asaltante",
  VANGUARD: "Vanguardia",
  Support: "Soporte",
  Supporter: "Soporte",
  Assaulter: "Asaltante",
  Vanguard: "Vanguardia",
  MALE: "Masculino",
  FEMALE: "Femenino",
  Male: "Masculino",
  Female: "Femenino",
  TAIJUTSU: "Taijutsu",
  NINJUTSU: "Ninjutsu",
  GENJUTSU: "Genjutsu",
  Talent: "Talento",
  Skill: "Habilidad",
  "Normal Attack": "Ataque normal",
  "No awakening": "Base (sin despertar)",
  "Talent Awakening": "Despertar del talento",
  "Skill Awakening": "Despertar de la habilidad",
  "Normal Attack Awakening": "Despertar del ataque normal",
  "Role / Formation": "Rol / Formación",
  "Combat Type": "Tipo de combate",
  Rating: "Valoración",
  "Catalog Source": "Fuente del catálogo",
  "Release Year": "Año de lanzamiento",
  "Not recorded": "Sin registrar",
  "Not specified": "Sin especificar",
  "Not applicable": "No aplicable",
  "Stage not recorded": "Etapa sin registrar",
  "Can Exceed Cap": "Puede superar el límite",
  "Cannot Exceed Cap": "No puede superar el límite",
  "stacking not specified": "Acumulación sin especificar",
  ACTIVE_PAIRS: "Parejas activas",
  ALL_COMPLETE: "Todos los conjuntos completos",
  TOTAL_ACCESSORY: "Aportación total de accesorios",
  SET_BONUSES: "Bonificaciones de conjunto",
  ANY_VALID: "Cualquier combinación válida",
  EVERY_SET_CONTRIBUTES: "Cada conjunto aporta",
  Base: "Base",
  BASE: "Base",
  MAX: "Máximo",
  Max: "Máximo",
  All: "Todos",
  CURRENT: "Actual",
  Self: "Propio ninja",
  Allies: "Aliados",
  "All allies": "Todos los aliados",
  "All enemies": "Todos los enemigos",
  Enemies: "Enemigos",
  Flat: "Valor fijo",
  "Percentage points": "Puntos porcentuales",
  "Percentage points reduction": "Reducción en puntos porcentuales",
  Multiplier: "Multiplicador",
  "Full Set": "Conjunto completo",
  "Full Set / 8-piece": "Conjunto completo / 8 piezas",
  Minor: "Menor",
  Moderate: "Moderado",
  High: "Alto",
  "Very high": "Muy alto",
  Exceptional: "Excepcional",
  "Baseline / unbanded": "Referencia / sin nivel",
  Tanking: "Tanqueo",
  Damage: "Daño",
  "Anti-Control": "Anticontrol",
};

/** Finite labels and structured label fragments; arbitrary prose always falls back unchanged. */
export function displayLabel(value: string, language: Locale = locale): string {
  if (language !== "es") return value;
  if (Object.hasOwn(labels, value)) return labels[value];
  const rounds = value.match(/^(\d+) rounds?$/i);
  if (rounds) return rounds[1] + (rounds[1] === "1" ? " ronda" : " rondas");
  const enemies = value.match(/^(\d+) random enem(?:y|ies)$/i);
  if (enemies)
    return (
      enemies[1] +
      (enemies[1] === "1" ? " enemigo aleatorio" : " enemigos aleatorios")
    );
  const pair = value.match(/^(Force|Chakra|Agility|Power) pair$/);
  if (pair) return `Pareja de ${displayLabel(pair[1], language).toLowerCase()}`;
  const pieces = value.match(/^(\d+)-piece( bonus)?$/);
  if (pieces)
    return `${pieces[2] ? "Bonificación de " : ""}${pieces[1]} piezas`;
  const awakening = value.match(/^Awakening (\d+)$/);
  if (awakening) return `Despertar ${awakening[1]}`;
  const aggregate = value.match(/^(.+) (Highest|Lowest)$/);
  if (aggregate)
    return `${displayLabel(aggregate[1], language)} · ${aggregate[2] === "Highest" ? "mayor" : "menor"}`;
  // Separators in these labels are supplied by presentation DTOs, not by original game prose.
  if (value.includes(" · ")) {
    const parts = value.split(" · ");
    if (
      [
        "Skill",
        "Normal Attack",
        "Skill Awakening",
        "Normal Attack Awakening",
      ].includes(parts[0])
    ) {
      // Skill and attack names inside a generated heading remain catalogue content.
      return parts
        .map((part, i) =>
          i === 0 ||
          (i === parts.length - 1 && /^(Base|BASE|Awakening \d+)$/.test(part))
            ? displayLabel(part, language)
            : part,
        )
        .join(" · ");
    }
    return parts.map((part) => displayLabel(part, language)).join(" · ");
  }
  return value;
}

/** Only explicitly curated frontend copy. Values and backend explanations are not rewritten. */
export const interfaceSpanish: Record<string, string> = {
  ...Object.fromEntries(
    Object.entries(mechanicalSpanish).map(([key, value]) => [
      key.trim(),
      value.trim(),
    ]),
  ),
  "Select all": "Seleccionar todos",
  "Clear all": "Quitar selección",
  "No exact ranking (not certified) · listed after the ranked ones":
    "Sin orden exacto certificado · se muestra después de los resultados ordenados",
  "· Exact": "· Exacto",
  "Ninja Generator": "Generador de Ninja",
  Retry: "Reintentar",
  "Loading catalogue…": "Cargando catálogo…",
  "Complete builds · certified static contributions ·":
    "Configuraciones completas · aportaciones estáticas certificadas ·",
  "ranked Ninjas and Build Families":
    "Ninjas y familias de configuraciones ordenados",
  "canonical order": "orden canónico",
  "Query and scopes": "Consulta y ámbitos",
  "Ninja scope": "Ámbito de Ninjas",
  Role: "Rol",
  "Ninja role": "Rol del Ninja",
  "Any role": "Cualquier rol",
  "Restrict to a manual selection": "Limitar a una selección manual",
  "candidate Ninjas": "Ninjas candidatos",
  "Candidates are the Ninjas that satisfy the source, the role and the manual selection together.":
    "Los candidatos son los Ninjas que cumplen a la vez el origen, el rol y la selección manual.",
  "Nothing can be searched: no Ninja satisfies the source, the role and the manual selection together.":
    "No se puede buscar: ningún Ninja cumple a la vez el origen, el rol y la selección manual.",
  "Manual Ninja selection": "Selección manual de Ninjas",
  Awakening: "Despertar",
  Nature: "Naturaleza",
  "Unavailable contexts are excluded for each Ninja without substitution.":
    "Los contextos no disponibles se excluyen para cada Ninja, sin sustituirlos.",
  "Equipment scope": "Ámbito de equipamiento",
  "Pool:": "Candidatos:",
  candidates: "candidatos",
  "All Equipment": "Todo el equipamiento",
  "All Accessories": "Todos los accesorios",
  "Equipment relevance: AnyValid":
    "Relevancia del equipamiento: cualquier combinación válida",
  "Accessory scope": "Ámbito de accesorios",
  ActivePairs: "Parejas activas",
  AllComplete: "Todos los conjuntos completos",
  "Accessory source": "Origen de la aportación de accesorios",
  "Total Accessory": "Aportación total de accesorios",
  "Set bonuses": "Bonificaciones de conjunto",
  "Accessory relevance": "Relevancia de accesorios",
  AnyValid: "Cualquier combinación válida",
  "Every set contributes": "Cada conjunto aporta",
  "Static requirements": "Requisitos estáticos",
  Match: "Coincidencia",
  "Match requirements": "Cumplimiento de requisitos",
  ALL: "Todos",
  ANY: "Cualquiera",
  "Requirements constrain static contributions. They do not maximize or rank stats.":
    "Los requisitos limitan las aportaciones estáticas. No maximizan ni ordenan las estadísticas.",
  "Generate complete builds": "Generar configuraciones completas",
  "Computing the requested page…": "Calculando la página solicitada…",
  "Form changed. These results still use the previous query.":
    "El formulario ha cambiado. Estos resultados siguen usando la consulta anterior.",
  "Searched in: Ninjas": "Búsqueda en: Ninjas",
  "· Equipment": "· Equipamiento",
  "· Accessories": "· Accesorios",
  ". The candidates were fixed when this search started; changing a Collection does not change it.":
    ". Los candidatos se fijaron al iniciar la búsqueda; cambiar una colección no modifica esta búsqueda.",
  "Applied scope: Equipment": "Ámbito aplicado: equipamiento",
  "candidate Ninjas ·": "Ninjas candidatos ·",
  "eligible contexts ·": "contextos válidos ·",
  "baselines satisfy ·": "configuraciones iniciales cumplen ·",
  "certified universes": "universos certificados",
  "Some contexts are not certified within the search budget or precision contract. Unknown counts are not zero. Certified families remain available.":
    "Algunos contextos no se han certificado dentro del límite de búsqueda o de precisión. Las cantidades desconocidas no equivalen a cero. Las familias certificadas siguen disponibles.",
  "The requested order could not be applied:":
    "No se pudo aplicar el orden solicitado:",
  "The results are listed in the default order.":
    "Los resultados se muestran en el orden predeterminado.",
  "Ordered by": "Ordenados por",
  ". Ninja Results and Build Families are ranked; Combined Profiles and Concrete Builds keep their canonical order.":
    ". Los Ninjas y las familias de configuraciones se ordenan; los perfiles combinados y las configuraciones concretas mantienen su orden canónico.",
  "no exact ranking (a context could not be certified) and":
    "sin orden exacto (no se pudo certificar algún contexto) y",
  "listed after the ranked ones.":
    "se muestran después de los resultados ordenados.",
  "Ninja has": "Ninja tiene",
  "Ninjas have": "Ninjas tienen",
  is: "se muestra",
  are: "se muestran",
  "Result navigation": "Navegación de resultados",
  "Ninja Results": "Resultados de Ninjas",
  "· Build Families": "· Familias de configuraciones",
  "· Combined Profiles": "· Perfiles combinados",
  Profile: "Perfil",
  "· Concrete Builds": "· Configuraciones concretas",
  "with valid builds": "con configuraciones válidas",
  "Ninja Results pages": "Páginas de resultados de Ninjas",
  Previous: "Anterior",
  Page: "Página",
  Next: "Siguiente",
  "Build Families ·": "Familias de configuraciones ·",
  "Concrete Builds": "Configuraciones concretas",
  "eligible baselines satisfy": "configuraciones iniciales válidas cumplen",
  "View families": "Ver familias",
  "— Build Families": "— Familias de configuraciones",
  "Build Families are ranked by":
    "Las familias de configuraciones se ordenan por",
  ". Combined Profiles and Concrete Builds keep their canonical order.":
    ". Los perfiles combinados y las configuraciones concretas mantienen su orden canónico.",
  "Awakening:": "Despertar:",
  "· Nature:": "· Naturaleza:",
  "Equipment:": "Equipamiento:",
  "Accessories:": "Accesorios:",
  "Concrete Builds · Combined Profiles:":
    "Configuraciones concretas · Perfiles combinados:",
  "Guarantees the complete":
    "Garantiza el cumplimiento completo de la consulta",
  "query predicate. Other stats may vary.":
    "con la coincidencia indicada. Otras estadísticas pueden variar.",
  "Explore Combined Profiles": "Explorar perfiles combinados",
  "Previous families": "Familias anteriores",
  "Next families": "Familias siguientes",
  "Combined Profiles ·": "Perfiles combinados ·",
  "Count:": "Cantidad:",
  "Combined Profiles keep their canonical order: the order ranks Ninjas and Build Families only.":
    "Los perfiles combinados mantienen su orden canónico: el orden solo se aplica a Ninjas y familias de configuraciones.",
  "Equipment structure / effective bonuses":
    "Estructura del equipamiento / bonificaciones efectivas",
  "Accessory structure / bonus state":
    "Estructura de accesorios / bonificaciones activas",
  "Requirement / contribution kind": "Requisito / tipo de aportación",
  Ninja: "Ninja",
  Equipment: "Equipamiento",
  Accessories: "Accesorios",
  Total: "Total",
  "Request Concrete Builds": "Solicitar configuraciones concretas",
  "Previous profiles": "Perfiles anteriores",
  "Next profiles": "Perfiles siguientes",
  "Concrete Builds ·": "Configuraciones concretas ·",
  "Concrete Builds keep their canonical order: the order ranks Ninjas and Build Families only.":
    "Las configuraciones concretas mantienen su orden canónico: el orden solo se aplica a Ninjas y familias de configuraciones.",
  "Concrete Build": "Configuración concreta",
  "Inspect build": "Inspeccionar configuración",
  "Open in Ninja Builder": "Abrir en el constructor de Ninja",
  "Inspect build · read-only": "Inspeccionar configuración · solo lectura",
  "Close inspector": "Cerrar inspector",
  "Previous builds": "Configuraciones anteriores",
  "Next builds": "Configuraciones siguientes",
  "Replace Ninja Builder draft?":
    "¿Sustituir el borrador del constructor de Ninja?",
  ": Missing": ": Sin seleccionar",
  "Concrete Equipment": "Equipamiento concreto",
  "Concrete Accessories": "Accesorios concretos",
  "Original source": "Fuente original",
  "Mechanical Impact discovery": "Descubrimiento de impacto mecánico",
  "no contribution": "sin aportación",
  "No requirements — complete compatible builds":
    "Sin requisitos — configuraciones completas compatibles",
  "No certified Build Families found. Some counts remain uncertified.":
    "No se han encontrado familias de configuraciones certificadas. Algunas cantidades siguen sin certificar.",
  "No Ninjas with valid builds found for this query.":
    "No se han encontrado Ninjas con configuraciones válidas para esta consulta.",
  "Unknown combat type": "Tipo de combate desconocido",
  "No complete builds satisfy this query.":
    "Ninguna configuración completa cumple esta consulta.",
  "No certified families are available. This does not establish impossibility.":
    "No hay familias certificadas disponibles. Esto no demuestra que sea imposible.",
  "· set bonuses": "· bonificaciones de conjunto",
  "This copies this exact complete build into the temporary Ninja Builder draft. Saved Ninjas are unaffected.":
    "Copia esta configuración completa en el borrador temporal del constructor de Ninja. Los Ninjas guardados se mantienen.",
  "Unknown set": "Conjunto desconocido",
  "Loadout preview": "Vista previa de la configuración",
  "Build Family": "Familia de configuraciones",
  inspector: "inspector",
  "· AND ·": "· Y ·",
  "· OR ·": "· O ·",
  "· no active bonuses": "· sin bonificaciones activas",
  "Every selected contribution must be present in a coherent setup. Match controls how many must reach the minimum. HP and counters stay separate.":
    "Todas las aportaciones seleccionadas deben existir en una configuración coherente. Coincidencia indica cuántas deben alcanzar el mínimo. HP y contraataques se mantienen separados.",
  "Profiles · all contributions required":
    "Perfiles · todas las aportaciones son necesarias",
  Impact: "Impacto",
  Any: "Cualquiera",
  "Self + Allies": "Propio ninja + aliados",
  "Match ·": "Coincidencia ·",
  requirement: "requisito",
  requirements: "requisitos",
  "All (": "Todos (",
  "At least": "Al menos",
  All: "Todas",
  "contributions must exist;": "aportaciones deben existir;",
  "must reach": "deben alcanzar",
  Refine: "Afinar",
  Minimum: "Mínimo",
  Stage: "Etapa",
  Layer: "Capa",
  "Best valid layer": "Mejor capa válida",
  "Released since": "Lanzados desde",
  "Release year": "Año de lanzamiento",
  "All time": "Todas las fechas",
  Month: "Mes",
  "Release month": "Mes de lanzamiento",
  Benchmark: "Referencia",
  "Full catalogue": "Catálogo completo",
  "Selected period": "Periodo seleccionado",
  "Opponent:": "Oponente:",
  General: "General",
  "· matchups in Why?": "· enfrentamientos en ¿Por qué?",
  "ATK/DEF reference": "Referencia de ATK/DEF",
  Current: "Actual",
  "Adjusted · 25% zeros": "Ajustada · 25% de ceros",
  "Mechanical discovery scroll area": "Resultados del descubrimiento mecánico",
  "Evaluating mechanical contexts…": "Evaluando contextos mecánicos…",
  "Current stages unavailable / ambiguous / missing":
    "Etapas actuales no disponibles / ambiguas / ausentes",
  "Saved Builds supply awakening only, never Nature.":
    "Las configuraciones guardadas aportan el despertar, no la naturaleza.",
  "No Ninjas satisfy this query. You can lower Match or Minimum; every selected contribution must still exist. Check the release period too; small benchmarks can leave positive contributions unbanded.":
    "Ningún Ninja cumple esta consulta. Puedes reducir la coincidencia o el mínimo; todas las aportaciones seleccionadas deben existir. Revisa también el periodo de lanzamiento: las referencias pequeñas pueden dejar aportaciones positivas sin nivel.",
  "Why?": "¿Por qué?",
  "Open in Library →": "Abrir en biblioteca →",
  "Mechanical result pages": "Páginas de resultados mecánicos",
  "Mechanical explanation": "Explicación mecánica",
  "Select Why? to inspect the recipient, layers and opponent coverage.":
    "Selecciona ¿Por qué? para revisar el receptor, las capas y la cobertura de oponentes.",
  "Loading Mechanical Why…": "Cargando explicación mecánica…",
  of: "de",
  "or better": "o superior",
  "Build Family {number}": "Familia de configuraciones {number}",
  "Build Family #{number}": "Familia de configuraciones #{number}",
  "Concrete Build {number} inspector":
    "Inspector de la configuración concreta {number}",
  "Guarantees the complete {mode} query predicate. Other stats may vary.":
    "Garantiza la condición completa de la consulta ({mode}). Otras estadísticas pueden variar.",
};

export function uiText(english: string, language: Locale = locale): string {
  if (language !== "es") return english;
  if (!Object.hasOwn(interfaceSpanish, english.trim()))
    return displayLabel(english, language);
  const translated = interfaceSpanish[english.trim()];
  return english.replace(english.trim(), translated);
}

export function uiFormat(
  english: string,
  values: Record<string, string | number>,
  language: Locale = locale,
): string {
  return uiText(english, language).replace(
    /\{(\w+)\}/g,
    (match, key: string) => (key in values ? String(values[key]) : match),
  );
}
