//! Immutable engineering definitions and validated initial state.
use super::{profile as p, *};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeatTo {
    Body(BodyId),
    Reservoir(ReservoirId),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Supply {
    Finite(Energy),
    External,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resistor {
    pub id: BranchId,
    pub a: NodeId,
    pub b: NodeId,
    pub resistance: Resistance,
    pub heat_to: HeatTo,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub id: BranchId,
    pub a: NodeId,
    pub b: NodeId,
    pub emf: Voltage,
    pub internal_resistance: Resistance,
    pub supply: Supply,
    pub heat_to: HeatTo,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub id: BodyId,
    pub capacity: HeatCapacity,
    pub initial_temperature: AbsoluteTemperature,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reservoir {
    pub id: ReservoirId,
    pub temperature: AbsoluteTemperature,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThermalLink {
    pub id: u32,
    pub body: BodyId,
    pub to: HeatTo,
    pub conductance: ThermalConductance,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reduction {
    pub id: BlockId,
    pub resistor_ids: Vec<BranchId>,
    pub ports: Vec<NodeId>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepRequest {
    pub duration: Duration,
    pub repeat: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkshopModel {
    pub nodes: Vec<NodeId>,
    pub resistors: Vec<Resistor>,
    pub sources: Vec<Source>,
    pub bodies: Vec<Body>,
    pub reservoirs: Vec<Reservoir>,
    pub thermal_links: Vec<ThermalLink>,
    pub reductions: Vec<Reduction>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkshopState {
    time: SimulationTime,
    source_energy: BTreeMap<BranchId, Energy>,
    body_energy: BTreeMap<BodyId, Energy>,
    external_energy: Energy,
}

impl WorkshopState {
    pub const fn time(&self) -> SimulationTime { self.time }
    pub fn source_energy(&self) -> &BTreeMap<BranchId, Energy> { &self.source_energy }
    pub fn body_energy(&self) -> &BTreeMap<BodyId, Energy> { &self.body_energy }
    pub const fn external_energy(&self) -> Energy { self.external_energy }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedModel {
    model: WorkshopModel,
    steps: Vec<StepRequest>,
    state: WorkshopState,
}

impl ValidatedModel {
    pub fn model(&self) -> &WorkshopModel { &self.model }
    pub fn steps(&self) -> &[StepRequest] { &self.steps }
    pub fn initial_state(&self) -> &WorkshopState { &self.state }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationError {
    BudgetExceeded(&'static str),
    Duplicate(&'static str),
    Unknown(&'static str),
    Range(&'static str),
    Empty(&'static str),
    SelfLink,
    ReductionInvalid(&'static str),
}

use ValidationError::*;

fn cap(n: usize, max: usize, label: &'static str) -> Result<(), ValidationError> {
    if n > max { Err(BudgetExceeded(label)) } else { Ok(()) }
}

fn range(n: f64, bounds: (f64, f64), label: &'static str) -> Result<(), ValidationError> {
    if p::contains(bounds, n) { Ok(()) } else { Err(Range(label)) }
}

fn unique<T: Ord>(ids: impl IntoIterator<Item = T>, label: &'static str) -> Result<BTreeSet<T>, ValidationError> {
    let mut result = BTreeSet::new();
    for id in ids {
        if !result.insert(id) { return Err(Duplicate(label)); }
    }
    Ok(result)
}

fn exists<T: Ord>(ids: &BTreeSet<T>, id: T, label: &'static str) -> Result<(), ValidationError> {
    if ids.contains(&id) { Ok(()) } else { Err(Unknown(label)) }
}

fn heat_to(bodies: &BTreeSet<BodyId>, reservoirs: &BTreeSet<ReservoirId>, heat: HeatTo) -> Result<(), ValidationError> {
    match heat {
        HeatTo::Body(id) => exists(bodies, id, "heat body"),
        HeatTo::Reservoir(id) => exists(reservoirs, id, "heat reservoir"),
    }
}

impl WorkshopModel {
    pub fn validate(mut self, steps: Vec<StepRequest>) -> Result<ValidatedModel, ValidationError> {
        cap(self.nodes.len(), p::NODES, "nodes")?;
        cap(self.resistors.len().checked_add(self.sources.len()).ok_or(BudgetExceeded("branches"))?, p::BRANCHES, "branches")?;
        cap(self.sources.len(), p::SOURCES, "sources")?;
        cap(self.bodies.len(), p::BODIES, "bodies")?;
        cap(self.reservoirs.len(), p::RESERVOIRS, "reservoirs")?;
        cap(self.thermal_links.len(), p::THERMAL_LINKS, "thermal links")?;
        cap(self.reductions.len(), p::BLOCKS, "reductions")?;
        cap(steps.len(), p::MACRO_STEPS as usize, "steps")?;
        let mut total_ports = 0usize;
        for block in &self.reductions {
            cap(block.ports.len(), p::PORTS_PER_BLOCK, "block ports")?;
            cap(block.resistor_ids.len(), p::BRANCHES, "block resistors")?;
            total_ports = total_ports.checked_add(block.ports.len()).ok_or(BudgetExceeded("total ports"))?;
            cap(total_ports, p::TOTAL_PORTS, "total ports")?;
        }
        let nodes = unique(self.nodes.iter().copied(), "nodes")?;
        unique(self.resistors.iter().map(|r| r.id).chain(self.sources.iter().map(|s| s.id)), "branches")?;
        let bodies = unique(self.bodies.iter().map(|b| b.id), "bodies")?;
        let reservoirs = unique(self.reservoirs.iter().map(|r| r.id), "reservoirs")?;
        unique(self.thermal_links.iter().map(|l| l.id), "thermal links")?;
        unique(self.reductions.iter().map(|r| r.id), "reductions")?;
        let mut source_energy = BTreeMap::new();
        let mut body_energy = BTreeMap::new();
        for r in &self.resistors {
            exists(&nodes, r.a, "resistor node")?;
            exists(&nodes, r.b, "resistor node")?;
            range(r.resistance.get(), p::RESISTANCE, "resistance")?;
            heat_to(&bodies, &reservoirs, r.heat_to)?;
        }
        for s in &self.sources {
            exists(&nodes, s.a, "source node")?;
            exists(&nodes, s.b, "source node")?;
            range(s.emf.get(), p::EMF, "emf")?;
            range(s.internal_resistance.get(), p::RESISTANCE, "internal resistance")?;
            heat_to(&bodies, &reservoirs, s.heat_to)?;
            if let Supply::Finite(u) = s.supply {
                range(u.get(), p::STORE, "source store")?;
                source_energy.insert(s.id, u);
            }
        }
        for b in &self.bodies {
            range(b.capacity.get(), p::CAPACITY, "capacity")?;
            range(b.initial_temperature.get(), p::TEMPERATURE, "body temperature")?;
            let h = b.capacity.thermal_energy(b.initial_temperature).map_err(|_| Range("body energy"))?;
            body_energy.insert(b.id, h);
        }
        for r in &self.reservoirs {
            range(r.temperature.get(), p::TEMPERATURE, "reservoir temperature")?;
        }
        for l in &self.thermal_links {
            exists(&bodies, l.body, "thermal link body")?;
            heat_to(&bodies, &reservoirs, l.to)?;
            if l.to == HeatTo::Body(l.body) { return Err(SelfLink); }
            if l.conductance.get() != 0.0 {
                range(l.conductance.get(), p::THERMAL_CONDUCTANCE, "thermal conductance")?;
            }
        }
        self.validate_reductions()?;
        if steps.is_empty() { return Err(Empty("steps")); }
        let mut count = 0u32;
        // Count is capped before multiplying or accumulating time.
        // Given the duration cap, count also bounds total time.
        for s in &steps {
            range(s.duration.get(), p::DURATION, "duration")?;
            if s.repeat == 0 { return Err(Range("repeat")); }
            count = count.checked_add(s.repeat).ok_or(BudgetExceeded("macro steps"))?;
            if count > p::MACRO_STEPS { return Err(BudgetExceeded("macro steps")); }
        }
        self.nodes.sort_unstable();
        self.resistors.sort_unstable_by_key(|r| r.id);
        self.sources.sort_unstable_by_key(|s| s.id);
        self.bodies.sort_unstable_by_key(|b| b.id);
        self.reservoirs.sort_unstable_by_key(|r| r.id);
        self.thermal_links.sort_unstable_by_key(|l| l.id);
        self.reductions.sort_unstable_by_key(|r| r.id);
        for b in &mut self.reductions {
            b.resistor_ids.sort_unstable();
            b.ports.sort_unstable();
        }
        Ok(ValidatedModel {
            model: self,
            steps,
            state: WorkshopState {
                time: SimulationTime::new(0.0).expect("zero time"),
                source_energy,
                body_energy,
                external_energy: Energy::new(0.0).expect("zero energy"),
            },
        })
    }

    fn validate_reductions(&self) -> Result<(), ValidationError> {
        let resistors: BTreeMap<_, _> = self.resistors.iter().map(|r| (r.id, r)).collect();
        let mut used = BTreeSet::new();
        for block in &self.reductions {
            if block.ports.is_empty() || block.resistor_ids.is_empty() {
                return Err(ReductionInvalid("empty ports or resistors"));
            }
            let ports = unique(block.ports.iter().copied(), "ports")?;
            let ids = unique(block.resistor_ids.iter().copied(), "block resistors")?;
            let mut members = BTreeSet::new();
            for id in &ids {
                if !used.insert(*id) { return Err(ReductionInvalid("overlapping resistor blocks")); }
                let r = resistors.get(id).ok_or(Unknown("block resistor"))?;
                members.extend([r.a, r.b]);
            }
            if !ports.is_subset(&members) { return Err(ReductionInvalid("port outside block")); }
            let internal: BTreeSet<_> = members.difference(&ports).copied().collect();
            for r in &self.resistors {
                if !ids.contains(&r.id) && (internal.contains(&r.a) || internal.contains(&r.b)) {
                    return Err(ReductionInvalid("external resistor at internal node"));
                }
            }
            for s in &self.sources {
                if internal.contains(&s.a) || internal.contains(&s.b) {
                    return Err(ReductionInvalid("source at internal node"));
                }
            }
            let mut reached = ports;
            loop {
                let before = reached.len();
                for id in &ids {
                    let r = resistors[id];
                    if reached.contains(&r.a) || reached.contains(&r.b) {
                        reached.extend([r.a, r.b]);
                    }
                }
                if reached.len() == before { break; }
            }
            if reached != members { return Err(ReductionInvalid("internal island")); }
        }
        Ok(())
    }
}
