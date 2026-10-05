//! Order Results of the Ninja Generator through the application: the order never changes what is
//! valid, a session answers one order (its key says which), Apply order searches again over the
//! frozen query and pools of the current results, and Profiles and Concrete Builds keep their
//! canonical navigation. The ranking itself is proven against complete enumeration in
//! `crates/engine/tests/ninja_generator_sort.rs`.
use application::{
    candidate_source::*, catalogue::*, collections, desktop::reference_catalogue,
    ninja_generator as ng, search_session::ComputeGate, user_data::*,
};
use domain::*;
use engine::sort_order::{SortDirection, SortKey, SortTarget};
use serde_json::{Value, json};
use std::sync::Arc;

const NATSU: &str = "ninja:natsu_dragneel";
const NEZUKO: &str = "ninja:kamado_nezuko";

fn snapshot() -> Arc<CatalogueSnapshot> {
    let mut r = InMemoryCatalogue::default();
    import_catalogue(&mut r, &reference_catalogue().unwrap()).unwrap();
    Arc::new(r.snapshot().unwrap().unwrap())
}
fn id(text: &str) -> ContentId {
    ContentId(text.into())
}
fn slot() -> ng::NinjaSearches {
    ng::NinjaSearches::new("ninja", Arc::new(ComputeGate::default()))
}
/// The query as the screen sends it: sources, not explicit pools.
fn sourced(ninjas: &[&str], criteria: Value) -> ng::SourcedQuery {
    serde_json::from_value(json!({
        "ninjas": {"source": {"type": "ALL"}, "roles": [], "manual": ninjas,
                   "awakenings": ["BASE"], "natures": ["NONE", "FIRE"]},
        "compositions": [[6], [4, 2]],
        "accessory_scope": "ACTIVE_PAIRS",
        "accessory_source": "TOTAL_ACCESSORY",
        "accessory_relevance": "ANY_VALID",
        "match_mode": "ALL",
        "criteria": criteria
    }))
    .unwrap()
}
fn resolved(snapshot: &CatalogueSnapshot, ninjas: &[&str], criteria: Value) -> ng::ResolvedQuery {
    ng::resolve_query(
        snapshot,
        &InMemoryUserData::default(),
        &sourced(ninjas, criteria),
    )
    .unwrap()
}
/// Stats of the reference catalogue the Ninja Generator can sort by, one (stat, type) each.
fn sortable(snapshot: &CatalogueSnapshot) -> Vec<(String, String)> {
    ng::options(snapshot)
        .unwrap()
        .stats
        .iter()
        .flat_map(|s| s.kinds.iter().map(|k| (s.stat_id.clone(), k.id.clone())))
        .collect()
}
fn key(stat: &str, kind: &str, desc: bool) -> SortKey {
    SortKey {
        target: SortTarget::Stat {
            stat_id: StatId(stat.into()),
            kind: Some(kind.into()),
        },
        direction: if desc {
            SortDirection::Desc
        } else {
            SortDirection::Asc
        },
    }
}
/// What Generate decided, without how it was listed.
fn generate_view(s: &ng::SearchDto) -> Value {
    let mut ninjas: Vec<Value> = s
        .ninjas
        .iter()
        .map(|n| serde_json::to_value(n).unwrap())
        .collect();
    ninjas.sort_by_key(|n| n["ninja_id"].to_string());
    json!({"ninjas": ninjas, "preflight": s.preflight, "dimensions": s.dimensions, "work": s.work})
}
fn page(slot: &ng::NinjaSearches, session: &str, ninja: &str) -> Vec<ng::BuildFamilyDto> {
    ng::families_ranked(
        slot,
        ng::PageRequest {
            session_id: session.into(),
            ninja_id: id(ninja),
            offset: 0,
            limit: 25,
        },
    )
    .unwrap()
}
fn number(text: &Option<String>) -> Option<f64> {
    text.as_ref().map(|t| {
        t.trim_end_matches('%')
            .replace([',', '+'], "")
            .parse()
            .unwrap()
    })
}

