//! Bounded monotone capability closure and atomic finite resource traces.
//!
//! Capabilities are abstract prerequisites, not produced physical objects.
//! This is not a planner, a conservation model, or a recipe system.

use std::collections::{BTreeMap, BTreeSet};

pub const MAX_CAPABILITIES: usize = 128;
pub const MAX_RULES: usize = 256;
pub const MAX_PROCESSES: usize = 256;
pub const MAX_RESOURCES: usize = 128;
pub const MAX_TRACE: usize = 1024;
pub const MAX_TERMS: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: u32,
    pub requires: Vec<u32>,
    pub provides: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Term {
    pub resource: u32,
    pub quantity: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Process {
    pub id: u32,
    pub requires: Vec<u32>,
    pub consumes: Vec<Term>,
    pub produces: Vec<Term>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario {
    pub capabilities: Vec<u32>,
    pub initial: Vec<u32>,
    pub rules: Vec<Rule>,
    pub resources: Vec<(u32, u64)>,
    pub processes: Vec<Process>,
    pub trace: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    BudgetExceeded(&'static str),
    Duplicate(&'static str, u32),
    Unknown(&'static str, u32),
    ZeroQuantity(u32),
    MissingCapability { process: u32, capability: u32 },
    Insufficient { process: u32, resource: u32 },
    Overflow { process: u32, resource: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub reachable: BTreeSet<u32>,
    /// First rule establishing each noninitial capability.
    pub justification: BTreeMap<u32, u32>,
    pub resources: BTreeMap<u32, u64>,
}

fn limit(len: usize, max: usize, label: &'static str) -> Result<(), Error> {
    if len > max {
        Err(Error::BudgetExceeded(label))
    } else {
        Ok(())
    }
}

fn unique(
    ids: impl IntoIterator<Item = u32>,
    label: &'static str,
) -> Result<BTreeSet<u32>, Error> {
    let mut set = BTreeSet::new();
    for id in ids {
        if !set.insert(id) {
            return Err(Error::Duplicate(label, id));
        }
    }
    Ok(set)
}

fn refs(ids: &[u32], known: &BTreeSet<u32>, label: &'static str) -> Result<(), Error> {
    limit(ids.len(), MAX_TERMS, label)?;
    for id in unique(ids.iter().copied(), label)? {
        if !known.contains(&id) {
            return Err(Error::Unknown(label, id));
        }
    }
    Ok(())
}

fn terms(values: &[Term], known: &BTreeSet<u32>, label: &'static str) -> Result<(), Error> {
    limit(values.len(), MAX_TERMS, label)?;
    unique(values.iter().map(|t| t.resource), label)?;
    for t in values {
        if !known.contains(&t.resource) {
            return Err(Error::Unknown(label, t.resource));
        }
        if t.quantity == 0 {
            return Err(Error::ZeroQuantity(t.resource));
        }
    }
    Ok(())
}

impl Scenario {
    pub fn evaluate(&self) -> Result<Report, Error> {
        limit(self.capabilities.len(), MAX_CAPABILITIES, "capabilities")?;
        limit(self.initial.len(), MAX_CAPABILITIES, "initial")?;
        limit(self.rules.len(), MAX_RULES, "rules")?;
        limit(self.resources.len(), MAX_RESOURCES, "resources")?;
        limit(self.processes.len(), MAX_PROCESSES, "processes")?;
        limit(self.trace.len(), MAX_TRACE, "trace")?;
        let known = unique(self.capabilities.iter().copied(), "capabilities")?;
        let mut reachable = unique(self.initial.iter().copied(), "initial")?;
        for id in &reachable {
            if !known.contains(id) {
                return Err(Error::Unknown("initial", *id));
            }
        }
        unique(self.rules.iter().map(|r| r.id), "rules")?;
        let resource_ids = unique(self.resources.iter().map(|r| r.0), "resources")?;
        let process_ids = unique(self.processes.iter().map(|p| p.id), "processes")?;
        for rule in &self.rules {
            refs(&rule.requires, &known, "rule.requires")?;
            refs(&rule.provides, &known, "rule.provides")?;
        }
        for process in &self.processes {
            refs(&process.requires, &known, "process.requires")?;
            terms(&process.consumes, &resource_ids, "process.consumes")?;
            terms(&process.produces, &resource_ids, "process.produces")?;
        }
        for id in &self.trace {
            if !process_ids.contains(id) {
                return Err(Error::Unknown("trace", *id));
            }
        }

        let mut rules: Vec<_> = self.rules.iter().collect();
        rules.sort_unstable_by_key(|r| r.id);
        let mut justification = BTreeMap::new();
        loop {
            let before = reachable.len();
            for rule in &rules {
                if rule.requires.iter().all(|id| reachable.contains(id)) {
                    for &id in &rule.provides {
                        if reachable.insert(id) {
                            justification.insert(id, rule.id);
                        }
                    }
                }
            }
            if reachable.len() == before {
                break;
            }
        }

        let processes: BTreeMap<_, _> = self.processes.iter().map(|p| (p.id, p)).collect();
        let mut resources: BTreeMap<_, _> = self.resources.iter().copied().collect();
        for id in &self.trace {
            apply_validated(processes[id], &reachable, &mut resources)?;
        }
        Ok(Report { reachable, justification, resources })
    }
}

/// Caller has already validated unique terms and every resource reference.
/// Use a bounded candidate map so rejection cannot partially mutate the store.
fn apply_validated(
    process: &Process,
    reachable: &BTreeSet<u32>,
    resources: &mut BTreeMap<u32, u64>,
) -> Result<(), Error> {
    for &capability in &process.requires {
        if !reachable.contains(&capability) {
            return Err(Error::MissingCapability { process: process.id, capability });
        }
    }
    let mut candidate = resources.clone();
    for t in &process.consumes {
        let old = candidate[&t.resource];
        let value = old.checked_sub(t.quantity).ok_or(Error::Insufficient {
            process: process.id,
            resource: t.resource,
        })?;
        candidate.insert(t.resource, value);
    }
    for t in &process.produces {
        let old = candidate[&t.resource];
        let value = old.checked_add(t.quantity).ok_or(Error::Overflow {
            process: process.id,
            resource: t.resource,
        })?;
        candidate.insert(t.resource, value);
    }
    *resources = candidate;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenario() -> Scenario {
        Scenario {
            capabilities: vec![1, 2, 3],
            initial: vec![],
            rules: vec![
                Rule { id: 2, requires: vec![2], provides: vec![1] },
                Rule { id: 1, requires: vec![1], provides: vec![2] },
            ],
            resources: vec![(1, 3), (2, 0)],
            processes: vec![Process {
                id: 7,
                requires: vec![2],
                consumes: vec![Term { resource: 1, quantity: 2 }],
                produces: vec![Term { resource: 2, quantity: 1 }],
            }],
            trace: vec![],
        }
    }

    #[test]
    fn cycles_do_not_create_capabilities_and_seed_closes() {
        let mut s = scenario();
        assert!(s.evaluate().unwrap().reachable.is_empty());
        s.initial.push(1);
        let report = s.evaluate().unwrap();
        assert_eq!(report.reachable, BTreeSet::from([1, 2]));
        assert_eq!(report.justification, BTreeMap::from([(2, 1)]));
        s.rules.reverse();
        assert_eq!(report, s.evaluate().unwrap());
    }

    #[test]
    fn finite_trace_and_atomic_failures() {
        let mut s = scenario();
        s.initial.push(1);
        s.trace.push(7);
        let report = s.evaluate().unwrap();
        assert_eq!(report.resources, BTreeMap::from([(1, 1), (2, 1)]));
        s.trace.push(7);
        assert_eq!(s.evaluate(), Err(Error::Insufficient { process: 7, resource: 1 }));
        let mut store = BTreeMap::from([(1, 3), (2, u64::MAX)]);
        let original = store.clone();
        assert_eq!(
            apply_validated(&s.processes[0], &report.reachable, &mut store),
            Err(Error::Overflow { process: 7, resource: 2 })
        );
        assert_eq!(store, original);
        let mut store = BTreeMap::from([(1, 1), (2, 0)]);
        let original = store.clone();
        assert!(apply_validated(&s.processes[0], &report.reachable, &mut store).is_err());
        assert_eq!(store, original);
    }

    #[test]
    fn validates_references_duplicates_and_limits_before_trace() {
        let mut s = scenario();
        s.rules[0].requires.push(99);
        assert_eq!(s.evaluate(), Err(Error::Unknown("rule.requires", 99)));
        s.rules[0].requires = vec![2, 2];
        assert_eq!(s.evaluate(), Err(Error::Duplicate("rule.requires", 2)));
        s.rules[0].requires = vec![2];
        s.capabilities = (0..MAX_CAPABILITIES as u32).collect();
        assert!(s.evaluate().is_ok());
        s.capabilities.push(MAX_CAPABILITIES as u32);
        assert_eq!(s.evaluate(), Err(Error::BudgetExceeded("capabilities")));
    }
}
