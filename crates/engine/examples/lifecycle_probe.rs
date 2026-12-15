//! Test fixture for the automated PTY lifecycle checks.

fn main() -> std::io::Result<()> {
    let mode = std::env::args().nth(1).unwrap_or_default();
    engine::run("Lifecycle probe", "Ready", |_| match mode.as_str() {
        "error" => Err(std::io::Error::other("synthetic update error")),
        "panic" => panic!("synthetic update panic"),
        _ => Ok(()),
    })
}
