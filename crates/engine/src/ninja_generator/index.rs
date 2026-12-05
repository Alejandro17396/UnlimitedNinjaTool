use super::domain::{DomainData, State};
use super::*;
use ::domain::ManualNinjaBuild;
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

/// A recoverable coverage graph. Counts skip whole branches, including astronomical ones.
#[derive(Clone)]
pub(crate) struct DomainIndex {
    data: Arc<DomainData>,
    allowed: Option<Arc<BTreeSet<ContributionVector>>>,
    signature: Option<ProfileSignature>,
    memo: HashMap<(usize, State), BigCount>,
}
impl DomainIndex {
    pub fn new(
        data: Arc<DomainData>,
        allowed: Option<Arc<BTreeSet<ContributionVector>>>,
        signature: Option<ProfileSignature>,
    ) -> Self {
        Self {
            data,
            allowed,
            signature,
            memo: HashMap::new(),
        }
    }
    fn permitted(&self, set: usize, atom: Option<usize>) -> bool {
        let Some(signature) = &self.signature else {
            return true;
        };
        let expected = signature
            .sets
            .iter()
            .find(|s| s.set_id == self.data.set_ids[set]);
        match (expected, atom) {
            (None, None) => true,
            (Some(s), Some(a)) => s == &self.data.sets[set][a].mechanical,
            _ => false,
        }
    }
    fn possible(&self, set: usize, state: &State) -> bool {
        self.allowed.as_ref().is_none_or(|allowed| {
            allowed.iter().any(|v| {
                v.iter().enumerate().all(|(i, n)| {
                    n.units as i128
                        >= state.vector[i].units as i128 + self.data.suffix_min[set][i] as i128
                        && n.units as i128
                            <= state.vector[i].units as i128 + self.data.suffix_max[set][i] as i128
                })
            })
        })
    }
    pub fn ways(&mut self, set: usize, state: &State, budget: &mut Budget) -> Result<BigCount> {
        if !self.possible(set, state) {
            return Ok(BigCount::zero());
        }
        if set == self.data.sets.len() {
            return Ok(
                if self.data.final_state(state)
                    && self
                        .allowed
                        .as_ref()
                        .is_none_or(|a| a.contains(&state.vector))
                {
                    BigCount::one()
                } else {
                    BigCount::zero()
                },
            );
        }
        let mut key_state = state.clone();
        if self.allowed.is_none() {
            key_state.vector = zero(self.data.width)
        }
        let key = (set, key_state);
        if let Some(n) = self.memo.get(&key) {
            return Ok(n.clone());
        }
        budget.step(1)?;
        let mut n = BigCount::zero();
        if self.permitted(set, None) {
            n.add(&self.ways(set + 1, state, budget)?)
        }
        for i in 0..self.data.sets[set].len() {
            if !self.permitted(set, Some(i)) {
                continue;
            }
            let Some(after) = self.data.after(state, &self.data.sets[set][i])? else {
                continue;
            };
            budget.step(2)?;
            let members = BigCount::from_usize(self.data.sets[set][i].members.len());
            n.add(&self.ways(set + 1, &after, budget)?.product(&members));
        }
        if self.memo.len() >= 1_000_000 {
            return Err(error(
                "WORK_LIMIT_EXCEEDED",
                "This recovery graph reached its retained-state budget",
            ));
        }
        self.memo.insert(key, n.clone());
        Ok(n)
    }
    pub fn count(&mut self, budget: &mut Budget) -> Result<BigCount> {
        self.ways(0, &self.data.initial(), budget)
    }
    pub fn unrank(
        &mut self,
        mut rank: BigCount,
        budget: &mut Budget,
    ) -> Result<Vec<(usize, usize)>> {
        if rank >= self.count(budget)? {
            return Err(error(
                "INVALID_OFFSET",
                "Concrete offset is outside this profile",
            ));
        }
        let mut state = self.data.initial();
        let mut choices = vec![];
        for set in 0..self.data.sets.len() {
            if self.permitted(set, None) {
                let n = self.ways(set + 1, &state, budget)?;
                if rank < n {
                    choices.push((usize::MAX, 0));
                    continue;
                }
                rank.subtract(&n)?;
            }
            let mut found = false;
            for i in 0..self.data.sets[set].len() {
                if !self.permitted(set, Some(i)) {
                    continue;
                }
                let Some(after) = self.data.after(&state, &self.data.sets[set][i])? else {
                    continue;
                };
                let n = self.ways(set + 1, &after, budget)?;
                let branch = n.product(&BigCount::from_usize(self.data.sets[set][i].members.len()));
                if rank < branch {
                    let (member, r) = rank.div_rem(&n);
                    let member: usize = member
                        .decimal()
                        .parse()
                        .map_err(|_| error("INDEX_INVARIANT", "Local member overflow"))?;
                    choices.push((i, member));
                    rank = r;
                    state = after;
                    found = true;
                    break;
                }
                rank.subtract(&branch)?;
            }
            if !found {
                return Err(error("INDEX_INVARIANT", "Recovery graph lost a branch"));
            }
        }
        Ok(choices)
    }
}
#[derive(Clone)]
pub(crate) struct ProfileIndex {
    original: DomainIndex,
    known: Vec<(DomainProfile, DomainIndex)>,
    covered: BigCount,
    finished: bool,
}
impl ProfileIndex {
    fn new(data: Arc<DomainData>, allowed: Option<Arc<BTreeSet<ContributionVector>>>) -> Self {
        Self {
            original: DomainIndex::new(data, allowed, None),
            known: vec![],
            covered: BigCount::zero(),
            finished: false,
        }
    }
    fn remaining(
        &mut self,
        set: usize,
        state: &State,
        prefix: &[(usize, usize)],
        budget: &mut Budget,
    ) -> Result<BigCount> {
        let mut n = self.original.ways(set, state, budget)?;
        for (_, index) in &mut self.known {
            if prefix
                .iter()
                .enumerate()
                .all(|(s, (a, _))| index.permitted(s, (*a != usize::MAX).then_some(*a)))
            {
                n.subtract(&index.ways(set, state, budget)?)?
            }
        }
        Ok(n)
    }
    fn next(&mut self, budget: &mut Budget) -> Result<bool> {
        if self.finished {
            return Ok(false);
        }
        if self.original.count(budget)? == self.covered {
            self.finished = true;
            return Ok(false);
        }
        if self.known.len() >= 2048
            || self.original.memo.len()
                + self
                    .known
                    .iter()
                    .map(|(_, index)| index.memo.len())
                    .sum::<usize>()
                >= 1_000_000
        {
            return Err(error(
                "WORK_LIMIT_EXCEEDED",
                "This lazy family index reached its retained-profile/state budget",
            ));
        }
        let data = self.original.data.clone();
        let mut state = data.initial();
        let mut choices = vec![];
        if self.remaining(0, &state, &choices, budget)?.is_zero() {
            self.finished = true;
            return Ok(false);
        }
        for set in 0..data.sets.len() {
            choices.push((usize::MAX, 0));
            if !self.remaining(set + 1, &state, &choices, budget)?.is_zero() {
                continue;
            }
            choices.pop();
            let mut found = false;
            for (i, atom) in data.sets[set].iter().enumerate() {
                let Some(after) = data.after(&state, atom)? else {
                    continue;
                };
                choices.push((i, 0));
                if !self.remaining(set + 1, &after, &choices, budget)?.is_zero() {
                    state = after;
                    found = true;
                    break;
                }
                choices.pop();
            }
            if !found {
                return Err(error("INDEX_INVARIANT", "Profile partition lost a branch"));
            }
        }
        let signature = data.profile(&choices)?;
        let mut index = DomainIndex::new(
            data,
            Some(Arc::new(BTreeSet::from([state.vector.clone()]))),
            Some(signature.clone()),
        );
        let concrete_count = index.count(budget)?;
        if self.original.memo.len()
            + self.known.iter().map(|(_, i)| i.memo.len()).sum::<usize>()
            + index.memo.len()
            > 1_000_000
        {
            return Err(error(
                "WORK_LIMIT_EXCEEDED",
                "This lazy family index reached its retained-state budget",
            ));
        }
        self.covered.add(&concrete_count);
        self.known.push((
            DomainProfile {
                signature,
                contributions: state.vector,
                concrete_count,
            },
            index,
        ));
        Ok(true)
    }
    fn ensure(&mut self, i: usize, budget: &mut Budget) -> Result<bool> {
        while self.known.len() <= i {
            if !self.next(budget)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct CombinedProfile {
    pub id: usize,
    pub context: ::domain::ProfileNinja,
    pub baseline: ContributionVector,
    pub equipment: DomainProfile,
    pub accessories: DomainProfile,
    pub total: ContributionVector,
    pub concrete_count: BigCount,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct ProfilePage {
    pub offset: usize,
    pub items: Vec<CombinedProfile>,
    pub count: CertifiedCount,
    pub has_more: bool,
    pub issue: Option<String>,
    pub work: Work,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConcretePage {
    pub offset: BigCount,
    pub items: Vec<ManualNinjaBuild>,
    pub count: CertifiedCount,
    pub has_more: bool,
    pub work: Work,
}
// A published family may be opened long after the worker has moved on. All
// families of one wearer class share one backing store. Under memory pressure
// an unopened family keeps only its selector and a handle to temporary storage.
type Domains = (Arc<DomainData>, Arc<DomainData>);
type Allowed = Option<Arc<BTreeSet<ContributionVector>>>;

enum StoredDomains {
    Resident(Domains),
    Archived {
        file: std::fs::File,
        equipment: std::sync::Weak<DomainData>,
        accessories: std::sync::Weak<DomainData>,
    },
}

pub(super) struct RecoveryDomains(std::sync::Mutex<StoredDomains>);

impl RecoveryDomains {
    pub fn new(e: Arc<DomainData>, a: Arc<DomainData>) -> Self {
        Self(std::sync::Mutex::new(StoredDomains::Resident((e, a))))
    }

    pub fn archive(&self) -> Result<()> {
        use std::io::{BufWriter, Write};
        let mut state = self.0.lock().unwrap();
        let StoredDomains::Resident((e, a)) = &*state else {
            return Ok(());
        };
        let mut file = tempfile::tempfile().map_err(storage_error)?;
        let mut writer = BufWriter::new(&mut file);
        serde_json::to_writer(&mut writer, &(e.as_ref(), a.as_ref())).map_err(storage_error)?;
        writer.flush().map_err(storage_error)?;
        drop(writer);
        *state = StoredDomains::Archived {
            file,
            equipment: Arc::downgrade(e),
            accessories: Arc::downgrade(a),
        };
        Ok(())
    }

    pub fn load(&self) -> Result<Domains> {
        use std::io::{BufReader, Seek};
        let mut state = self.0.lock().unwrap();
        match &mut *state {
            StoredDomains::Resident(pair) => Ok(pair.clone()),
            StoredDomains::Archived {
                file,
                equipment,
                accessories,
            } => {
                if let (Some(e), Some(a)) = (equipment.upgrade(), accessories.upgrade()) {
                    return Ok((e, a));
                }
                file.rewind().map_err(storage_error)?;
                let (e, a): (DomainData, DomainData) =
                    serde_json::from_reader(BufReader::new(file)).map_err(storage_error)?;
                let pair = (Arc::new(e), Arc::new(a));
                *equipment = Arc::downgrade(&pair.0);
                *accessories = Arc::downgrade(&pair.1);
                Ok(pair)
            }
        }
    }
}

fn storage_error(err: impl std::fmt::Display) -> NinjaGeneratorError {
    error(
        "TEMP_STORAGE_ERROR",
        format!("Cannot access temporary search storage: {err}"),
    )
}

#[derive(Clone)]
pub(super) struct FamilyIndex {
    domains: Arc<RecoveryDomains>,
    equipment: Allowed,
    accessories: Allowed,
    opened: Option<Box<CombinedIndex>>,
}
impl FamilyIndex {
    pub fn new(domains: Arc<RecoveryDomains>, equipment: Allowed, accessories: Allowed) -> Self {
        Self {
            domains,
            equipment,
            accessories,
            opened: None,
        }
    }

    pub fn open(&mut self) -> Result<&mut CombinedIndex> {
        if self.opened.is_none() {
            let (e, a) = self.domains.load()?;
            self.opened = Some(Box::new(CombinedIndex::new_shared(
                e,
                a,
                self.equipment.clone(),
                self.accessories.clone(),
            )));
        }
        Ok(self.opened.as_deref_mut().unwrap())
    }

    pub fn retained_states(&self) -> usize {
        self.opened
            .as_ref()
            .map_or(0, |index| index.retained_states())
    }
}

#[derive(Clone)]
pub(crate) struct CombinedIndex {
    equipment: ProfileIndex,
    accessories: ProfileIndex,
    pairs: Vec<(usize, usize)>,
    cursor: (usize, usize),
    finished: bool,
}
impl CombinedIndex {
    pub fn retained_states(&self) -> usize {
        self.equipment.original.memo.len()
            + self.accessories.original.memo.len()
            + self
                .equipment
                .known
                .iter()
                .chain(self.accessories.known.iter())
                .map(|(_, i)| i.memo.len())
                .sum::<usize>()
    }
    pub fn new_shared(
        e: Arc<DomainData>,
        a: Arc<DomainData>,
        ev: Option<Arc<BTreeSet<ContributionVector>>>,
        av: Option<Arc<BTreeSet<ContributionVector>>>,
    ) -> Self {
        Self {
            equipment: ProfileIndex::new(e, ev),
            accessories: ProfileIndex::new(a, av),
            pairs: vec![],
            cursor: (0, 0),
            finished: false,
        }
    }
    fn ensure(&mut self, wanted: usize, budget: &mut Budget) -> Result<()> {
        while self.pairs.len() < wanted && !self.finished {
            let (e, a) = self.cursor;
            if !self.equipment.ensure(e, budget)? {
                self.finished = true;
                break;
            }
            if self.accessories.ensure(a, budget)? {
                self.pairs.push((e, a));
                self.cursor.1 += 1
            } else {
                self.cursor = (e + 1, 0);
                if self.accessories.known.is_empty() {
                    self.finished = true
                }
            }
        }
        Ok(())
    }
    pub fn page(
        &mut self,
        context: &::domain::ProfileNinja,
        baseline: &ContributionVector,
        offset: usize,
        limit: usize,
        limits: SearchLimits,
    ) -> Result<ProfilePage> {
        if limit == 0 || limit > 25 || offset > 100_000 {
            return Err(error(
                "INVALID_PAGE",
                "Profile pages support 1..25 items and offsets up to 100000",
            ));
        }
        let mut budget = Budget::new(limits);
        let issue = match self.ensure(offset + limit + 1, &mut budget) {
            Ok(()) => None,
            Err(e) if e.code == "WORK_LIMIT_EXCEEDED" => Some(e.message),
            Err(e) => return Err(e),
        };
        let items = self
            .pairs
            .iter()
            .enumerate()
            .skip(offset)
            .take(limit)
            .map(|(id, (e, a))| {
                let equipment = self.equipment.known[*e].0.clone();
                let accessories = self.accessories.known[*a].0.clone();
                let total = add(
                    &add(baseline, &equipment.contributions)?,
                    &accessories.contributions,
                )?;
                Ok(CombinedProfile {
                    id,
                    context: context.clone(),
                    baseline: baseline.clone(),
                    concrete_count: equipment
                        .concrete_count
                        .product(&accessories.concrete_count),
                    equipment,
                    accessories,
                    total,
                })
            })
            .collect::<Result<_>>()?;
        Ok(ProfilePage {
            offset,
            items,
            count: if self.finished {
                CertifiedCount::exact(BigCount::from_usize(self.pairs.len()))
            } else if issue.is_some() {
                CertifiedCount::uncertified()
            } else {
                CertifiedCount::pending()
            },
            has_more: offset + limit < self.pairs.len() || !self.finished,
            issue,
            work: budget.work,
        })
    }
    pub fn concrete(
        &mut self,
        context: &::domain::ProfileNinja,
        id: usize,
        offset: BigCount,
        limit: usize,
        limits: SearchLimits,
    ) -> Result<ConcretePage> {
        if limit == 0 || limit > 25 {
            return Err(error("INVALID_PAGE", "Concrete pages support 1..25 items"));
        }
        let mut budget = Budget::new(limits);
        let &(e, a) = self
            .pairs
            .get(id)
            .ok_or_else(|| error("INVALID_PROFILE", "Unknown Combined Profile"))?;
        let e = &mut self.equipment.known[e];
        let a = &mut self.accessories.known[a];
        let total = e.0.concrete_count.product(&a.0.concrete_count);
        if offset >= total {
            return Err(error(
                "INVALID_OFFSET",
                "Concrete offset is outside this profile",
            ));
        }
        let mut rank = offset.clone();
        let mut items = vec![];
        for _ in 0..limit {
            if rank >= total {
                break;
            }
            let (er, ar) = rank.div_rem(&a.0.concrete_count);
            let ec = e.1.unrank(er, &mut budget)?;
            let ac = a.1.unrank(ar, &mut budget)?;
            items.push(ManualNinjaBuild {
                pvp: None,
                profile: context.clone(),
                equipment: e.1.data.materialize(&ec)?.0,
                accessories: a.1.data.materialize(&ac)?.1,
            });
            rank.add(&BigCount::one());
        }
        Ok(ConcretePage {
            offset,
            items,
            count: CertifiedCount::exact(total.clone()),
            has_more: rank < total,
            work: budget.work,
        })
    }
}
