//! Compile only the active build into rules for the two-round PvP scenario.
use crate::formation::MemberEvaluation;
use domain::*;
use serde::Serialize;
use serde_json::{Value as V, json};
use std::collections::{BTreeMap, BTreeSet};
mod original;
pub(crate) use original::{skill_section, strike as original_strike};

// Confirmed corrections to ambiguous wording in legacy installed packs.
#[derive(serde::Deserialize)]
pub(crate) struct CatalogueCorrections {
    pub all_enemy_skills: BTreeSet<String>,
    stat_aliases: Vec<StatAlias>,
}
#[derive(serde::Deserialize)]
struct StatAlias {
    set: String,
    part: String,
    phase: String,
    from: String,
    to: String,
}
pub(crate) static CORRECTIONS: std::sync::LazyLock<CatalogueCorrections> =
    std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!(
            "../../../data/reference/pvp-catalogue-corrections.json"
        ))
        .expect("checked PvP catalogue corrections")
    });

#[derive(Default, Debug, Serialize)]
pub struct Program {
    pub gender: Option<Gender>,
    pub character_groups: Vec<GroupId>,
    pub rules: Vec<Rule>,
    pub pending: BTreeSet<String>,
    pub skill_target: Option<V>,
    pub awake_target: Option<V>,
    pub normal_target: Option<V>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Rule {
    pub key: String,
    pub source: String,
    pub phase: String,
    pub action: String,
    pub identity: String,
    pub label: String,
    pub target: V,
    pub chance: Option<f64>,
    pub shared: bool,
    pub turns: Option<u64>,
    pub magnitude: f64,
    pub modifiers: BTreeMap<String, f64>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub uncapped_stats: BTreeSet<String>,
    pub removable: Option<bool>,
    pub buff: bool,
    pub control: bool,
    pub periodic: bool,
    pub basis: Option<DamageBasis>,
    pub condition: Option<String>,
    pub icon: Option<String>,
    pub description: Option<String>,
}
fn text<'a>(v: &'a V, keys: &[&str]) -> &'a str {
    keys.iter().find_map(|k| v[*k].as_str()).unwrap_or("")
}
fn number(v: &V, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|k| v[*k].as_f64())
}
fn values(v: &V) -> impl Iterator<Item = &V> {
    v.as_array().into_iter().flatten()
}
pub(crate) fn document(extra: &Extensions) -> V {
    extra
        .get("documented_mechanics_json")
        .and_then(|v| v.as_str())
        .and_then(|s| serde_json::from_str(s).ok())
        .unwrap_or_default()
}
fn phase(trigger: &str, origin: &str) -> Option<&'static str> {
    match trigger {
        "ON_SKILL"
        | "ON_SKILL_RELEASE"
        | "SKILL_ACTIVATION"
        | "AFTER_SKILL"
        | "AFTER_PRECEDING_SKILL_FULLY_RESOLVES"
        | "AFTER_PRECEDING_SKILL_FULLY_RESOLVED"
        | "AFTER_RELEASING_SKILL"
        | "AFTER_USING_SKILL" => Some(if origin == "gear" {
            "equipment"
        } else {
            "skill"
        }),
        "ON_ATTACKED"
        | "ON_BEING_ATTACKED"
        | "AFTER_BEING_ATTACKED"
        | "AFTER_SOURCE_IS_ATTACKED"
        | "AFTER_ATTACKED"
        | "AFTER_QUALIFYING_ATTACK_RECEIVED"
        | "AFTER_QUALIFYING_RECEIVED_ATTACK" => Some(if origin == "gear" {
            "hitGear"
        } else {
            "hitTalent"
        }),
        "AFTER_ATTACK" => Some("afterAttack"),
        "ON_NORMAL_ATTACK" | "ON_ATTACK" | "NORMAL_ATTACK_ACTIVATION" => Some("normal"),
        _ => None,
    }
}
fn selector(src: &V) -> V {
    let random = &src["random_selectors"][0];
    let ranked = &src["ranked_selectors"][0];
    let s = src
        .as_str()
        .unwrap_or_else(|| text(src, &["side", "source_target_side", "team", "pool"]));
    let side = match s {
        "SELF_AND_ALLY"
        | "SELF_AND_SURVIVING_VALID_ALLIES"
        | "ALLIES"
        | "OWN_TEAM"
        | "ALL_ALLIES"
        | "RANDOM_ALLIES" => "ALLY",
        "ENEMIES" | "ALL_ENEMIES" | "RANDOM_ENEMIES" => "ENEMY",
        "WEARER" => "SELF",
        _ => s,
    };
    let mut t = src.clone();
    if !t.is_object() {
        t = json!({});
    }
    t["side"] = json!(side);
    t["quantity"] = json!(
        number(
            src,
            &["quantity", "count", "target_count", "requested_count"]
        )
        .or_else(|| number(random, &["quantity"]))
        .or_else(|| (!ranked.is_null()).then_some(1.0))
        .or_else(|| number(src, &["random_count"]))
    );
    t["include_self"] = json!(
        ["include_self", "include_wearer", "self_eligible"]
            .iter()
            .find_map(|s| src[*s].as_bool())
            .unwrap_or(src["self_excluded_explicit"] != true)
    );
    if let Some(role) = src["role"].as_str() {
        t["roles"] = json!([role]);
    }
    if src["roles_raw"].is_array() {
        t["roles"] = src["roles_raw"].clone();
    }
    let sel = text(src, &["selection", "selector", "kind"]);
    if sel == "ENEMIES_HIT_BY_TRIGGERING_SKILL" {
        t["hit_targets"] = json!(true);
    }
    if sel == "ALL_ENEMIES" {
        t["side"] = json!("ENEMY");
    }
    if side == "ENEMY_AND_ALLY" && random["side"] == "ENEMY" {
        t["side"] = json!("ENEMY");
    }
    if sel.contains("HIGHEST") || sel.contains("LOWEST") {
        t["ranking_key"] = json!(src["ranking_key"].as_str().unwrap_or(sel));
    }
    if src["natures"].is_null() {
        t["natures"] = src
            .get("chakra_natures")
            .unwrap_or(&src["nature_union"])
            .clone();
    }
    if sel.contains("UNKNOWN") || sel.contains("UNSPECIFIED") {
        t["selector"] = json!("UNSPECIFIED");
    }
    if matches!(sel, "ATTACKER" | "TRIGGERING_ATTACKER") {
        t["side"] = json!("ATTACKER");
    }
    if !ranked.is_null() {
        t["ranking_key"] = ranked.clone();
    }
    t
}
fn concept(s: &str) -> String {
    match s {
        "Defense" | "Defence" => "defense".into(),
        "Physical Attack" => "physical_attack".into(),
        "Strategy Defense" => "strategy_defense".into(),
        "Avoid Injury Rate" | "DMG Immune Rate" => "avoid_injury".into(),
        "Assist Rate" => "aid_rate".into(),
        "Final Damage Reduction" => "final_damage_reduction".into(),
        "stat:crit_resistance" | "crit_resistance" | "Crit Resistance" => "counter_rate".into(),
        _ => s
            .trim_start_matches("stat:")
            .to_lowercase()
            .replace([' ', '-'], "_"),
    }
}
struct Source<'a> {
    stats: &'a StatCatalogue,
    origin: &'a str,
    name: String,
    key: String,
    rules: Vec<Rule>,
    pending: BTreeSet<String>,
    skill_target: Option<V>,
}
impl Source<'_> {
    fn missing(&mut self, reason: &str) {
        self.pending.insert(format!("{} · {}", self.name, reason));
    }
    fn read(&mut self, e: &V, a: &V, target: &V, trigger: &str, line: &V) {
        let kind = text(a, &["type", "kind"]);
        let Some(phase) = phase(trigger, self.origin) else {
            if !matches!(trigger, "ALWAYS" | "SOURCE_ACTIVE_TALENT" | "PASSIVE" | "") {
                self.missing(trigger);
            }
            return;
        };
        let target = selector(target);
        if matches!(
            kind,
            "DIRECT_DAMAGE" | "DISTINCT_SEQUENTIAL_SECOND_HIT" | "DEAL_DAMAGE"
        ) {
            if self.origin == "gear"
                && kind == "DEAL_DAMAGE"
                && a["damage_type"] == "NORMAL"
                && a["coefficient"].is_null()
            {
                self.missing("Secondary strike");
            }
            if self.origin != "gear"
                && target["side"] == "ENEMY"
                && (self.skill_target.is_none()
                    || target["quantity"].is_null()
                        && target["roles"].as_array().is_none_or(Vec::is_empty))
            {
                self.skill_target = Some(target);
            }
            return;
        }
        let chance = number(e, &["chance", "chance_percent"])
            .or_else(|| {
                number(
                    a,
                    &[
                        "chance_percent",
                        "base_application_chance_percent",
                        "base_chance_percent",
                    ],
                )
            })
            .or_else(|| number(&line["probabilities"][0], &["base_chance_percent"]));
        let shared = matches!(
            text(a, &["chance_scope"]),
            "SHARED_ACTIVATION" | "PER_ACTIVATION"
        ) || matches!(
            text(e, &["chance_scope"]),
            "PER_ACTIVATION" | "SHARED_ACTIVATION"
        ) || matches!(
            text(&line["probabilities"][0], &["chance_scope"]),
            "SHARED_ACTIVATION" | "PER_ACTIVATION"
        );
        let duration = number(a, &["duration_rounds", "rounds"])
            .or_else(|| number(e, &["duration_rounds"]))
            .or_else(|| number(&e["lifetime"], &["duration_rounds"]))
            .or_else(|| number(&line["durations"][0], &["rounds"]));
        let policy = text(a, &["removal_policy"]);
        let removable = match policy {
            "CLEANSABLE" | "DISPELLABLE" => Some(true),
            "UNCLEANSABLE" | "UNDISPELLABLE" => Some(false),
            _ if a["cannot_be_dispelled"] == true
                || a["cleansable"] == false
                || e["cannot_be_dispelled"] == true =>
            {
                Some(false)
            }
            _ => None,
        };
        let mut r = Rule {
            key: String::new(),
            source: self.name.clone(),
            phase: phase.into(),
            action: "apply".into(),
            identity: String::new(),
            label: String::new(),
            target,
            chance,
            shared,
            turns: duration.map(|d| d as u64),
            magnitude: 0.,
            modifiers: Default::default(),
            uncapped_stats: Default::default(),
            removable,
            buff: false,
            control: false,
            periodic: false,
            basis: None,
            condition: None,
            icon: None,
            description: None,
        };
        if text(&r.target, &["selector"]).contains("UNSPECIFIED") {
            r.condition = Some("Recipients unspecified".into());
        }
        let conditions = e.get("conditions").or(line.get("conditions"));
        if let Some(c) = conditions.filter(|v| v.as_array().is_some_and(|v| !v.is_empty())) {
            r.condition = Some(c.to_string());
        }
        match kind {
            "APPLY_STATUS" | "APPLY_DOT" | "DAMAGE_OVER_TIME" => {
                let id = text(
                    a,
                    &[
                        "status_id",
                        "canonical_status_id",
                        "application_identity",
                        "normalized_status",
                        "identity",
                    ],
                );
                let Some(def) = self.stats.status(id) else {
                    self.missing(&format!("Status {id}"));
                    return;
                };
                let explicit = number(
                    a,
                    &[
                        "magnitude",
                        "magnitude_percent",
                        "configured_magnitude_percent",
                        "source_configured_magnitude_percent",
                        "coefficient_percent",
                        "strength_percent",
                        "status_strength_percent",
                        "status_magnitude_percent",
                    ],
                );
                r.identity = def.id.clone();
                r.label = def.display_name.clone();
                r.magnitude = def.magnitude(explicit).unwrap_or_default();
                for (stat, points, cap) in def.modifiers(explicit) {
                    let key = concept(&stat.0);
                    if cap == Some(CapPolicy::CanExceedCap) {
                        r.uncapped_stats.insert(key.clone());
                    }
                    r.modifiers.insert(key, points);
                }
                r.removable = r
                    .removable
                    .or(def.removal_policy.map(|p| p == RemovalPolicy::Cleansable));
                r.control = def.is_cc();
                if r.control
                    && !e["cc_attempt"].is_null()
                    && e["cc_attempt"]["application"]["type"] != "DIRECT"
                {
                    r.condition = Some("Control check".into());
                    r.chance = r
                        .chance
                        .or(number(&e["cc_attempt"]["application"], &["base_points"]));
                }
                if let Some(help) = &def.help {
                    r.icon = help.builtin_icon.clone();
                    r.description = Some(help.description.clone());
                }
                r.periodic = def
                    .mechanics
                    .iter()
                    .any(|m| matches!(m, StatusMechanic::DamageOverTime { .. }))
                    || kind == "APPLY_DOT";
                r.basis = def.mechanics.iter().find_map(|m| {
                    if let StatusMechanic::DamageOverTime { basis, .. } = m {
                        *basis
                    } else {
                        None
                    }
                });
                r.buff = match text(a, &["status_kind"]) {
                    "BUFF" => true,
                    "DEBUFF" | "CC" => false,
                    _ => r.target["side"] != "ENEMY" && !r.control,
                };
            }
            "MODIFY_STAT" | "STAT_MODIFIERS" => {
                let v = number(a, &["value", "source_percent"]);
                let mut mods = BTreeMap::new();
                let mut insert = |s: &str, x: f64| {
                    let s = concept(s);
                    if s == "defense" {
                        mods.insert("physical_defense".into(), x);
                        mods.insert("strategy_defense".into(), x);
                    } else {
                        mods.insert(s, x);
                    }
                };
                if let Some(x) = v {
                    let x = if matches!(
                        text(a, &["operation"]),
                        "REDUCE_PERCENT_POINTS" | "DECREASE"
                    ) {
                        -x.abs()
                    } else {
                        x
                    };
                    if let Some(s) = a["stat_id"].as_str() {
                        insert(s, x);
                    }
                    for s in values(&a["concepts"]).filter_map(V::as_str) {
                        insert(s, x);
                    }
                }
                for m in values(&a["normalized_stat_modifiers"]) {
                    if let (Some(s), Some(x)) = (m["stat_id"].as_str(), m["value"].as_f64()) {
                        insert(s, x);
                        if m["cap_policy"] == "CAN_EXCEED_CAP" {
                            r.uncapped_stats.insert(concept(s));
                        }
                    }
                }
                if mods.is_empty() {
                    self.missing(if kind.is_empty() {
                        "Unspecified action"
                    } else {
                        kind
                    });
                    return;
                }
                let mut path = self.key.split('/');
                let source = path.next();
                let part = path.next_back();
                for alias in &CORRECTIONS.stat_aliases {
                    if Some(alias.set.as_str()) == source
                        && Some(alias.part.as_str()) == part
                        && alias.phase == phase
                        && let Some(value) = mods.remove(&alias.from)
                    {
                        mods.insert(alias.to.clone(), value);
                    }
                }
                r.removable = r.removable.or(Some(true));
                r.buff = mods.values().all(|v| *v >= 0.);
                r.magnitude = *mods.values().next().unwrap();
                r.label = mods
                    .keys()
                    .map(|k| k.replace('_', " "))
                    .collect::<Vec<_>>()
                    .join(" / ");
                r.identity = format!(
                    "stat:{}:{}",
                    mods.keys().cloned().collect::<Vec<_>>().join("+"),
                    if r.buff { "up" } else { "down" }
                );
                r.modifiers = mods;
                if a["cap_policy"] == "CAN_EXCEED_CAP" {
                    r.uncapped_stats.extend(r.modifiers.keys().cloned());
                }
            }
            "CLEANSE_DEBUFFS" | "DISPEL_BUFFS" | "DISPEL_BUFF" => {
                r.action = if kind == "CLEANSE_DEBUFFS" {
                    kind
                } else {
                    "DISPEL_BUFFS"
                }
                .into();
                r.identity = r.action.clone();
                r.label = if kind == "CLEANSE_DEBUFFS" {
                    "Cleanse debuffs"
                } else {
                    "Dispel buffs"
                }
                .into();
            }
            "RESTORE_FURY" | "RECOVER_FURY" | "MODIFY_FURY" => {
                let Some(n) = number(a, &["amount", "value"]) else {
                    self.missing(if kind.is_empty() {
                        "Unspecified action"
                    } else {
                        kind
                    });
                    return;
                };
                r.action = "changeFury".into();
                r.identity = "fury:change".into();
                r.label = "Fury".into();
                r.magnitude = n;
                r.turns = None;
            }
            _ => {
                self.missing(if kind.is_empty() {
                    "Unspecified action"
                } else {
                    kind
                });
                return;
            }
        }
        if r.target["ranking_key"].is_null()
            && r.target["selection"] == "RANDOM"
            && r.target["quantity"].is_null()
        {
            r.condition = Some("Random target count unspecified".into());
        }
        if !matches!(
            r.target["side"].as_str(),
            Some("ALLY" | "SELF" | "ENEMY" | "ATTACKER")
        ) {
            self.missing(&format!("{} · target", r.label));
            return;
        }
        self.rules.push(r);
    }
    fn docs(&mut self, doc: &V) {
        for line in values(doc) {
            for m in values(&line["normalized_mechanics"]) {
                let trigger = text(line, &["trigger"]);
                let t = m.get("targets").unwrap_or(&line["targets"]);
                if m["kind"] == "STAT_MODIFIERS" {
                    for v in values(&m["modifiers"]) {
                        let mut a = v.clone();
                        a["kind"] = json!("STAT_MODIFIERS");
                        self.read(line, &a, t, trigger, line);
                    }
                } else if m["kind"] == "FURY_RESTORATION"
                    && m["amounts"].as_array().is_some_and(|v| v.len() == 2)
                {
                    for (i, side) in ["SELF", "ALLY"].iter().enumerate() {
                        self.read(
                            line,
                            &json!({"kind":"RESTORE_FURY","amount":m["amounts"][i]}),
                            &json!({"side":side,"include_self":false}),
                            trigger,
                            line,
                        );
                    }
                } else {
                    self.read(line, m, t, trigger, line);
                }
            }
        }
        for e in values(&doc["mechanics"])
            .chain(values(&doc["effects"]))
            .chain(values(&doc["conditional_plan"]))
        {
            if self.origin == "gear" && crate::hit::gear::supports(e) {
                continue;
            }
            if self.origin == "gear"
                && e["kind"] == "DEAL_DAMAGE"
                && phase(text(e, &["trigger", "normalized_trigger"]), "gear") == Some("hitGear")
            {
                self.missing("Damage after receiving an attack");
                continue;
            }
            let mut action = e.clone();
            if text(e, &["kind", "type"]).is_empty() {
                if e["canonical_status_id"].is_string() || e["status_id"].is_string() {
                    action["kind"] = json!("APPLY_STATUS");
                } else if let Some(s) = e["normalized_effect_stat"].as_str() {
                    action["kind"] = json!("MODIFY_STAT");
                    action["stat_id"] = json!(s);
                    action["value"] = e["strength_percent"].clone();
                } else if e["normalized_action"] == "REMOVE_NEGATIVE_EFFECTS" {
                    action["kind"] = json!("CLEANSE_DEBUFFS");
                }
            }
            let t = e
                .get("target")
                .or(e.get("normalized_selector"))
                .unwrap_or(&V::Null);
            let mut selected = selector(t);
            if selected["quantity"].is_null() && e["count"].is_number() {
                selected["quantity"] = e["count"].clone();
            }
            if action["kind"].is_null()
                && action["type"].is_null()
                && (action["damage_basis"].is_string()
                    || action["strategy_attack_percent"].is_number())
            {
                action["kind"] = json!("SECONDARY_STRIKE");
            }
            self.read(
                e,
                &action,
                &selected,
                text(e, &["trigger", "normalized_trigger"]),
                &V::Null,
            );
        }
    }
    fn finish(mut self, out: &mut Program, effects: &[Effect], extra: &Extensions) {
        self.docs(&document(extra));
        // Reconcile equivalent documentary and typed rows within this bonus/ability only.
        let documented = self.rules.clone();
        let mut matched = BTreeSet::new();
        for effect in effects {
            if effect.trigger == "ALWAYS" {
                continue;
            }
            let e = serde_json::to_value(effect).expect("serializable effect");
            for a in values(&e["actions"]) {
                let start = self.rules.len();
                self.read(&e, a, &e["target"], &effect.trigger, &V::Null);
                if self.rules.len() == start {
                    continue;
                }
                let r = self.rules.last().unwrap();
                if let Some((i, _)) = documented.iter().enumerate().find(|(i, d)| {
                    !matched.contains(i)
                        && d.phase == r.phase
                        && d.identity == r.identity
                        && d.target["side"] == r.target["side"]
                        && d.target["quantity"] == r.target["quantity"]
                        && d.target["roles"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .map(|v| {
                                v.as_str()
                                    .unwrap_or("")
                                    .to_ascii_uppercase()
                                    .replace("SUPPORTER", "SUPPORT")
                            })
                            .eq(r.target["roles"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .map(|v| v.as_str().unwrap_or("").to_ascii_uppercase()))
                }) {
                    matched.insert(i);
                    let typed = self.rules.pop().unwrap();
                    let d = &mut self.rules[i];
                    d.chance = d.chance.or(typed.chance);
                    d.shared |= typed.shared;
                    d.turns = d.turns.or(typed.turns);
                    d.condition = d.condition.take().or(typed.condition);
                    d.target = typed.target;
                }
            }
        }
        for (i, r) in self.rules.iter_mut().enumerate() {
            r.key = format!("{}/{}", self.key, i);
        }
        out.rules.extend(self.rules);
        out.pending.extend(self.pending);
        if self.origin == "skill" {
            out.skill_target = self.skill_target;
        } else if self.origin == "normal" {
            out.normal_target = self.skill_target;
        }
    }
}

pub fn compile(
    ninja: &NinjaDefinition,
    member: &MemberEvaluation,
    stage: &Stage,
    stats: &StatCatalogue,
) -> Program {
    let mut out = Program {
        gender: ninja.gender,
        character_groups: ninja.character_group_ids.clone(),
        ..Program::default()
    };
    let source = |origin, key: String, name: String| Source {
        stats,
        origin,
        key,
        name,
        rules: vec![],
        pending: BTreeSet::new(),
        skill_target: None,
    };
    if !member.actor.is_main_character
        && let Some(n) = &member.ninja
    {
        let mut talent = source(
            "talent",
            ninja.id.0.clone() + "/talent",
            ninja.talent.name.clone(),
        );
        if document(&ninja.talent.extra).is_null()
            && let Some(s) = &ninja.talent.original_text
        {
            talent.original(&s.text);
        }
        talent.finish(&mut out, &n.resolved.effects, &ninja.talent.extra);
        let level = |s: &Stage| s.0.trim_start_matches("AW").parse::<u32>().unwrap_or(0);
        for aw in &ninja.talent_awakenings {
            if level(&aw.stage) > level(stage) {
                continue;
            }
            if aw.operations.iter().all(|op|matches!(op,AwakeningOperation::AddEffectGroup{effects,..} if effects.is_empty())) && let Some(t)=&aw.original_text {
                let mut src=source("talent",format!("{}/{}",ninja.id.0,aw.stage.0),format!("{} · {}",ninja.talent.name,aw.stage.0));
                src.original(&t.text);src.finish(&mut out,&[],&aw.extra);
            }
        }
        if let Some(skill) = n.resolved.skills.first() {
            let mut src = source("skill", skill.id.clone(), skill.name.clone());
            if document(&skill.extra).is_null()
                && skill.effects.iter().all(|e| e.cc_attempt.is_some())
                && let Some(t) = &skill.original_text
            {
                src.original(&t.text);
            }
            src.finish(&mut out, &skill.effects, &skill.extra);
            for aw in &skill.awakenings {
                for op in &aw.operations {
                    if let AwakeningOperation::PatchSkill { payload } = op
                        && let Some(t) = payload.get("patch").and_then(|p| p.get("target"))
                    {
                        out.awake_target = Some(selector(t));
                    }
                }
            }
        }
        if let Some(skill) = &n.resolved.normal_attack {
            let mut src = source("normal", skill.id.clone(), skill.name.clone());
            if document(&skill.extra).is_null()
                && skill.effects.is_empty()
                && let Some(t) = &skill.original_text
            {
                src.original(&t.text);
            }
            src.finish(&mut out, &skill.effects, &skill.extra);
        }
    }
    let mut bonus = |id: &ContentId,
                     stage: &Stage,
                     part: String,
                     effects: &[Effect],
                     extra: &Extensions,
                     original: Option<&str>| {
        let name =
            id.0.split(':')
                .next_back()
                .unwrap_or(&id.0)
                .replace('_', " ");
        let mut src = source(
            "gear",
            format!("{}/{}/{part}", id.0, stage.0),
            format!("{name} · {} · {part}", stage.0),
        );
        if document(extra).is_null()
            && effects.iter().all(|e| e.trigger == "ALWAYS")
            && let Some(s) = original
        {
            src.original(s);
        }
        src.finish(&mut out, effects, extra);
    };
    if let Some(eq) = &member.equipment {
        for b in &eq.active_bonuses {
            bonus(
                &b.set_id,
                &b.bonus.stage,
                format!("{} pcs", b.bonus.required_pieces),
                &b.bonus.effects,
                &b.bonus.extra,
                b.bonus.source_text.as_deref(),
            );
        }
    }
    if let Some(acc) = &member.accessories {
        for p in &acc.pairs {
            if let (Some(id), Some(b)) = (&p.set_id, &p.bonus) {
                bonus(
                    id,
                    &b.stage,
                    format!("{:?} pair", b.category),
                    &b.effects,
                    &b.extra,
                    b.source_text.as_deref(),
                );
            }
        }
        if let (Some(id), Some(b)) = (&acc.full_set.set_id, &acc.full_set.bonus) {
            bonus(
                id,
                &b.stage,
                format!("{} pcs", b.required_pieces),
                &b.effects,
                &b.extra,
                b.source_text.as_deref(),
            );
        }
    }
    out
}
