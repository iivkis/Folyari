use std::{
    io::{self, stdout},
    num::NonZeroU16,
    thread,
    time::{Duration, Instant},
};

use crossterm::event;
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{Event, KeyCode, KeyEventKind, Scene, Screen, diagnostics::{Diagnostics, FrameMetrics}, scene::SceneManager, terminal::Session};

const DEFAULT_FPS: NonZeroU16 = NonZeroU16::new(60).unwrap();
const MAX_EVENTS_PER_FRAME: usize = 128;

/// Runs one active scene until it requests exit or an error occurs.
/// Terminal ownership, input polling, scene transitions and frame pacing are
/// the engine's responsibility. The old text-only API is replaced by scenes.
pub fn run(initial: impl Scene + 'static) -> io::Result<()> {
    run_with_fps(initial, DEFAULT_FPS)
}

/// The target is a frame limit, not a performance guarantee.
pub fn run_with_fps(initial: impl Scene + 'static, target: NonZeroU16) -> io::Result<()> {
    let interval = Duration::from_secs_f64(1.0 / f64::from(target.get()));
    let mut diagnostics = Diagnostics::new(target);
    let mut session = Session::enter()?;
    let result = (|| {
        let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
        let mut scenes = SceneManager::start(Box::new(initial))?;
        let result = (|| {
            let mut previous: Option<Instant> = None;
            let mut last_work = None;
            loop {
                // Wait for the next frame and dispatch input before Update.
                // Even if rendering already exceeded the budget, poll with
                // zero timeout so input cannot starve under sustained load.
                // Bound the batch so continuous input cannot starve rendering.
                if let Some(start) = previous {
                    for _ in 0..MAX_EVENTS_PER_FRAME {
                        let remaining = remaining_frame_time(interval, start.elapsed());
                        if !event::poll(remaining)? { break; }
                        if let Some(event) = Event::from_terminal(event::read()?) {
                            if let Event::Key(key) = event
                                && key.code == KeyCode::F(3)
                            {
                                if key.kind == KeyEventKind::Press { diagnostics.toggle(); }
                                continue;
                            }
                            if diagnostics.captures(event) { continue; }
                            if !scenes.dispatch(event)? { return Ok(()); }
                        }
                    }
                    let remaining = remaining_frame_time(interval, start.elapsed());
                    if !remaining.is_zero() { thread::sleep(remaining); }
                }
                let frame_start = Instant::now();
                let elapsed = previous.map(|start| frame_start.duration_since(start));
                previous = Some(frame_start);
                let update_start = Instant::now();
                scenes.update(elapsed.unwrap_or_default())?;
                let update = update_start.elapsed();
                let render_start = Instant::now();
                terminal.draw(|frame| {
                    let mut screen = Screen::new(frame);
                    scenes.render(&mut screen);
                    if let Some((update, render)) = last_work {
                        diagnostics.metrics = elapsed.map(|frame| FrameMetrics { frame, update, render });
                    }
                    diagnostics.render(&mut screen, scenes.diagnostics());
                })?;
                last_work = Some((update, render_start.elapsed()));

            }
        })();
        result.and(scenes.finish())
    })();
    result.and(session.restore())
}

fn remaining_frame_time(interval: Duration, elapsed: Duration) -> Duration {
    interval.saturating_sub(elapsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn frame_budget_is_saturating() {
        let interval = Duration::from_nanos(16_666_667);
        assert_eq!(remaining_frame_time(interval, Duration::ZERO), interval);
        assert_eq!(remaining_frame_time(interval, Duration::from_millis(5)), interval - Duration::from_millis(5));
        assert_eq!(remaining_frame_time(interval, Duration::from_secs(1)), Duration::ZERO);
    }

    struct TextScene;
    impl Scene for TextScene {
        fn render(&self, screen: &mut Screen<'_, '_>) {
            let (width, height) = screen.size();
            screen.text(&format!("Example\n\nReady {width}x{height}\n\nEsc - Exit"));
        }
    }

    #[test]
    fn renders_active_scene_and_handles_resize_to_one_cell() -> io::Result<()> {
        let manager = SceneManager::start(Box::new(TextScene))?;
        let mut terminal = Terminal::new(TestBackend::new(32, 6))?;
        terminal.draw(|frame| manager.render(&mut Screen::new(frame)))?;
        let buffer = terminal.backend().buffer();
        let row = |y| (0..32).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert_eq!(row(0).trim_end(), "Example");
        assert_eq!(row(2).trim_end(), "Ready 32x6");
        assert_eq!(row(4).trim_end(), "Esc - Exit");
        terminal.backend_mut().resize(1, 1);
        terminal.draw(|frame| manager.render(&mut Screen::new(frame)))?;
        assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), "E");
        Ok(())
    }
}
