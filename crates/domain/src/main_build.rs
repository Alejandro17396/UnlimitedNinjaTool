use crate::*;
use serde_json::json;
use std::{collections::BTreeMap, sync::LazyLock};

pub const MAIN_MEMBER_ID: FormationMemberId = FormationMemberId(0);

/// Only values the player can set on the Main. Its role and nature are intrinsic.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MainBuild {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub portrait: Option<String>,
    pub talent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill: Option<String>,
    pub pvp: Option<Box<PvpStats>>,
    pub equipment: ManualEquipmentLoadout,
    pub accessories: ManualAccessoryLoadout,
}

impl MainBuild {
    pub fn member(&self) -> FormationMember {
        FormationMember {
            member_id: MAIN_MEMBER_ID,
            build: ManualNinjaBuild {
                profile: ProfileNinja {
                    character_id: format!("main:{}", self.talent.as_deref().unwrap_or("none"))
                        .as_str()
                        .into(),
                    nature: Nature::None,
                    awakening_stage: Stage::default(),
                    opponent: None,
                },
                pvp: self.pvp.clone(),
                equipment: self.equipment.clone(),
                accessories: self.accessories.clone(),
            },
        }
    }
}

#[derive(Deserialize)]
pub struct MainHpLoss {
    pub step: u8,
    pub stats: Vec<String>,
    pub points: i32,
    pub allies: bool,
}
#[derive(Deserialize)]
struct Modifier {
    side: Side,
    #[serde(default)]
    roles: Vec<NinjaRole>,
    stat: String,
    points: i32,
}
#[derive(Deserialize)]
struct TalentRecord {
    id: String,
    name: String,
    description: String,
    modifiers: Vec<Modifier>,
    immunities: Vec<String>,
    hp_loss: Option<MainHpLoss>,
}

static DEFINITIONS: LazyLock<BTreeMap<String, (NinjaDefinition, Option<MainHpLoss>)>> =
    LazyLock::new(|| {
        let mut records: Vec<TalentRecord> =
            serde_json::from_str(include_str!("../../../data/reference/main-talents.json"))
                .expect("bundled Main talents");
        records.push(TalentRecord {
            id: "none".into(),
            name: "—".into(),
            description: String::new(),
            modifiers: vec![],
            immunities: vec![],
            hp_loss: None,
        });
        records.into_iter().map(|record| {
        let id = format!("main:{}", record.id);
        let mut effects=Vec::new();
        let mut effect = |side: Side, roles: &[NinjaRole], action: serde_json::Value| {
            effects.push(json!({
                "id":format!("{id}:{}",effects.len()),"trigger":"ALWAYS","resolution_timing":"IMMEDIATE",
                "lifetime":{"type":"WHILE_SOURCE_ACTIVE"},"conditions":[],
                "target":{"side":side,"selection":"ALL","include_self":side==Side::Ally,"roles":roles},
                "actions":[action],"calculation_support":"FULL"
            }));
        };
        for m in record.modifiers {
            effect(m.side,&m.roles,json!({"type":"MODIFY_STAT","stat_id":format!("stat:{}",m.stat),
                "operation":if m.points < 0 {"REDUCE_PERCENT_POINTS"} else {"ADD_PERCENT_POINTS"},
                "value":m.points.abs(),"stacking_rule":"ADDITIVE"}));
        }
        for immunity in record.immunities {
            effect(Side::Self_,&[],json!({"type":"ADD_IMMUNITY","mechanic_id":format!("mechanic:{immunity}")}));
        }
        let ninja=serde_json::from_value(json!({"schema_version":"1","id":id,"name":"Main","role":"ASSAULTER",
            "talent":{"name":record.name,"effects":effects,"original_text":{"text":record.description,"language":"en","provenance":"Main talent preview"}},
            "skills":[]})).expect("valid Main definition");
        (id,(ninja,record.hp_loss))
    }).collect()
    });
pub fn main_definition(id: &ContentId) -> Option<&'static NinjaDefinition> {
    DEFINITIONS.get(&id.0).map(|d| &d.0)
}
pub fn main_hp_loss(id: &ContentId) -> Option<&'static MainHpLoss> {
    DEFINITIONS.get(&id.0)?.1.as_ref()
}

#[derive(Deserialize)]
struct MainSkillRecord {
    id: String,
    name: String,
    description: String,
    coefficient: u16,
    burn_percent: Option<u16>,
}

pub fn main_skill(id: &str) -> Option<&'static Skill> {
    static SKILLS: LazyLock<BTreeMap<String, Skill>> = LazyLock::new(|| {
        let records: Vec<MainSkillRecord> =
            serde_json::from_str(include_str!("../../../data/reference/main-skills.json"))
                .expect("bundled Main skills");
        records.into_iter().map(|record| {
            let mut skill: Skill = serde_json::from_value(json!({
                "id": record.id, "name": record.name,
                "original_text": {"text":record.description,"language":"en","provenance":"Max-level Main skill preview"},
                "effects":[{"id":format!("{}:hit",record.id),"trigger":"ON_SKILL","resolution_timing":"IMMEDIATE",
                    "lifetime":{"type":"INSTANT"},"conditions":[],
                    "target":{"side":"ENEMY","selection":"ALL","include_self":false},
                    "actions":[{"type":"DEAL_DAMAGE","basis":"PRIMARY_ATTACK","coefficient":record.coefficient,"damage_type":"NORMAL"}],
                    "calculation_support":"FULL"}]
            })).expect("valid Main skill definition");
            if let Some(percent) = record.burn_percent {
                let mut burn = skill.effects[0].clone();
                burn.id = format!("{}:burn",record.id).as_str().into();
                burn.actions = vec![serde_json::from_value(json!({"type":"APPLY_STATUS","status_id":"status:burn","duration_rounds":1,"magnitude":percent})).expect("Main burn")];
                skill.effects.push(burn);
            }
            (record.id, skill)
        }).collect()
    });
    SKILLS.get(id)
}
