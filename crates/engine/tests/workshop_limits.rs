use engine::workshop::{*, model::*, profile as p, reachability as r};

fn valid() -> WorkshopModel {
    WorkshopModel {
        nodes: vec![NodeId::new(0), NodeId::new(1)],
        resistors: vec![resistor(0, 0, 1)],
        sources: vec![],
        bodies: vec![body(0)],
        reservoirs: vec![],
        thermal_links: vec![],
        reductions: vec![],
    }
}
fn body(id: u32) -> Body {
    Body { id: BodyId::new(id), capacity: HeatCapacity::new(100.0).unwrap(),
        initial_temperature: AbsoluteTemperature::new(300.0).unwrap() }
}
fn resistor(id: u32, a: u32, b: u32) -> Resistor {
    Resistor { id: BranchId::new(id), a: NodeId::new(a), b: NodeId::new(b),
        resistance: Resistance::new(5.0).unwrap(), heat_to: HeatTo::Body(BodyId::new(0)) }
}
fn source(id: u32) -> Source {
    Source { id: BranchId::new(id), a: NodeId::new(0), b: NodeId::new(1),
        emf: Voltage::new(12.0).unwrap(), internal_resistance: Resistance::new(1.0).unwrap(),
        supply: Supply::Finite(Energy::new(0.0).unwrap()), heat_to: HeatTo::Body(BodyId::new(0)) }
}
fn steps() -> Vec<StepRequest> {
    vec![StepRequest { duration: Duration::new(1.0).unwrap(), repeat: 1 }]
}
fn assert_cap(mut model: WorkshopModel, grow: impl FnOnce(&mut WorkshopModel), label: &'static str) {
    assert!(model.clone().validate(steps()).is_ok(), "boundary {label}");
    grow(&mut model);
    assert_eq!(model.validate(steps()).unwrap_err(), ValidationError::BudgetExceeded(label));
}

#[test]
fn w0_v02_model_count_caps() {
    let mut m = valid();
    m.nodes = (0..p::NODES as u32).map(NodeId::new).collect();
    assert_cap(m, |m| m.nodes.push(NodeId::new(999)), "nodes");

    let mut m = valid();
    m.resistors = (0..(p::BRANCHES - 1) as u32).map(|id| resistor(id, 0, 1)).collect();
    m.sources = vec![source(1000)];
    assert_cap(m, |m| m.resistors.push(resistor(999, 0, 1)), "branches");

    let mut m = valid();
    m.sources = (1..=p::SOURCES as u32).map(source).collect();
    assert_cap(m, |m| m.sources.push(source(999)), "sources");

    let mut m = valid();
    m.bodies = (0..p::BODIES as u32).map(body).collect();
    assert_cap(m, |m| m.bodies.push(body(999)), "bodies");

    let make_reservoir = |id| Reservoir { id: ReservoirId::new(id), temperature: AbsoluteTemperature::new(300.0).unwrap() };
    let mut m = valid();
    m.reservoirs = (0..p::RESERVOIRS as u32).map(make_reservoir).collect();
    assert_cap(m, |m| m.reservoirs.push(make_reservoir(999)), "reservoirs");

    let link = |id| ThermalLink { id, body: BodyId::new(0), to: HeatTo::Body(BodyId::new(1)),
        conductance: ThermalConductance::new(1.0).unwrap() };
    let mut m = valid();
    m.bodies.push(body(1));
    m.thermal_links = (0..p::THERMAL_LINKS as u32).map(link).collect();
    assert_cap(m, |m| m.thermal_links.push(link(999)), "thermal links");

    let block = |id| Reduction { id: BlockId::new(id), resistor_ids: vec![BranchId::new(id)],
        ports: vec![NodeId::new(0), NodeId::new(1)] };
    let mut m = valid();
    m.resistors = (0..p::BLOCKS as u32).map(|id| resistor(id, 0, 1)).collect();
    m.reductions = (0..p::BLOCKS as u32).map(block).collect();
    assert_cap(m, |m| m.reductions.push(block(999)), "reductions");

    let mut m = valid();
    m.nodes = (0..=p::PORTS_PER_BLOCK as u32).map(NodeId::new).collect();
    m.resistors = (0..(p::PORTS_PER_BLOCK - 1) as u32).map(|id| resistor(id, id, id + 1)).collect();
    m.reductions = vec![Reduction { id: BlockId::new(0),
        resistor_ids: m.resistors.iter().map(|r| r.id).collect(),
        ports: m.nodes[..p::PORTS_PER_BLOCK].to_vec() }];
    assert_cap(m, |m| m.reductions[0].ports.push(NodeId::new(16)), "block ports");

    let mut m = valid();
    m.nodes = (0..16).map(NodeId::new).collect();
    m.resistors.clear();
    for block_id in 0..8u32 {
        let start = block_id * 15;
        let ids: Vec<_> = (0..15).map(|i| BranchId::new(start + i)).collect();
        m.resistors.extend((0..15).map(|i| resistor(start + i, i, i + 1)));
        m.reductions.push(Reduction { id: BlockId::new(block_id), resistor_ids: ids, ports: m.nodes.clone() });
    }
    assert_cap(m, |m| m.reductions.push(block(999)), "total ports");
}