#[test]
fn zero_keys_is_the_default_search_and_its_session_key_is_the_one_searches_always_had() {
    let snap = snapshot();
    let plain_slot = slot();
    let plain = ng::start_resolved(
        &plain_slot,
        snap.clone(),
        resolved(&snap, &[NATSU], json!([])),
    )
    .unwrap();
    let zero_slot = slot();
    let zero = ng::start_resolved_sorted(
        &zero_slot,
        snap.clone(),
        resolved(&snap, &[NATSU], json!([])),
        vec![],
    )
    .unwrap();
    assert_eq!(generate_view(&plain), generate_view(&zero));
    assert!(!zero.order.state.requested && zero.order.state.applied);
    assert!(zero.order.applied_sort.is_empty() && zero.ranks.is_empty());
    let query = resolved(&snap, &[NATSU], json!([])).query;
    assert_eq!(
        plain_slot.current().unwrap().key,
        serde_json::to_string(&query).unwrap()
    );
    assert_eq!(
        plain_slot.current().unwrap().key,
        ng::session_key(&query, &[]).unwrap()
    );
    // The default order carries no rank anywhere.
    let json = serde_json::to_value(&zero).unwrap();
    assert!(json.get("ranks").is_none());
    for f in page(&zero_slot, &zero.session_id, NATSU) {
        assert!(f.rank.is_none());
    }
}

#[test]
fn an_order_is_part_of_the_session_key_and_never_changes_what_is_valid() {
    let snap = snapshot();
    let query = resolved(&snap, &[NATSU, NEZUKO], json!([])).query;
    let (stat, kind) = sortable(&snap).into_iter().next().unwrap();
    let sort = vec![key(&stat, &kind, true)];
    let other = vec![key(&stat, &kind, false)];
    assert_ne!(
        ng::session_key(&query, &[]).unwrap(),
        ng::session_key(&query, &sort).unwrap()
    );
    assert_ne!(
        ng::session_key(&query, &sort).unwrap(),
        ng::session_key(&query, &other).unwrap()
    );
    let default_slot = slot();
    let default = ng::start_resolved(
        &default_slot,
        snap.clone(),
        resolved(&snap, &[NATSU, NEZUKO], json!([])),
    )
    .unwrap();
    let ranked_slot = slot();
    let ranked = ng::start_resolved_sorted(
        &ranked_slot,
        snap.clone(),
        resolved(&snap, &[NATSU, NEZUKO], json!([])),
        sort.clone(),
    )
    .unwrap();
    assert_eq!(
        ranked_slot.current().unwrap().key,
        ng::session_key(&query, &sort).unwrap()
    );
    assert!(ranked.order.state.requested && ranked.order.state.applied);
    assert_eq!(ranked.order.applied_sort, sort);
    // The answer crosses IPC as JSON: ranks are keyed by identity, values are presented text.
    let json = serde_json::to_value(&ranked).unwrap();
    assert!(json["ranks"].is_object());
    assert_eq!(json["order"]["applied"], true);
    assert_eq!(json["order"]["requested"], true);
    assert_eq!(ranked.order.labels.len(), 1);
    // Generate is identical: same identities, counts, contexts, certification and work.
    assert_eq!(generate_view(&default), generate_view(&ranked));
    for n in [NATSU, NEZUKO] {
        let a = page(&default_slot, &default.session_id, n);
        let b = page(&ranked_slot, &ranked.session_id, n);
        let by_id = |f: &[ng::BuildFamilyDto]| {
            let mut v: Vec<_> = f
                .iter()
                .map(|f| serde_json::to_value(&f.family).unwrap().to_string())
                .collect();
            v.sort();
            v
        };
        assert_eq!(by_id(&a), by_id(&b));
        // Profiles and concrete builds are canonical: the same family has the same ones.
        for family in a.iter().take(2) {
            let args = |session: &str| ng::ProfileRequest {
                session_id: session.into(),
                family_id: family.family.id,
                offset: 0,
                limit: 3,
            };
            let pa = ng::profiles(&default_slot, args(&default.session_id)).unwrap();
            let pb = ng::profiles(&ranked_slot, args(&ranked.session_id)).unwrap();
            assert_eq!(
                serde_json::to_value(&pa).unwrap(),
                serde_json::to_value(&pb).unwrap()
            );
            let concrete = |slot: &ng::NinjaSearches, session: &str| {
                ng::concrete(
                    slot,
                    ng::ConcreteRequest {
                        session_id: session.into(),
                        family_id: family.family.id,
                        profile_id: pa.items[0].id,
                        offset: ng::BigCount::zero(),
                        limit: 3,
                    },
                )
                .unwrap()
            };
            assert_eq!(
                serde_json::to_value(concrete(&default_slot, &default.session_id).items).unwrap(),
                serde_json::to_value(concrete(&ranked_slot, &ranked.session_id).items).unwrap()
            );
        }
    }
}

