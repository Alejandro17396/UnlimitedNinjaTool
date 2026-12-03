//! Conservative adapter for older catalogue rows that only have original English text.
//! Only simple, single-audience clauses are eligible. Unrecognized clauses remain inspectable.
use super::*;
use regex::Regex;
use std::sync::LazyLock;
static RANDOM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+) random").unwrap());
static ROUNDS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+) rounds?").unwrap());
static CHANCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\d+(?:\.\d+)?)%\s*(?:base )?(?:chance|probability|rate to)").unwrap()
});
static SIZE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\((\d+(?:\.\d+)?)%\)").unwrap());
static CHANGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(increase|decrease|reduce|raise)s? (.+?) by (\d+(?:\.\d+)?)%").unwrap()
});
static STRIKE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^attacks? (all enemies|enemies|(?:1|one) random enem(?:y|ies)|enemy (?:supporters?|assaulters?|vanguards?)(?:/(?:supporters?|assaulters?|vanguards?))*) with (?:a |an )?([0-9.%/]+)% growth rate[.!]?$").unwrap()
});
static FURY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"restores? (\d+) (?:self|own) fury[, ]+(?:and )?(\d+) (?:for|to) allies").unwrap()
});
fn n(re: &Regex, s: &str) -> Option<f64> {
    re.captures(s)?.get(1)?.as_str().parse().ok()
}
pub(crate) fn skill_section(text: &str, normal: bool) -> &str {
    // Older packs sometimes store both descriptions inside the special skill.
    let mut normal_start = None;
    let mut special_start = None;
    let mut pos = 0;
    for line in text.split_inclusive('\n') {
        match line
            .trim()
            .trim_end_matches(':')
            .to_ascii_lowercase()
            .as_str()
        {
            "normal skill" | "normal attack" => normal_start = Some(pos + line.len()),
            "special skill" => special_start = Some((pos, pos + line.len())),
            _ => {}
        }
        pos += line.len();
    }
    match (normal_start, special_start) {
        (Some(n), Some((end, sp))) if n <= end => {
            if normal {
                &text[n..end]
            } else {
                &text[sp..]
            }
        }
        _ => text,
    }
}
pub(crate) fn strike(line: &str) -> Vec<(Option<NinjaRole>, bool, bool, f64)> {
    let l = line.trim().to_ascii_lowercase();
    let Some(c) = STRIKE.captures(&l) else {
        return vec![];
    };
    let targets = &c[1];
    let rates: Vec<f64> = c[2]
        .split('/')
        .filter_map(|s| s.trim_end_matches('%').parse::<f64>().ok())
        .collect();
    if let Some(roles) = targets.strip_prefix("enemy ") {
        let roles: Vec<_> = roles
            .split('/')
            .filter_map(|s| match s.trim_end_matches('s') {
                "vanguard" => Some(NinjaRole::Vanguard),
                "supporter" => Some(NinjaRole::Support),
                "assaulter" => Some(NinjaRole::Assaulter),
                _ => None,
            })
            .collect();
        if roles.len() == rates.len() {
            return roles
                .into_iter()
                .zip(rates)
                .map(|(r, p)| (Some(r), true, false, p))
                .collect();
        }
    } else if rates.len() == 1 {
        return vec![(
            None,
            !targets.contains("random"),
            targets == "enemies",
            rates[0],
        )];
    }
    vec![]
}
fn audience(l: &str) -> Option<V> {
    let own = l.contains("self") || l.contains("caster");
    let allies = l.contains("allies") || l.contains("ally") || l.contains("allied");
    let enemy = l.contains("enemy") || l.contains("enemies");
    let side = match (enemy, allies, own) {
        (true, false, false) => "ENEMY",
        (false, true, _) => "ALLY",
        (false, false, true) => "SELF",
        _ => return None,
    };
    let mut roles = vec![];
    for (needle, code) in [
        ("support", "SUPPORT"),
        ("assaulter", "ASSAULTER"),
        ("vanguard", "VANGUARD"),
    ] {
        if l.contains(needle) {
            roles.push(code)
        }
    }
    Some(
        json!({"side":side,"roles":roles,"include_self":!l.contains("except self"),"quantity":n(&RANDOM,l),"genders": if l.contains("female"){vec!["FEMALE"]}else if l.contains("male "){vec!["MALE"]}else{vec![]}}),
    )
}
fn stat(l: &str) -> Option<&'static str> {
    [
        ("final damage reduction", "final_damage_reduction"),
        ("final damage", "final_damage"),
        ("damage rate", "damage_rate"),
        ("avoid injury", "avoid_injury"),
        ("avoid-injury", "avoid_injury"),
        ("assist rate", "aid_rate"),
        ("punch rate", "punch_rate"),
        ("control rate", "control_rate"),
        ("crit rate", "crit_rate"),
        ("physical defense", "physical_defense"),
        ("strategy defense", "strategy_defense"),
        ("defense", "defense"),
        ("defence", "defense"),
        ("attack", "attack"),
        ("speed", "speed"),
        ("dodge rate", "dodge_rate"),
        ("block rate", "block_rate"),
        ("counter rate", "counter_rate"),
        ("healing rate", "healing_rate"),
        ("cc resistance", "control_resistance"),
    ]
    .into_iter()
    .find(|(t, _)| l.contains(t))
    .map(|(_, s)| s)
}
impl Source<'_> {
    pub(super) fn original(&mut self, original: &str) {
        let original = skill_section(original, self.origin == "normal");
        for line in original.lines().flat_map(|l| l.split(". ")) {
            let l = line.trim().to_lowercase();
            if l.is_empty() || l.contains(':') || l.starts_with('[') {
                continue;
            }
            let reaction = l.starts_with("after being attacked")
                || l.starts_with("after getting hit")
                || l.starts_with("after be attacked")
                || l.starts_with("after attacked")
                || l.starts_with("after being hit");
            let trigger = if self.origin == "gear"
                && (l.contains("after skill")
                    || l.contains("after releasing")
                    || l.contains("after using skill")
                    || l.contains("after release skill"))
            {
                "AFTER_SKILL"
            } else if reaction {
                "ON_ATTACKED"
            } else if self.origin == "skill" {
                "ON_SKILL"
            } else if self.origin == "normal" {
                "ON_NORMAL_ATTACK"
            } else {
                continue;
            };
            let before = self.rules.len();
            let strikes = strike(&l);
            if let Some((_, all, unspecified, _)) = strikes.first() {
                let roles: Vec<_> = strikes.iter().filter_map(|(r, _, _, _)| *r).collect();
                self.skill_target = Some(
                    json!({"side":"ENEMY","roles":roles,"quantity":if *all{None}else{Some(1)},"unspecified":unspecified}),
                );
                continue;
            }
            if l.contains(" if ")
                || l.contains("when ")
                || l.contains(" or ")
                || l.contains("depending")
            {
                self.missing(line);
                continue;
            }
            if let Some(c) = FURY.captures(&l) {
                for (i, side) in [(1, "SELF"), (2, "ALLY")] {
                    self.read(
                        &V::Null,
                        &json!({"type":"RESTORE_FURY","amount":c[i].parse::<u64>().unwrap()}),
                        &json!({"side":side,"include_self":false}),
                        trigger,
                        &V::Null,
                    );
                }
                continue;
            }
            let Some(mut t) = audience(&l) else {
                if l.contains(' ') && (l.contains('%') || l.contains("state") || reaction) {
                    self.missing(line);
                }
                continue;
            };
            if l.contains("highest") || l.contains("lowest") {
                t["ranking_key"] = json!(line);
                t["quantity"] = json!(1);
            }
            let e = json!({"chance":n(&CHANCE,&l),"duration_rounds":n(&ROUNDS,&l),"cannot_be_dispelled":l.contains("uncleansable") || l.contains("cannot be dispelled")});
            if l.contains("dispel") || l.contains("cleanse") {
                let cleanses = l.contains("debuff")
                    && (l.contains("dispels ") || l.contains("dispel ") || l.contains("cleanse"));
                let dispels = !cleanses
                    && l.contains("buff")
                    && (l.contains("dispels ") || l.contains("dispel "));
                if cleanses || dispels {
                    self.read(
                        &e,
                        &json!({"type":if cleanses{"CLEANSE_DEBUFFS"}else{"DISPEL_BUFFS"}}),
                        &t,
                        trigger,
                        &V::Null,
                    );
                    continue;
                }
            }
            if let Some(c) = CHANGE.captures(&l)
                && c.get(0).is_some_and(|m| !l[m.end()..].contains('%'))
            {
                let mut mods = vec![];
                for field in c[2].split(" and ") {
                    if let Some(s) = stat(field) {
                        mods.push(s);
                    }
                }
                if !mods.is_empty() {
                    let op = if matches!(&c[1], "decrease" | "reduce") {
                        "DECREASE"
                    } else {
                        "INCREASE"
                    };
                    self.read(&e,&json!({"type":"STAT_MODIFIERS","concepts":mods,"source_percent":c[3].parse::<f64>().unwrap(),"operation":op}),&t,trigger,&V::Null);
                    continue;
                }
            }
            if [
                "enter", "inflict", "apply", "applies", "gain", "puts ", "put ",
            ]
            .iter()
            .any(|w| l.contains(w))
            {
                let mut found = vec![];
                for d in &self.stats.statuses {
                    let names = std::iter::once(d.display_name.as_str())
                        .chain(d.aliases.iter().map(String::as_str));
                    if let Some(len) = names
                        .map(|s| s.to_lowercase())
                        .map(|s| s.trim_end_matches(" state").to_owned())
                        .filter(|s| s.len() > 3 && l.contains(s))
                        .map(|s| s.len())
                        .max()
                    {
                        found.push((len, d.id.clone()));
                    }
                }
                found.sort_by_key(|(len, _)| std::cmp::Reverse(*len));
                if ROUNDS.find_iter(&l).count() <= 1
                    && !l.contains(", and ")
                    && found.len() == 1
                    && let Some((_, id)) = found.first()
                {
                    self.read(
                        &e,
                        &json!({"type":"APPLY_STATUS","status_id":id,"magnitude":n(&SIZE,&l)}),
                        &t,
                        trigger,
                        &V::Null,
                    );
                }
            }
            if self.rules.len() == before {
                self.missing(line);
            }
        }
    }
}