#[test]
fn w0_v02_ranges_and_step_count() {
    let mut m = valid();
    m.sources.push(source(1));
    m.bodies.push(body(1));
    m.reservoirs.push(Reservoir { id: ReservoirId::new(0), temperature: AbsoluteTemperature::new(1.0).unwrap() });
    m.thermal_links.push(ThermalLink { id: 0, body: BodyId::new(0), to: HeatTo::Body(BodyId::new(1)),
        conductance: ThermalConductance::new(0.0).unwrap() });
    for upper in [false, true] {
        let edge = |bounds: (f64, f64)| if upper { bounds.1 } else { bounds.0 };
        m.resistors[0].resistance = Resistance::new(edge(p::RESISTANCE)).unwrap();
        m.sources[0].internal_resistance = Resistance::new(edge(p::RESISTANCE)).unwrap();
        m.sources[0].emf = Voltage::new(edge(p::EMF)).unwrap();
        m.sources[0].supply = Supply::Finite(Energy::new(edge(p::STORE)).unwrap());
        m.bodies[0].capacity = HeatCapacity::new(edge(p::CAPACITY)).unwrap();
        m.bodies[0].initial_temperature = AbsoluteTemperature::new(edge(p::TEMPERATURE)).unwrap();
        m.reservoirs[0].temperature = AbsoluteTemperature::new(edge(p::TEMPERATURE)).unwrap();
        m.thermal_links[0].conductance = ThermalConductance::new(edge(p::THERMAL_CONDUCTANCE)).unwrap();
        assert!(m.clone().validate(vec![StepRequest { duration: Duration::new(edge(p::DURATION)).unwrap(),
            repeat: p::MACRO_STEPS }]).is_ok());
    }
    let mut bad = m.clone();
    bad.resistors[0].resistance = Resistance::new(p::RESISTANCE.1 + 1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("resistance"));
    let mut bad = m.clone();
    bad.sources[0].emf = Voltage::new(p::EMF.1 + 1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("emf"));
    let mut bad = m.clone();
    bad.sources[0].internal_resistance = Resistance::new(p::RESISTANCE.0 / 2.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("internal resistance"));
    let mut bad = m.clone();
    bad.sources[0].supply = Supply::Finite(Energy::new(p::STORE.1 + 1.0).unwrap());
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("source store"));
    let mut bad = m.clone();
    bad.bodies[0].capacity = HeatCapacity::new(p::CAPACITY.1 + 1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("capacity"));
    let mut bad = m.clone();
    bad.bodies[0].initial_temperature = AbsoluteTemperature::new(p::TEMPERATURE.1 + 1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("body temperature"));
    let mut bad = m.clone();
    bad.reservoirs[0].temperature = AbsoluteTemperature::new(p::TEMPERATURE.1 + 1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("reservoir temperature"));
    let mut bad = m.clone();
    bad.thermal_links[0].conductance = ThermalConductance::new(p::THERMAL_CONDUCTANCE.1 + 1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("thermal conductance"));
    assert_eq!(m.clone().validate(vec![StepRequest { duration: Duration::new(p::DURATION.1 + 1.0).unwrap(), repeat: 1 }]).unwrap_err(), ValidationError::Range("duration"));
    assert_eq!(m.clone().validate(vec![StepRequest { duration: Duration::new(1.0).unwrap(), repeat: p::MACRO_STEPS + 1 }]).unwrap_err(), ValidationError::BudgetExceeded("macro steps"));
    let huge = StepRequest { duration: Duration::new(1.0).unwrap(), repeat: u32::MAX };
    assert!(matches!(m.validate(vec![huge, huge]), Err(ValidationError::BudgetExceeded(_))));
}

