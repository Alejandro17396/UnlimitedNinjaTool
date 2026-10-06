//! Manual review report of Strategic Profiles over the real package (ignored; prints only).
//!
//! `cargo test -p engine --test strategic_report -- --ignored --nocapture`
//! * `SP_FILTER="Name;Other Name"`: only those entities, with the full "Why?" detail.
//! * `SP_TIER=GUARANTEED|BASE|POTENTIAL` (default BASE).
use domain::*;
use engine::strategic::*;

fn package() -> (Vec<Content>, StatCatalogue) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/intake/package");
    let stats = serde_json::from_slice(&std::fs::read(root.join("stats.json")).unwrap()).unwrap();
    let mut files: Vec<_> = std::fs::read_dir(root.join("content"))
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort();
    let contents = files
        .iter()
        .map(|f| serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap())
        .collect();
    (contents, stats)
}

fn outcome(c: &ScoredContribution) -> String {
    let n = &c.normalization;
    match n.outcome {
        NormalizationOutcome::Scored {
            scored_value,
            shrunk_percentile,
            ratio_to_median,
            band_by_percentile,
            band_by_ratio,
            robust_outlier,
            ..
        } => format!(
            "scored {scored_value} · q' {shrunk_percentile:.2} ({}) · ratio {ratio_to_median:.2} ({}){}{}",
            band_by_percentile.label(),
            band_by_ratio.label(),
            n.template
                .map(|t| format!(" · template {:?} {}", t.kind, t.baseline))
                .unwrap_or_default(),
            if robust_outlier { " · outlier" } else { "" }
        ),
        NormalizationOutcome::AtOrBelowTemplate { baseline } => {
            format!("at or below template {baseline}")
        }
        NormalizationOutcome::RareCapability => format!("rare capability (n = {})", n.n),
    }
}

fn detail(p: &EntityProfile) {
    for r in &p.profiles {
        let profile = r.profile.label();
        for a in &r.axes {
            for c in &a.contributions {
                println!(
                    "    {profile:<12} {:<28} {:>6} {:<11} {} | {}",
                    a.axis.label(),
                    c.value,
                    c.band.label(),
                    c.population,
                    outcome(c)
                );
            }
        }
        for c in &r.rare_capabilities {
            println!(
                "    {profile:<12} RARE {} {} | {}",
                c.key.axis.label(),
                c.value,
                c.population
            );
        }
        for c in &r.counters {
            let coverage = c.coverage.as_ref().map(|cov| {
                cov.entries
                    .iter()
                    .map(|e| format!("{}/{} of {}", e.neutralized, e.n, e.label))
                    .collect::<Vec<_>>()
                    .join("; ")
            });
            println!(
                "    {profile:<12} COUNTER {} {} {} | {}{}",
                c.contribution.key.axis.label(),
                c.contribution.value,
                c.contribution.band.label(),
                c.contribution.population,
                coverage
                    .map(|c| format!(" | neutralizes {c}"))
                    .unwrap_or_default()
            );
        }
        for a in &r.categorical_counters {
            println!(
                "    {profile:<12} COUNTER {} {:?}",
                a.axis.label(),
                a.signal
            );
        }
        for ch in r
            .channels
            .iter()
            .filter(|c| c.band > Band::None || !c.unverified_axes.is_empty())
        {
            println!(
                "    {profile:<12} CHANNEL {:?} {} {:?} unverified {:?}",
                ch.channel,
                ch.band.label(),
                ch.axes,
                ch.unverified_axes
            );
        }
        for a in &r.capabilities {
            println!(
                "    {profile:<12} CAPABILITY {} {:?} {:?}",
                a.axis.label(),
                a.signal,
                a.availability.level
            );
        }
        for a in &r.penalties {
            println!("    {profile:<12} PENALTY {} {:?}", a.axis.label(), a.value);
        }
    }
    for c in &p.secondary {
        println!(
            "    Tempo        {} {} {}",
            c.key.axis.label(),
            c.value,
            c.band.label()
        );
    }
    for t in p.carrier.totals.iter().filter(|t| t.parts.len() > 1) {
        let parts: Vec<String> = t
            .parts
            .iter()
            .map(|part| format!("{:+} {}", part.value, part.scope.label()))
            .collect();
        println!(
            "    CARRIER {} {}{} = {}",
            t.stat_id,
            t.best,
            if t.best_natures.is_empty() {
                String::new()
            } else {
                format!(" (with {:?}; otherwise {})", t.best_natures, t.guaranteed)
            },
            parts.join(" ")
        );
    }
    if let Some(h) = &p.hybrid {
        println!("    HYBRID {}", h.label);
    }
    for n in &p.not_evaluated {
        println!(
            "    NOT EVALUATED {:?} {} {}",
            n.reason,
            n.location,
            n.text
                .chars()
                .take(110)
                .collect::<String>()
                .replace('\n', " | ")
        );
    }
}

