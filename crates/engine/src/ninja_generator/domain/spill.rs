use super::*;

fn count(value: &str) -> Result<BigCount> {
    value.parse().map(BigCount).map_err(|_| {
        error(
            "TEMP_STORAGE_ERROR",
            "Invalid count in temporary search storage",
        )
    })
}

pub(super) fn distribution(
    data: &DomainData,
    budget: &mut Budget,
) -> Result<BTreeMap<ContributionVector, DistributionEntry>> {
    use rusqlite::{Connection, OptionalExtension, params};
    let failed = |e: rusqlite::Error| error("TEMP_STORAGE_ERROR", e.to_string());
    let json_error = |e: serde_json::Error| error("TEMP_STORAGE_ERROR", e.to_string());
    let mut db = Connection::open("").map_err(failed)?;
    db.execute_batch("PRAGMA cache_size=-4096; PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;
        CREATE TABLE frontier (state BLOB PRIMARY KEY, ways TEXT NOT NULL, path BLOB NOT NULL) WITHOUT ROWID;")
        .map_err(failed)?;
    db.execute(
        "INSERT INTO frontier VALUES (?1,'1',X'')",
        [serde_json::to_vec(&data.initial()).map_err(json_error)?],
    )
    .map_err(failed)?;
    for atoms in &data.sets {
        let coarse = coarse_choices(atoms);
        let tx = db.transaction().map_err(failed)?;
        tx.execute_batch("CREATE TABLE successor (state BLOB PRIMARY KEY, ways TEXT NOT NULL, path BLOB NOT NULL) WITHOUT ROWID;").map_err(failed)?;
        {
            let mut select = tx
                .prepare("SELECT state,ways,path FROM frontier")
                .map_err(failed)?;
            let mut rows = select.query([]).map_err(failed)?;
            let mut find = tx
                .prepare("SELECT ways FROM successor WHERE state=?1")
                .map_err(failed)?;
            let mut upsert = tx
                .prepare(
                    "INSERT INTO successor VALUES (?1,?2,?3)
                ON CONFLICT(state) DO UPDATE SET ways=excluded.ways,path=MIN(path,excluded.path)",
                )
                .map_err(failed)?;
            while let Some(row) = rows.next().map_err(failed)? {
                let state: State =
                    serde_json::from_slice(&row.get::<_, Vec<u8>>(0).map_err(failed)?)
                        .map_err(json_error)?;
                let ways = count(&row.get::<_, String>(1).map_err(failed)?)?;
                let mut path: Vec<u8> = row.get(2).map_err(failed)?;
                // Fixed-width big-endian choices preserve the canonical lexicographic
                // order used for family ids by the in-memory solver.
                let prefix = path.len();
                let mut merge = |state: &State,
                                 mut ways: BigCount,
                                 index: usize,
                                 budget: &mut Budget|
                 -> Result<()> {
                    budget.step(2)?;
                    let key = serde_json::to_vec(state).map_err(json_error)?;
                    if let Some(old) = find
                        .query_row([&key], |r| r.get::<_, String>(0))
                        .optional()
                        .map_err(failed)?
                    {
                        ways.add(&count(&old)?);
                    } else {
                        budget.step(1)?;
                    }
                    path.truncate(prefix);
                    path.extend_from_slice(&(index as u64).to_be_bytes());
                    upsert
                        .execute(params![key, ways.decimal(), path])
                        .map_err(failed)?;
                    Ok(())
                };
                merge(&state, ways.clone(), 0, budget)?;
                for (atom, count, index) in coarse.values() {
                    if let Some(next) = data.after(&state, atom)? {
                        merge(&next, ways.product(count), *index, budget)?;
                    }
                }
            }
        }
        tx.execute_batch("DROP TABLE frontier; ALTER TABLE successor RENAME TO frontier;")
            .map_err(failed)?;
        tx.commit().map_err(failed)?;
    }
    let mut output = BTreeMap::new();
    let mut select = db
        .prepare("SELECT state,ways,path FROM frontier")
        .map_err(failed)?;
    let mut rows = select.query([]).map_err(failed)?;
    while let Some(row) = rows.next().map_err(failed)? {
        budget.step(2)?;
        let state: State = serde_json::from_slice(&row.get::<_, Vec<u8>>(0).map_err(failed)?)
            .map_err(json_error)?;
        if data.final_state(&state) {
            let count = count(&row.get::<_, String>(1).map_err(failed)?)?;
            let path: Vec<u8> = row.get(2).map_err(failed)?;
            let first: Vec<_> = path
                .chunks_exact(8)
                .map(|p| u64::from_be_bytes(p.try_into().unwrap()) as usize)
                .collect();
            let entry = output
                .entry(state.vector)
                .or_insert_with(|| DistributionEntry {
                    count: BigCount::zero(),
                    first: first.clone(),
                });
            entry.count.add(&count);
            if first < entry.first {
                entry.first = first;
            }
            budget.memory(output.len())?;
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temporary_frontier_preserves_large_counts_and_the_first_path() {
        let atom = |mask| Atom {
            mask,
            vector: zero(1),
            magnitude: vec![0],
            mechanical: LocalMechanical {
                set_id: "s".into(),
                pieces: 1,
                slots: Some(mask),
                bonuses: vec![],
            },
            members: vec![vec![]; 300],
            sort: vec![],
        };
        let mut sets: Vec<_> = (0..8).map(|i| vec![atom(1 << i)]).collect();
        sets.push(vec![atom(1), atom(1)]);
        let data = DomainData {
            sets,
            set_ids: vec![],
            equipment: false,
            full: 255,
            compositions: vec![],
            width: 1,
            suffix_min: vec![],
            suffix_max: vec![],
            magnitude: vec![0],
            sort_error: None,
        };
        let run = || Budget::new(SearchLimits::default());
        let expected = super::super::distribution(&data, &mut run()).unwrap();
        let actual = super::distribution(&data, &mut run()).unwrap();
        assert_eq!(actual.len(), 1);
        let entry = &actual[&zero(1)];
        assert_eq!(entry.count.decimal(), (300_u128.pow(8) * 3).to_string());
        assert_eq!(entry.count, expected[&zero(1)].count);
        assert_eq!(entry.first, expected[&zero(1)].first);
    }
}