#[test]
fn w0_v01_model_topology_and_deterministic_state() {
    let mut m = valid();
    m.nodes.push(NodeId::new(2));
    m.resistors.push(resistor(1, 1, 2));
    m.reductions.push(Reduction { id: BlockId::new(1),
        resistor_ids: vec![BranchId::new(1), BranchId::new(0)], ports: vec![NodeId::new(2), NodeId::new(0)] });
    let a = m.clone().validate(steps()).unwrap();
    m.nodes.reverse();
    m.resistors.reverse();
    m.reductions[0].ports.reverse();
    assert_eq!(a, m.clone().validate(steps()).unwrap());
    m.sources.push(source(3));
    assert_eq!(m.validate(steps()).unwrap_err(), ValidationError::ReductionInvalid("source at internal node"));
    let mut m = valid();
    m.thermal_links.push(ThermalLink { id: 1, body: BodyId::new(0), to: HeatTo::Body(BodyId::new(0)), conductance: ThermalConductance::new(0.0).unwrap() });
    assert_eq!(m.validate(steps()).unwrap_err(), ValidationError::SelfLink);
}

fn reach() -> r::Scenario {
    r::Scenario { capabilities: (0..128).collect(), initial: vec![], rules: vec![],
        resources: vec![], processes: vec![], trace: vec![] }
}
fn check_reach_cap(mut s: r::Scenario, grow: impl FnOnce(&mut r::Scenario), label: &'static str) {
    assert!(s.evaluate().is_ok(), "boundary {label}");
    grow(&mut s);
    assert_eq!(s.evaluate().unwrap_err(), r::Error::BudgetExceeded(label));
}