#[test]
fn identities_and_families_follow_the_order_in_both_directions() {
    let snap = snapshot();
    let mut checked = 0;
    let mut with_values = 0;
    for (stat, kind) in sortable(&snap).into_iter().take(6) {
        for desc in [true, false] {
            let s = slot();
            let result = ng::start_resolved_sorted(
                &s,
                snap.clone(),
                resolved(&snap, &[NATSU, NEZUKO], json!([])),
                vec![key(&stat, &kind, desc)],
            )
            .unwrap();
            assert!(result.order.state.applied, "{stat} {kind}");
            // Identities: ranked ones first; values never move against the direction; absent last.
            let mut previous: Option<f64> = None;
            let mut absent_seen = false;
            for n in &result.ninjas {
                let Some(rank) = result.ranks.get(&n.ninja_id) else {
                    continue;
                };
                assert!(rank.exact);
                match number(&rank.values[0].text) {
                    Some(v) => {
                        with_values += 1;
                        assert!(!absent_seen, "a value after an absent one");
                        if let Some(p) = previous {
                            assert!(if desc { v <= p } else { v >= p });
                        }
                        previous = Some(v)
                    }
                    None => absent_seen = true,
                }
            }
            for n in [NATSU, NEZUKO] {
                let mut previous: Option<f64> = None;
                let mut absent_seen = false;
                for f in page(&s, &result.session_id, n) {
                    let rank = f.rank.expect("an ordered Family carries its value");
                    assert!(rank.exact);
                    match number(&rank.values[0].text) {
                        Some(v) => {
                            assert!(!absent_seen);
                            if let Some(p) = previous {
                                assert!(if desc { v <= p } else { v >= p });
                            }
                            previous = Some(v)
                        }
                        None => absent_seen = true,
                    }
                }
            }
            checked += 1;
        }
    }
    assert!(checked >= 4);
    // The orders were not vacuous: some identities and Families had values.
    assert!(with_values > 0);
}

