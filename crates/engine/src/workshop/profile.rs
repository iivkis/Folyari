//! Fixed P01 engineering limits. These are not world constants.
pub const INPUT_BYTES: usize = 256 * 1024;
pub const JSON_DEPTH: usize = 16;
pub const NODES: usize = 128;
pub const BRANCHES: usize = 512;
pub const SOURCES: usize = 32;
pub const BODIES: usize = 64;
pub const RESERVOIRS: usize = 16;
pub const THERMAL_LINKS: usize = 256;
pub const BLOCKS: usize = 16;
pub const PORTS_PER_BLOCK: usize = 16;
pub const TOTAL_PORTS: usize = 128;
pub const RESISTANCE: (f64, f64) = (1e-6, 1e9);
pub const EMF: (f64, f64) = (0.0, 1e4);
pub const STORE: (f64, f64) = (0.0, 1e9);
pub const CAPACITY: (f64, f64) = (1e-6, 1e6);
pub const TEMPERATURE: (f64, f64) = (1.0, 1e4);
pub const THERMAL_CONDUCTANCE: (f64, f64) = (1e-9, 1e4);
pub const DURATION: (f64, f64) = (1e-6, 1e3);
pub const MACRO_STEPS: u32 = 10_000;
pub const TOTAL_TIME: f64 = 1e7;
pub const CAPABILITIES: usize = 128;
pub const RULES: usize = 256;
pub const PROCESSES: usize = 256;
pub const RESOURCES: usize = 128;
pub const TRACE: usize = 1024;
pub const TERMS: usize = 32;
pub const REPORT_BYTES: usize = 64 * 1024 * 1024;

// W1 execution limits: declared here, enforced by the future solver.
pub const MAX_COMPONENT_UNKNOWNS: usize = NODES - 1;
pub const MAX_FINITE_EVENTS: usize = SOURCES;
pub const SUBSTEPS: usize = MAX_FINITE_EVENTS + 1;
pub const SOLVED_VOLTAGE: f64 = 1e7;
pub const SOLVED_CURRENT: f64 = 1e11;
pub const SOLVED_POWER: f64 = 1e15;
pub const TRANSFER: f64 = 1e12;
pub const WORKING_BYTES: usize = 32 * 1024 * 1024;
pub const OPERATIONS: u64 = 250_000_000;
pub const REL_TOLERANCE: f64 = 1e-10;
pub const ABS_CURRENT: f64 = 1e-12;
pub const ABS_POWER: f64 = 1e-12;
pub const ABS_ENERGY: f64 = 1e-9;
pub const ABS_TEMPERATURE: f64 = 1e-10;
pub const ABS_VOLTAGE: f64 = 1e-12;
pub const ABS_CONDUCTANCE: f64 = 1e-12;
pub const ABS_TIME: f64 = 1e-12;
pub const SCENARIO_SIGNED_ABS: f64 = 1e-7;
pub const SCENARIO_SIGNED_REL: f64 = 1e-10;
pub const SCENARIO_SUM_ABS: f64 = 1e-6;
pub const SCENARIO_SUM_REL: f64 = 1e-9;
pub const MAX_REFINEMENTS: usize = 2;
pub const BACKWARD_ERROR: f64 = 1e-11;
pub const CONDITION_WARNING: f64 = 1e8;
pub const CONDITION_LIMIT: f64 = 1e12;
pub const CONDITION_ERROR_PRODUCT: f64 = 1e-6;

// A P01-valid count and duration imply the total scenario time cap.
const _: () = assert!((MACRO_STEPS as f64) * DURATION.1 <= TOTAL_TIME);

pub fn contains(bounds: (f64, f64), value: f64) -> bool {
    value.is_finite() && value >= bounds.0 && value <= bounds.1
}