#[test]
#[ignore]
fn strategic_report() {
    let (contents, stats) = package();
    let index = StrategicIndex::build(
        &StrategicCatalogue::from_contents(&contents, &stats),
        DiscoveryStage::Max,
        StrategicConfig::default(),
    );
    let filter = std::env::var("SP_FILTER").unwrap_or_default();
    let tier = match std::env::var("SP_TIER").as_deref() {
        Ok("GUARANTEED") => Tier::Guaranteed,
        Ok("POTENTIAL") => Tier::Potential,
        _ => Tier::Base,
    };
    println!(
        "Strategic Profiles · stage MAX · tier {tier:?} · skipped {:?}",
        index.skipped()
    );
    let mut profiles = index.profiles(&ProfileRequest {
        tier,
        ..Default::default()
    });
    profiles.sort_by(|a, b| (a.entity.kind, &a.entity.name).cmp(&(b.entity.kind, &b.entity.name)));
    for p in &profiles {
        if !filter.is_empty() && !filter.split(';').any(|f| p.entity.name == f) {
            continue;
        }
        let line: Vec<String> = p
            .profiles
            .iter()
            .map(|r| {
                format!(
                    "{}: {}{}",
                    r.profile.label(),
                    r.band.label(),
                    r.shape
                        .as_ref()
                        .map(|s| format!(
                            " ({:?}: {})",
                            s.kind,
                            s.axes
                                .iter()
                                .map(|a| a.label())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ))
                        .unwrap_or_default()
                )
            })
            .collect();
        println!(
            "{:<9} {:<30} {:<11} | {}",
            format!("{:?}", p.entity.kind),
            p.entity.name,
            p.stage.0,
            line.join(" | ")
        );
        if !filter.is_empty() {
            detail(p);
        }
    }
    // Summary.
    let mut reasons = std::collections::BTreeMap::new();
    for e in index.entities() {
        for n in &e.not_evaluated {
            *reasons
                .entry((format!("{:?}", e.entity.kind), format!("{:?}", n.reason)))
                .or_insert(0) += 1;
        }
    }
    println!("SUMMARY not evaluated {reasons:?}");
    println!(
        "SUMMARY atoms {} populations {} (rare {})",
        index
            .entities()
            .iter()
            .map(|e| e.atoms.len())
            .sum::<usize>(),
        index.populations().count(),
        index
            .populations()
            .filter(|p| p.stats.n <= index.config().normalization.rare_max_contributors)
            .count()
    );
    hybrid_summary(&profiles);
    // High+ axes whose best value is exactly the median of its population (ratio 1.0).
    let mut at_median: std::collections::BTreeMap<String, usize> = Default::default();
    for p in &profiles {
        for r in &p.profiles {
            for a in r.axes.iter().filter(|a| a.band >= Band::High) {
                let c = &a.contributions[0];
                if c.normalization.template.is_none()
                    && (c.value - c.normalization.population_median).abs() < 1e-9
                {
                    *at_median
                        .entry(format!("{:?} {}", p.entity.kind, c.population))
                        .or_default() += 1;
                }
            }
        }
    }
    println!("SUMMARY High+ axes at exactly their population median: {at_median:#?}");
    // What-if (information only, defaults unchanged).
    let what_if = |label: &str, config: StrategicConfig| {
        let other = StrategicIndex::build(
            &StrategicCatalogue::from_contents(&contents, &stats),
            DiscoveryStage::Max,
            config,
        );
        let ps = other.profiles(&ProfileRequest {
            tier,
            ..Default::default()
        });
        let count = |k: EntityKind| {
            ps.iter()
                .filter(|p| p.entity.kind == k && p.hybrid.is_some())
                .count()
        };
        println!(
            "SUMMARY what-if {label}: hybrids Ninja {} Equipment {} Accessory {}",
            count(EntityKind::Ninja),
            count(EntityKind::Equipment),
            count(EntityKind::Accessory)
        );
    };
    what_if(
        "hybrid label at Very High",
        StrategicConfig {
            hybrid_min_band: Band::VeryHigh,
            ..Default::default()
        },
    );
}

/// Hybrids (two or more profiles at `hybrid_min_band`) by entity kind and by combination, and
/// which axes carry each High+ profile: a sanity check of how easily a profile reaches High.
fn hybrid_summary(profiles: &[EntityProfile]) {
    use std::collections::BTreeMap;
    let kinds = [
        EntityKind::Ninja,
        EntityKind::Equipment,
        EntityKind::Accessory,
    ];
    for kind in kinds {
        let of_kind: Vec<_> = profiles.iter().filter(|p| p.entity.kind == kind).collect();
        let hybrids: Vec<_> = of_kind.iter().filter(|p| p.hybrid.is_some()).collect();
        println!(
            "SUMMARY hybrids {kind:?}: {} / {}",
            hybrids.len(),
            of_kind.len()
        );
        let mut combos: BTreeMap<String, usize> = BTreeMap::new();
        for p in &hybrids {
            *combos
                .entry(p.hybrid.as_ref().unwrap().label.clone())
                .or_default() += 1;
        }
        for (combo, n) in &combos {
            println!("SUMMARY   {combo}: {n}");
        }
        for profile in StrategicProfile::ALL {
            let mut bands: BTreeMap<&str, usize> = BTreeMap::new();
            let mut peaks: BTreeMap<String, usize> = BTreeMap::new();
            for p in &of_kind {
                let r = p.profile(profile);
                *bands.entry(r.band.label()).or_default() += 1;
                if r.band >= Band::High {
                    let peak = r.axes.first().unwrap();
                    let c = &peak.contributions[0];
                    *peaks
                        .entry(format!(
                            "{} {}{}",
                            peak.axis.label(),
                            c.population
                                .split(" · ")
                                .skip(1)
                                .collect::<Vec<_>>()
                                .join(" · "),
                            if r.breadth_lift { " (+breadth)" } else { "" }
                        ))
                        .or_default() += 1;
                }
            }
            println!("SUMMARY   {} bands {bands:?}", profile.label());
            let mut peaks: Vec<_> = peaks.into_iter().collect();
            peaks.sort_by_key(|p| std::cmp::Reverse(p.1));
            for (peak, n) in peaks.iter().take(6) {
                println!("SUMMARY     High+ peak {n:>3} × {peak}");
            }
        }
    }
}
