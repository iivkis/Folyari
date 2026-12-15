use std::{
    io::{self, stdout},
    time::{Duration, Instant},
};

use crossterm::event;
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{Event, Scene, Screen, scene::SceneManager, terminal::Session};

const FRAME_INTERVAL: Duration = Duration::from_nanos(16_666_667);

/// Runs one active scene until it requests exit or an error occurs.
/// Terminal ownership, input polling, scene transitions and frame pacing are
/// the engine's responsibility. The old text-only API is replaced by scenes.
pub fn run(initial: impl Scene + 'static) -> io::Result<()> {
    let mut session = Session::enter()?;
    let result = (|| {
        let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
        let mut scenes = SceneManager::start(Box::new(initial))?;
        let result = (|| {
            let mut previous = Instant::now();
            loop {
                let frame_start = Instant::now();
                let delta = frame_start.duration_since(previous);
                previous = frame_start;
                scenes.update(delta)?;
                terminal.draw(|frame| scenes.render(&mut Screen::new(frame)))?;
                loop {
                    let remaining = remaining_frame_time(frame_start.elapsed());
                    if remaining.is_zero() || !event::poll(remaining)? {
                        break;
                    }
                    if let Some(event) = Event::from_terminal(event::read()?)
                        && !scenes.dispatch(event)?
                    {
                        return Ok(());
                    }
                }
            }
        })();
        result.and(scenes.finish())
    })();
    result.and(session.restore())
}

fn remaining_frame_time(elapsed: Duration) -> Duration {
    FRAME_INTERVAL.saturating_sub(elapsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn frame_budget_is_saturating() {
        assert_eq!(remaining_frame_time(Duration::ZERO), FRAME_INTERVAL);
        assert_eq!(remaining_frame_time(Duration::from_millis(5)), FRAME_INTERVAL - Duration::from_millis(5));
        assert_eq!(remaining_frame_time(Duration::from_secs(1)), Duration::ZERO);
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
