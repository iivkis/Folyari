//! Test the actual headless binary, exit status, and report files.
use std::{fs, path::PathBuf, process::Command, sync::atomic::{AtomicUsize, Ordering}};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("folyari-w0-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn w0_cli_validate_reachability_and_failures() {
    let t = Temp::new();
    let model = t.0.join("model.json");
    let reach = t.0.join("reach.json");
    fs::write(&model, include_bytes!("fixtures/workshop/model.json")).unwrap();
    fs::write(&reach, include_bytes!("fixtures/workshop/reachability.json")).unwrap();
    let bin = env!("CARGO_BIN_EXE_workshop");
    let result = Command::new(bin).arg("validate").arg(&model).output().unwrap();
    assert!(result.status.success(), "{:?}", result);
    let json: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(json["body_energy_j"]["1"], 30_000.0);
    let out = t.0.join("success");
    let result = Command::new(bin).arg("reachability").arg(&reach).arg("--out").arg(&out).output().unwrap();
    assert!(result.status.success(), "{:?}", result);
    let json: serde_json::Value = serde_json::from_slice(&fs::read(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(json["resources"]["1"], 1);
    let result = Command::new(bin).arg("reachability").arg(&reach).arg("--out").arg(&out).output().unwrap();
    assert_eq!(result.status.code(), Some(5)); // no stale report overwrite
    let bad = t.0.join("bad.json");
    fs::write(&bad, b"{}").unwrap();
    let result = Command::new(bin).arg("validate").arg(&bad).output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    fs::write(&bad, vec![b' '; 256 * 1024 + 1]).unwrap();
    let result = Command::new(bin).arg("validate").arg(&bad).output().unwrap();
    assert_eq!(result.status.code(), Some(4));
    let bytes = fs::read_to_string(&reach).unwrap().replace("\"initial\": 3", "\"initial\": 2").replace("\"quantity\": 2", "\"quantity\": 3");
    fs::write(&bad, bytes).unwrap();
    let fail = t.0.join("failure");
    let result = Command::new(bin).arg("reachability").arg(&bad).arg("--out").arg(&fail).output().unwrap();
    assert_eq!(result.status.code(), Some(3));
    let json: serde_json::Value = serde_json::from_slice(&fs::read(fail.join("report.json")).unwrap()).unwrap();
    assert_eq!(json["status"], "error");
    assert_eq!(json["exit_code"], 3);
}

#[test]
fn w1a_dc_cli_report() {
    let t=Temp::new();
    let model=t.0.join("model.json");
    fs::write(&model,include_bytes!("fixtures/workshop/model.json")).unwrap();
    let out=t.0.join("dc");
    let bin=env!("CARGO_BIN_EXE_workshop");
    let result=Command::new(bin).arg("dc").arg(&model).arg("--out").arg(&out).output().unwrap();
    assert!(result.status.success(),"{result:?}");
    let json:serde_json::Value=serde_json::from_slice(&fs::read(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(json["mode"],"static_dc_full_network");
    assert_eq!(json["time_s"],0.0);
    assert!((json["emf_power_w"].as_f64().unwrap()-24.0).abs()<1e-10);
    assert!((json["load_loss_w"].as_f64().unwrap()-20.0).abs()<1e-10);
    assert_eq!(json["nodes"].as_array().unwrap().len(),2);
    assert_eq!(json["branches"].as_array().unwrap().len(),2);
}