#[test]
fn w0_v02_reachability_caps() {
    check_reach_cap(reach(), |s| s.capabilities.push(999), "capabilities");
    let rule = |id| r::Rule { id, requires: vec![], provides: vec![] };
    let process = |id| r::Process { id, requires: vec![], consumes: vec![], produces: vec![] };
    let mut s = reach();
    s.initial = s.capabilities.clone();
    check_reach_cap(s, |s| s.initial.push(999), "initial");
    let mut s = reach();
    s.rules = (0..p::RULES as u32).map(rule).collect();
    check_reach_cap(s, |s| s.rules.push(rule(999)), "rules");
    let mut s = reach();
    s.processes = (0..p::PROCESSES as u32).map(process).collect();
    check_reach_cap(s, |s| s.processes.push(process(999)), "processes");
    let mut s = reach();
    s.resources = (0..p::RESOURCES as u32).map(|id| (id, 1)).collect();
    check_reach_cap(s, |s| s.resources.push((999, 1)), "resources");
    let mut s = reach();
    s.processes.push(process(1));
    s.trace = vec![1; p::TRACE];
    check_reach_cap(s, |s| s.trace.push(1), "trace");
    for field in ["rule.requires", "rule.provides", "process.requires", "process.consumes", "process.produces"] {
        let mut s = reach();
        s.resources = (0..p::RESOURCES as u32).map(|id| (id, 1)).collect();
        s.rules.push(rule(1));
        s.processes.push(process(1));
        let set: Vec<_> = (0..p::TERMS as u32).collect();
        let terms: Vec<_> = set.iter().map(|&resource| r::Term { resource, quantity: 1 }).collect();
        match field {
            "rule.requires" => s.rules[0].requires = set,
            "rule.provides" => s.rules[0].provides = set,
            "process.requires" => s.processes[0].requires = set,
            "process.consumes" => s.processes[0].consumes = terms,
            _ => s.processes[0].produces = terms,
        }
        check_reach_cap(s, |s| {
            let id = p::TERMS as u32;
            let term = r::Term { resource: id, quantity: 1 };
            match field {
                "rule.requires" => s.rules[0].requires.push(id),
                "rule.provides" => s.rules[0].provides.push(id),
                "process.requires" => s.processes[0].requires.push(id),
                "process.consumes" => s.processes[0].consumes.push(term),
                _ => s.processes[0].produces.push(term),
            }
        }, field);
    }
}

#[test]
fn w0_v02_numeric_lower_rejections_and_zero_conductance() {
    let mut m = valid();
    m.sources.push(source(1));
    m.bodies.push(body(1));
    m.reservoirs.push(Reservoir { id: ReservoirId::new(0), temperature: AbsoluteTemperature::new(1.0).unwrap() });
    m.thermal_links.push(ThermalLink { id: 0, body: BodyId::new(0), to: HeatTo::Body(BodyId::new(1)),
        conductance: ThermalConductance::new(0.0).unwrap() });
    assert!(m.clone().validate(steps()).is_ok());
    let mut bad = m.clone();
    bad.resistors[0].resistance = Resistance::new(p::RESISTANCE.0 / 2.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("resistance"));
    let mut bad = m.clone();
    bad.sources[0].internal_resistance = Resistance::new(p::RESISTANCE.1 + 1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("internal resistance"));
    let mut bad = m.clone();
    bad.sources[0].emf = Voltage::new(-1.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("emf"));
    let mut bad = m.clone();
    bad.sources[0].supply = Supply::Finite(Energy::new(-1.0).unwrap());
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("source store"));
    let mut bad = m.clone();
    bad.bodies[0].capacity = HeatCapacity::new(p::CAPACITY.0 / 2.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("capacity"));
    let mut bad = m.clone();
    bad.bodies[0].initial_temperature = AbsoluteTemperature::new(0.5).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("body temperature"));
    let mut bad = m.clone();
    bad.reservoirs[0].temperature = AbsoluteTemperature::new(0.5).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("reservoir temperature"));
    let mut bad = m.clone();
    bad.thermal_links[0].conductance = ThermalConductance::new(p::THERMAL_CONDUCTANCE.0 / 2.0).unwrap();
    assert_eq!(bad.validate(steps()).unwrap_err(), ValidationError::Range("thermal conductance"));
    assert_eq!(m.clone().validate(vec![StepRequest { duration: Duration::new(p::DURATION.0 / 2.0).unwrap(), repeat: 1 }]).unwrap_err(), ValidationError::Range("duration"));
    assert!(m.clone().validate(vec![StepRequest { duration: Duration::new(p::DURATION.1).unwrap(), repeat: p::MACRO_STEPS }]).is_ok());
    let many = vec![StepRequest { duration: Duration::new(p::DURATION.0).unwrap(), repeat: 1 }; p::MACRO_STEPS as usize];
    assert!(m.clone().validate(many.clone()).is_ok());
    let mut above = many;
    above.push(steps()[0]);
    assert_eq!(m.validate(above).unwrap_err(), ValidationError::BudgetExceeded("steps"));
}
