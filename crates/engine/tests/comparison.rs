use domain::*;
use engine::{LedgerEntry, comparison::*};
use serde_json::json;
fn entry(value: f64, operation: Operation) -> LedgerEntry {
    LedgerEntry {
        source_id: "set:a".into(),
        source_actor_id: "a".into(),
        source_effect_id: None,
        source_piece_id: None,
        actor_id: "a".into(),
        stat_id: "stat:attack".into(),
        operation,
        value,
        stacking_rule: Some("ADDITIVE".into()),
        cap_policy: None,
    }
}
fn facts(value: f64) -> Facts {
    let mut f = Facts::new(Domain::Equipment);
    f.contribute(
        &entry(value, Operation::AddPercentPoints),
        json!({}),
        json!({}),
    );
    f
}
#[test]
fn identity_and_swap() {
    let a = facts(128.);
    let b = facts(167.);
    assert_eq!(diff(&a, &a).unwrap().numeric[0].change, Change::Unchanged);
    assert_eq!(diff(&a, &b).unwrap().numeric[0].delta, Some(39.));
    assert_eq!(diff(&b, &a).unwrap().numeric[0].delta, Some(-39.));
    let empty = Facts::new(Domain::Equipment);
    assert_eq!(diff(&empty, &a).unwrap().numeric[0].change, Change::Added);
    assert_eq!(diff(&a, &empty).unwrap().numeric[0].change, Change::Removed);
}
#[test]
fn caps_operations_context_and_unknown_never_merge() {
    let a = facts(20.);
    let mut b = facts(30.);
    b.numeric[0].key.cap_policy = Some(CapPolicy::CanExceedCap);
    assert_eq!(diff(&a, &b).unwrap().numeric.len(), 2);
    b.numeric[0].key.operation = Operation::MultiplyCurrent;
    assert!(diff(&a, &b).unwrap().numeric[1].delta.is_none());
    let mut missing = Facts::new(Domain::Equipment);
    missing.unknown_stats.push("stat:attack".into());
    assert_eq!(
        diff(&a, &missing).unwrap().numeric[0].b.state,
        State::Unknown
    );
    missing.evaluable = false;
    assert_eq!(
        diff(&a, &missing).unwrap().numeric[0].b.state,
        State::Unavailable
    );
    assert!(diff(&a, &missing).unwrap().numeric[0].delta.is_none());
    missing.domain = Domain::Accessory;
    assert!(diff(&a, &missing).is_err());
}
#[test]
fn semantic_fields_and_multiset_are_preserved() {
    let mut a = Facts::new(Domain::Equipment);
    a.effects.push(SemanticFact {
        lineage: "one".into(),
        label: "one".into(),
        semantics: json!({"chance":40,"conditions":[{"hp":50}],"actions":[{"value":20}]}),
        source: json!({}),
        reasons: vec![],
    });
    let mut b = a.clone();
    b.effects[0].semantics["chance"] = json!(60);
    let d = diff(&a, &b).unwrap();
    assert_eq!(d.effects[0].change, Change::Modified);
    assert_eq!(d.effects[0].changed_fields, vec!["chance"]);
    b = a.clone();
    b.effects.push(b.effects[0].clone());
    assert_eq!(
        diff(&a, &b)
            .unwrap()
            .effects
            .iter()
            .filter(|e| e.change == Change::Added)
            .count(),
        1
    );
    assert!(a.numeric.is_empty());
}

#[test]
fn large_flat_totals_keep_real_differences_and_ambiguous_metadata_never_produces_a_delta() {
    let mut a = Facts::new(Domain::Equipment);
    let mut b = Facts::new(Domain::Equipment);
    a.contribute(
        &entry(1_000_000_000., Operation::AddFlat),
        json!({}),
        json!({}),
    );
    b.contribute(
        &entry(1_000_000_001., Operation::AddFlat),
        json!({}),
        json!({}),
    );
    assert_eq!(diff(&a, &b).unwrap().numeric[0].delta, Some(1.));
    b.numeric[0].key.qualifiers = json!({"action_metadata":{"ambiguous_action_metadata":[{"dot_types":["a"]},{"dot_types":["b"]}]}});
    let compared = diff(&a, &b).unwrap();
    assert!(
        compared
            .numeric
            .iter()
            .filter(|r| r.key.qualifiers.get("action_metadata").is_some())
            .all(|r| r.delta.is_none() && r.b.state == State::Unknown)
    );
}

#[test]
fn certified_context_allows_known_absence_but_never_an_unknown_opponent() {
    let mut a = facts(20.);
    a.domain = Domain::Ninja;
    a.opponent = Some(OpponentScope {
        gender: None,
        role: Some(NinjaRole::Vanguard),
        nature: Some(Nature::Fire),
    });
    a.numeric[0].key.qualifiers = json!({"opponent":a.opponent});
    let mut b = Facts::new(Domain::Ninja);
    b.opponent = a.opponent;
    assert_eq!(diff(&a, &b).unwrap().numeric[0].delta, Some(-20.));
    b.opponent = None;
    let unknown = diff(&a, &b).unwrap();
    assert_eq!(unknown.numeric[0].b.state, State::Unknown);
    assert!(unknown.numeric[0].delta.is_none());
}
