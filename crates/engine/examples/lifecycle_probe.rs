//! Test fixture for the automated PTY lifecycle checks.

use std::{io, time::Duration};
use engine::{Scene, Screen};

struct Probe(String);

impl Scene for Probe {
    fn update(&mut self, _: Duration) -> io::Result<()> {
        match self.0.as_str() {
            "error" => Err(io::Error::other("synthetic update error")),
            "panic" => panic!("synthetic update panic"),
            _ => Ok(()),
        }
    }

    fn render(&self, screen: &mut Screen<'_, '_>) {
        screen.text("Lifecycle probe\nReady");
    }
}

fn main() -> io::Result<()> {
    engine::run(Probe(std::env::args().nth(1).unwrap_or_default()))
}
