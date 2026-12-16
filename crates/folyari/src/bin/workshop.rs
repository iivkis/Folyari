//! W0 local scenario authoring. Engine API has no serialization dependency.
use engine::workshop::{*, dc, model as m, profile as p, reachability as r};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{env, fs, io::{self, Read, Write}, path::Path, process::ExitCode};

#[derive(Debug)]
struct Failure(u8, String);
type Result<T> = std::result::Result<T, Failure>;

fn invalid(message: impl Into<String>) -> Failure { Failure(2, message.into()) }
fn budget(message: impl Into<String>) -> Failure { Failure(4, message.into()) }
fn io_error(error: io::Error) -> Failure { Failure(5, error.to_string()) }

fn read_input(path: &Path) -> Result<Vec<u8>> {
    if !fs::metadata(path).map_err(io_error)?.is_file() {
        return Err(invalid("input must be a regular local file"));
    }
    let file = fs::File::open(path).map_err(io_error)?;
    let mut bytes = Vec::new();
    file.take((p::INPUT_BYTES + 1) as u64).read_to_end(&mut bytes).map_err(io_error)?;
    check_input(&bytes)?;
    Ok(bytes)
}

fn check_input(bytes: &[u8]) -> Result<()> {
    if bytes.len() > p::INPUT_BYTES { return Err(budget("input bytes")); }
    std::str::from_utf8(bytes).map_err(|_| invalid("input is not UTF-8"))?;
    let (mut depth, mut quoted, mut escaped) = (0usize, false, false);
    for &b in bytes {
        if quoted {
            if escaped { escaped = false; }
            else if b == b'\\' { escaped = true; }
            else if b == b'"' { quoted = false; }
        } else {
            match b {
                b'"' => quoted = true,
                b'{' | b'[' => {
                    depth += 1;
                    if depth > p::JSON_DEPTH { return Err(budget("JSON depth")); }
                }
                b'}' | b']' => depth = depth.checked_sub(1).ok_or_else(|| invalid("unbalanced JSON"))?,
                _ => {}
            }
        }
    }
    if depth != 0 || quoted { return Err(invalid("incomplete JSON")); }
    Ok(())
}

fn parse<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    check_input(bytes)?;
    // Serde permits positional sequences for derived structs. Our v1 format does not.
    // The second, typed parse still detects duplicate keys (the shape pass alone cannot).
    let shape: Value = serde_json::from_slice(bytes).map_err(|e| invalid(e.to_string()))?;
    fn named_fields(v: &Value) -> bool {
        match v {
            Value::Object(map) => map.values().all(named_fields),
            Value::Array(values) => values.iter().all(|v| !v.is_array() && named_fields(v)),
            _ => true,
        }
    }
    if !shape.is_object() || !named_fields(&shape) {
        return Err(invalid("expected named JSON objects, not positional records"));
    }
    serde_json::from_slice(bytes).map_err(|e| invalid(e.to_string()))
}