#[test]
fn apply_order_searches_the_frozen_query_and_pools_of_the_current_results() {
    let snap = snapshot();
    let mut repo = InMemoryUserData::default();
    let make = |repo: &mut InMemoryUserData,
                domain: CollectionDomain,
                name: &str,
                members: Vec<CollectionMember>| {
        let created = collections::create(&snap, repo, domain, name).unwrap();
        for m in &members {
            collections::add_member(&snap, repo, created.id, m).unwrap();
        }
        created.id
    };
    let set = |text: &str, stage: &str| CollectionMember {
        content_id: id(text),
        stage_policy: Some(StagePolicy::ExactStage {
            stage: Stage(stage.into()),
        }),
    };
    let equipment = make(
        &mut repo,
        CollectionDomain::Equipment,
        "E",
        vec![
            set("equipment_set:izanami", "BASE"),
            set("equipment_set:iron_will", "BASE"),
        ],
    );
    let mut query = sourced(&[NATSU], json!([]));
    query.equipment_candidates = CandidateSource::Collection { id: equipment };
    let resolved = ng::resolve_query(&snap, &repo, &query).unwrap();
    let frozen = resolved.query.clone();
    let s = slot();
    let first = ng::start_resolved(&s, snap.clone(), resolved).unwrap();
    let builds = s.builds();
    let (stat, kind) = sortable(&snap).into_iter().next().unwrap();

    // The Collection is gone, the form could say anything: Apply order uses neither.
    collections::delete(&mut repo, equipment).unwrap();
    let ranked = ng::apply_order(
        &s,
        ng::ApplyOrderRequest {
            session_id: first.session_id.clone(),
            sort: vec![key(&stat, &kind, true)],
        },
    )
    .unwrap();
    assert_eq!(s.builds(), builds + 1);
    assert_ne!(ranked.session_id, first.session_id);
    assert!(ranked.order.state.applied);
    assert_eq!(ranked.sources.as_ref().unwrap().equipment.members_usable, 2);
    assert_eq!(generate_view(&first), generate_view(&ranked));
    assert_eq!(
        s.current().unwrap().key,
        ng::session_key(&frozen, &[key(&stat, &kind, true)]).unwrap()
    );
    // The session it replaced is gone: its pages are never served for the new order.
    let expired = ng::families(
        &s,
        ng::PageRequest {
            session_id: first.session_id.clone(),
            ninja_id: id(NATSU),
            offset: 0,
            limit: 5,
        },
    )
    .unwrap_err();
    assert_eq!(
        expired
            .downcast_ref::<ng::NinjaGeneratorError>()
            .map(|e| e.code),
        Some("SESSION_EXPIRED")
    );
    // Another order, then Reset to default: the default listing again, key included.
    let other = ng::apply_order(
        &s,
        ng::ApplyOrderRequest {
            session_id: ranked.session_id.clone(),
            sort: vec![key(&stat, &kind, false)],
        },
    )
    .unwrap();
    assert_eq!(other.order.applied_sort, vec![key(&stat, &kind, false)]);
    let reset = ng::apply_order(
        &s,
        ng::ApplyOrderRequest {
            session_id: other.session_id.clone(),
            sort: vec![],
        },
    )
    .unwrap();
    assert!(!reset.order.state.requested && reset.ranks.is_empty());
    assert_eq!(generate_view(&first), generate_view(&reset));
    assert_eq!(
        serde_json::to_value(&first.ninjas).unwrap(),
        serde_json::to_value(&reset.ninjas).unwrap()
    );
    assert_eq!(
        s.current().unwrap().key,
        serde_json::to_string(&frozen).unwrap()
    );
    assert_eq!(
        serde_json::to_value(
            page(&s, &reset.session_id, NATSU)
                .iter()
                .map(|f| &f.family)
                .collect::<Vec<_>>()
        )
        .unwrap(),
        {
            let original = slot();
            let again = ng::start(
                &original,
                snap.clone(),
                ng::StartRequest {
                    query: frozen.clone(),
                },
            )
            .unwrap();
            serde_json::to_value(
                page(&original, &again.session_id, NATSU)
                    .iter()
                    .map(|f| &f.family)
                    .collect::<Vec<_>>(),
            )
            .unwrap()
        }
    );
    // A stale session id cannot be applied.
    let stale = ng::apply_order(
        &s,
        ng::ApplyOrderRequest {
            session_id: first.session_id,
            sort: vec![],
        },
    )
    .err()
    .unwrap();
    assert_eq!(
        stale
            .downcast_ref::<ng::NinjaGeneratorError>()
            .map(|e| e.code),
        Some("SESSION_EXPIRED")
    );
}

#[test]
fn an_invalid_order_is_refused_and_the_options_say_what_an_order_may_name() {
    let snap = snapshot();
    let options = ng::options(&snap).unwrap();
    assert_eq!(options.sort.max_keys, 4);
    let (stat, kind) = sortable(&snap).into_iter().next().unwrap();
    let s = slot();
    let five: Vec<_> = (0..5).map(|_| key(&stat, &kind, true)).collect();
    let error =
        ng::start_resolved_sorted(&s, snap.clone(), resolved(&snap, &[NATSU], json!([])), five)
            .unwrap_err();
    assert_eq!(
        error
            .downcast_ref::<ng::NinjaGeneratorError>()
            .map(|e| e.code),
        Some("INVALID_SORT")
    );
    // A refused order leaves no session behind.
    assert!(s.current().is_none());
    // The request type parses an order (and rejects an unknown field).
    let request: ng::SourcedStartRequest = serde_json::from_value(json!({
        "query": json!({
            "ninjas": {"source": {"type": "ALL"}, "roles": [], "manual": null,
                       "awakenings": ["BASE"], "natures": ["NONE"]},
            "compositions": [[6]], "accessory_scope": "ACTIVE_PAIRS",
            "accessory_source": "TOTAL_ACCESSORY", "accessory_relevance": "ANY_VALID",
            "match_mode": "ALL", "criteria": []
        }),
        "sort": [{"target": {"type": "STAT", "stat_id": stat, "kind": kind}, "direction": "DESC"}]
    }))
    .unwrap();
    assert_eq!(request.sort.len(), 1);
    assert!(
        serde_json::from_value::<ng::SourcedStartRequest>(json!({
            "query": {}, "sort": [], "surprise": 1
        }))
        .is_err()
    );
}