fn quantity<T>(value: f64, constructor: fn(f64) -> std::result::Result<T, QuantityError>, label: &str) -> Result<T> {
    constructor(value).map_err(|e| invalid(format!("{label}: {e:?}")))
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Heat { Body(u32), Reservoir(u32) }
impl From<Heat> for m::HeatTo {
    fn from(h: Heat) -> Self {
        match h {
            Heat::Body(id) => Self::Body(BodyId::new(id)),
            Heat::Reservoir(id) => Self::Reservoir(ReservoirId::new(id)),
        }
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Supply { FiniteJ(f64), External(bool) }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resistor { id: u32, a: u32, b: u32, resistance_ohm: f64, heat_to: Heat }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Source { id: u32, a: u32, b: u32, emf_v: f64, internal_resistance_ohm: f64, supply: Supply, heat_to: Heat }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Body { id: u32, capacity_j_per_k: f64, initial_temperature_k: f64 }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reservoir { id: u32, temperature_k: f64 }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Link { id: u32, body: u32, to: Heat, conductance_w_per_k: f64 }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reduction { id: u32, resistor_ids: Vec<u32>, ports: Vec<u32> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step { duration_s: f64, repeat: u32 }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    schema_version: u32,
    nodes: Vec<u32>,
    resistors: Vec<Resistor>,
    sources: Vec<Source>,
    bodies: Vec<Body>,
    reservoirs: Vec<Reservoir>,
    thermal_links: Vec<Link>,
    reductions: Vec<Reduction>,
    steps: Vec<Step>,
}

fn validation_error(e: m::ValidationError) -> Failure {
    let code = match e {
        m::ValidationError::BudgetExceeded(_) => 4,
        m::ValidationError::ReductionInvalid(_) => 3,
        _ => 2,
    };
    Failure(code, format!("{e:?}"))
}

fn validate(bytes: &[u8]) -> Result<m::ValidatedModel> {
    let s: Scenario = parse(bytes)?;
    if s.schema_version != 1 { return Err(invalid("unknown schema_version")); }
    let model = m::WorkshopModel {
        nodes: s.nodes.into_iter().map(NodeId::new).collect(),
        resistors: s.resistors.into_iter().map(|r| Ok(m::Resistor {
            id: BranchId::new(r.id), a: NodeId::new(r.a), b: NodeId::new(r.b),
            resistance: quantity(r.resistance_ohm, Resistance::new, "resistance")?,
            heat_to: r.heat_to.into(),
        })).collect::<Result<_>>()?,
        sources: s.sources.into_iter().map(|s| Ok(m::Source {
            id: BranchId::new(s.id), a: NodeId::new(s.a), b: NodeId::new(s.b),
            emf: quantity(s.emf_v, Voltage::new, "emf")?,
            internal_resistance: quantity(s.internal_resistance_ohm, Resistance::new, "internal resistance")?,
            supply: match s.supply {
                Supply::FiniteJ(u) => m::Supply::Finite(quantity(u, Energy::new, "store")?),
                Supply::External(true) => m::Supply::External,
                Supply::External(false) => return Err(invalid("external must be true")),
            },
            heat_to: s.heat_to.into(),
        })).collect::<Result<_>>()?,
        bodies: s.bodies.into_iter().map(|b| Ok(m::Body {
            id: BodyId::new(b.id),
            capacity: quantity(b.capacity_j_per_k, HeatCapacity::new, "capacity")?,
            initial_temperature: quantity(b.initial_temperature_k, AbsoluteTemperature::new, "temperature")?,
        })).collect::<Result<_>>()?,
        reservoirs: s.reservoirs.into_iter().map(|r| Ok(m::Reservoir {
            id: ReservoirId::new(r.id),
            temperature: quantity(r.temperature_k, AbsoluteTemperature::new, "temperature")?,
        })).collect::<Result<_>>()?,
        thermal_links: s.thermal_links.into_iter().map(|l| Ok(m::ThermalLink {
            id: l.id, body: BodyId::new(l.body), to: l.to.into(),
            conductance: quantity(l.conductance_w_per_k, ThermalConductance::new, "conductance")?,
        })).collect::<Result<_>>()?,
        reductions: s.reductions.into_iter().map(|r| m::Reduction {
            id: BlockId::new(r.id), resistor_ids: r.resistor_ids.into_iter().map(BranchId::new).collect(),
            ports: r.ports.into_iter().map(NodeId::new).collect(),
        }).collect(),
    };
    let steps = s.steps.into_iter().map(|s| Ok(m::StepRequest {
        duration: quantity(s.duration_s, Duration::new, "duration")?, repeat: s.repeat,
    })).collect::<Result<_>>()?;
    model.validate(steps).map_err(validation_error)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule { id: u32, requires: Vec<u32>, provides: Vec<u32> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resource { id: u32, initial: u64 }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Term { resource: u32, quantity: u64 }
impl From<Term> for r::Term {
    fn from(t: Term) -> Self { Self { resource: t.resource, quantity: t.quantity } }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Process { id: u32, requires: Vec<u32>, consumes: Vec<Term>, produces: Vec<Term> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reach {
    schema_version: u32, capabilities: Vec<u32>, initial: Vec<u32>, rules: Vec<Rule>,
    resources: Vec<Resource>, processes: Vec<Process>, trace: Vec<u32>,
}

fn reachability(bytes: &[u8]) -> Result<Value> {
    let s: Reach = parse(bytes)?;
    if s.schema_version != 1 { return Err(invalid("unknown schema_version")); }
    let scenario = r::Scenario {
        capabilities: s.capabilities, initial: s.initial, trace: s.trace,
        rules: s.rules.into_iter().map(|r| r::Rule { id: r.id, requires: r.requires, provides: r.provides }).collect(),
        resources: s.resources.into_iter().map(|r| (r.id, r.initial)).collect(),
        processes: s.processes.into_iter().map(|p| r::Process {
            id: p.id, requires: p.requires, consumes: p.consumes.into_iter().map(Into::into).collect(),
            produces: p.produces.into_iter().map(Into::into).collect(),
        }).collect(),
    };
    let report = scenario.evaluate().map_err(|e| {
        let code = match e {
            r::Error::BudgetExceeded(_) => 4,
            r::Error::MissingCapability { .. } | r::Error::Insufficient { .. } | r::Error::Overflow { .. } => 3,
            _ => 2,
        };
        Failure(code, format!("{e:?}"))
    })?;
    Ok(json!({"schema_version": 1, "profile": "P01", "status": "ok",
        "reachable": report.reachable, "justification": report.justification,
        "resources": report.resources}))
}

fn dc_report(bytes: &[u8]) -> Result<Value> {
    let model=validate(bytes)?;
    let map_error=|e:dc::DcError| {
        let code=if matches!(e,dc::DcError::BudgetExceeded(_)){4}else{3};
        Failure(code,format!("{e:?}"))
    };
    let compiled=dc::CompiledDc::compile(&model).map_err(map_error)?;
    let r=compiled.solve_initial().map_err(map_error)?;
    let nodes:Vec<_>=r.nodes.iter().map(|n|json!({"id":n.id.get(),"reference":n.reference.get(),
        "potential_v":n.potential.get(),"kcl_residual_a":n.kcl.residual,"kcl_scale_a":n.kcl.scale})).collect();
    let branches:Vec<_>=r.branches.iter().map(|b|json!({"id":b.id.get(),"a":b.a.get(),"b":b.b.get(),
        "voltage_v":b.voltage.get(),"current_a":b.current.get(),"effective_emf_v":b.emf.map(|e|e.get()),
        "emf_power_w":b.emf_power.get(),"dissipated_w":b.dissipated.get()})).collect();
    let components:Vec<_>=r.components.iter().map(|c|json!({"reference":c.reference.get(),"nodes":c.nodes,
        "power_residual_w":c.power_balance.residual,"power_scale_w":c.power_balance.scale,
        "linear":c.linear.map(|d|json!({"condition_estimate":d.condition_estimate,"componentwise_error":d.componentwise_error,
            "normwise_error":d.normwise_error,"refinements":d.refinements,"condition_warning":d.condition_warning}))})).collect();
    Ok(json!({"schema_version":1,"profile":"P01","status":"ok","mode":"static_dc_full_network",
        "time_s":model.initial_state().time().get(),"nodes":nodes,"branches":branches,"components":components,
        "emf_power_w":r.emf_power.get(),"internal_loss_w":r.internal_loss.get(),"load_loss_w":r.load_loss.get(),
        "power_residual_w":r.power_balance.residual,"power_scale_w":r.power_balance.scale,
        "budget":{"compile_operations":r.budget.compile_operations,"solve_operations":r.budget.solve_operations,
            "working_bytes":r.budget.working_bytes,"factorizations":r.budget.factorizations}}))
}

fn check_report_size(len: usize) -> Result<()> {
    if len > p::REPORT_BYTES { Err(budget("report bytes")) } else { Ok(()) }
}

fn write_report(directory: &Path, report: &Value) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(report).map_err(|e| invalid(e.to_string()))?;
    bytes.push(b'\n');
    check_report_size(bytes.len())?;
    fs::create_dir_all(directory).map_err(io_error)?;
    // Refuse to overwrite an existing report, including stale success evidence.
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(directory.join("report.json")).map_err(io_error)?;
    file.write_all(&bytes).map_err(io_error)
}

fn execute(args: &[std::ffi::OsString]) -> Result<()> {
    match args {
        [cmd, input] if cmd == "validate" => {
            let model = validate(&read_input(Path::new(input))?)?;
            let state = model.initial_state();
            let sources: std::collections::BTreeMap<_, _> = state.source_energy().iter().map(|(id, u)| (id.get(), u.get())).collect();
            let bodies: std::collections::BTreeMap<_, _> = state.body_energy().iter().map(|(id, h)| (id.get(), h.get())).collect();
            println!("{}", json!({"schema_version":1,"profile":"P01","status":"ok","time_s":state.time().get(),"source_energy_j":sources,"body_energy_j":bodies}));
            Ok(())
        }
        [cmd, input, flag, out] if (cmd == "reachability" || cmd == "dc") && flag == "--out" => {
            let result = read_input(Path::new(input)).and_then(|b| if cmd == "dc" {dc_report(&b)} else {reachability(&b)});
            match result {
                Ok(report) => write_report(Path::new(out), &report),
                Err(failure) => {
                    if let Err(report_error) = write_report(Path::new(out), &json!({"schema_version":1,"profile":"P01","status":"error","exit_code":failure.0,"error":failure.1})) {
                        eprintln!("report: {}", report_error.1);
                    }
                    Err(failure)
                }
            }
        }
        _ => Err(invalid("usage: workshop validate <file> | reachability|dc <file> --out <new-directory>; run belongs to W1b/c")),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match execute(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{}", failure.1);
            ExitCode::from(failure.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const MODEL: &[u8] = include_bytes!("../../tests/fixtures/workshop/model.json");
    const REACH: &[u8] = include_bytes!("../../tests/fixtures/workshop/reachability.json");

    #[test]
    fn w0_v01_model_schema_and_initial_state() {
        let m = validate(MODEL).unwrap();
        assert_eq!(m.initial_state().time().get(), 0.0);
        assert_eq!(m.initial_state().body_energy()[&BodyId::new(1)].get(), 30_000.0);
        assert_eq!(m.initial_state().source_energy()[&BranchId::new(11)].get(), 240.0);
        let source = std::str::from_utf8(MODEL).unwrap();
        for (old, new) in [
            ("\"schema_version\": 1", "\"schema_version\": 2"),
            ("\"schema_version\": 1", "\"schema_version\": 1, \"schema_version\": 1"),
            ("\"schema_version\": 1", "\"schema_version\": 1, \"unknown\": 1"),
            ("\"nodes\": [0, 1]", "\"nodes\": [0, 0]"),
            ("\"nodes\": [0, 1]", "\"nodes\": [0]"),
            ("\"resistance_ohm\": 5.0", "\"resistance_ohm\": 0.0"),
            ("\"resistance_ohm\": 5.0", "\"resistance_ohm\": 1e999"),
            ("\"resistance_ohm\": 5.0", "\"resistance_ohm\": NaN"),
            ("\"capacity_j_per_k\": 100.0", "\"capacity_j_per_k\": 0.0"),
            ("\"initial_temperature_k\": 300.0", "\"initial_temperature_k\": 0.0"),
            ("\"finite_j\": 240.0", "\"finite_j\": -1"),
            ("\"finite_j\": 240.0", "\"external\": false"),
            ("\"finite_j\": 240.0", "\"finite_j\": 240.0, \"external\": true"),
            ("\"body\": 2", "\"body\": 99"),
            ("\"id\": 11", "\"id\": 10"),
            ("\"repeat\": 1", "\"repeat\": 0"),
        ] {
            assert!(source.contains(old), "missing mutation: {old}");
            assert_eq!(validate(source.replacen(old, new, 1).as_bytes()).unwrap_err().0, 2, "{new}");
        }
    }

    #[test]
    fn w0_v02_input_bytes_depth_and_steps() {
        let mut bytes = MODEL.to_vec();
        bytes.resize(p::INPUT_BYTES, b' ');
        assert!(validate(&bytes).is_ok());
        bytes.push(b' ');
        assert_eq!(validate(&bytes).unwrap_err().0, 4);
        for (depth, expected) in [(16, true), (17, false)] {
            let nested = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
            assert_eq!(check_input(nested.as_bytes()).is_ok(), expected);
        }
        let source = std::str::from_utf8(MODEL).unwrap();
        assert!(validate(source.replace("\"repeat\": 1", "\"repeat\": 10000").as_bytes()).is_ok());
        assert_eq!(validate(source.replace("\"repeat\": 1", "\"repeat\": 10001").as_bytes()).unwrap_err().0, 4);
    }

    #[test]
    fn w0_v01_named_fields_and_w0_v02_report_cap() {
        assert!(check_report_size(p::REPORT_BYTES).is_ok());
        assert_eq!(check_report_size(p::REPORT_BYTES + 1).unwrap_err().0, 4);
        assert_eq!(validate(b"[]").unwrap_err().0, 2);
        assert_eq!(validate(b"{}").unwrap_err().0, 2);
        assert_eq!(validate(&[0xff]).unwrap_err().0, 2);
        let mut shape: Value = serde_json::from_slice(MODEL).unwrap();
        shape["bodies"][0] = json!([1, 100.0, 300.0]);
        assert_eq!(validate(&serde_json::to_vec(&shape).unwrap()).unwrap_err().0, 2);
        let mut shape: Value = serde_json::from_slice(MODEL).unwrap();
        shape["resistors"][0]["extra"] = json!(1);
        assert_eq!(validate(&serde_json::to_vec(&shape).unwrap()).unwrap_err().0, 2);
    }

    #[test]
    fn w0_v03_reachability_fixture() {
        let result = reachability(REACH).unwrap();
        assert_eq!(result["reachable"], json!([1, 2]));
        assert_eq!(result["resources"], json!({"1":1,"2":1}));
        let source = std::str::from_utf8(REACH).unwrap();
        assert_eq!(reachability(source.replace("\"initial\": 3", "\"initial\": 2").replace("\"quantity\": 2", "\"quantity\": 3").as_bytes()).unwrap_err().0, 3);
    }
}
