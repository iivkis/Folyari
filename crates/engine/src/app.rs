use std::{
    io::{self, stdout},
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    widgets::{Paragraph, Wrap},
};

use crate::terminal::Session;

const FRAME_INTERVAL: Duration = Duration::from_nanos(16_666_667);

/// Runs a minimal terminal application until Escape is pressed or an error occurs.
///
/// The caller owns application state; the engine owns terminal I/O and timing.
/// The update callback receives monotonic elapsed time since the preceding update.
/// This initial API intentionally supports only a simple text screen.
pub fn run(
    title: &str,
    message: &str,
    mut update: impl FnMut(Duration) -> io::Result<()>,
) -> io::Result<()> {
    let mut session = Session::enter()?;
    let result = (|| {
        let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
        let mut previous = Instant::now();

        loop {
            let frame_start = Instant::now();
            let delta = frame_start.duration_since(previous);
            previous = frame_start;
            update(delta)?;
            terminal.draw(|frame| render(frame, title, message))?;

            loop {
                let remaining = remaining_frame_time(frame_start.elapsed());
                if remaining.is_zero() {
                    break;
                }
                if !event::poll(remaining)? {
                    break;
                }
                if let Event::Key(key) = event::read()? {
                    if key.code == KeyCode::Esc && key.kind != KeyEventKind::Release {
                        return Ok(());
                    }
                }
            }
        }
    })();
    let restoration = session.restore();
    result.and(restoration)
}

fn remaining_frame_time(elapsed: Duration) -> Duration {
    FRAME_INTERVAL.saturating_sub(elapsed)
}

fn render(frame: &mut Frame<'_>, title: &str, message: &str) {
    let text = format!("{title}\n\n{message}\n\nEsc - Exit");
    frame.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: false }),
        frame.area(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn frame_budget_is_saturating() {
        assert_eq!(remaining_frame_time(Duration::ZERO), FRAME_INTERVAL);
        assert_eq!(
            remaining_frame_time(Duration::from_millis(5)),
            FRAME_INTERVAL - Duration::from_millis(5)
        );
        assert_eq!(remaining_frame_time(Duration::from_secs(1)), Duration::ZERO);
    }

    #[test]
    fn renders_application_text_and_exit_hint() -> io::Result<()> {
        let mut terminal = Terminal::new(TestBackend::new(32, 6))?;
        terminal.draw(|frame| render(frame, "Example", "Ready"))?;
        let buffer = terminal.backend().buffer();
        let row = |y| {
            (0..32)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        };
        assert_eq!(row(0).trim_end(), "Example");
        assert_eq!(row(2).trim_end(), "Ready");
        assert_eq!(row(4).trim_end(), "Esc - Exit");
        Ok(())
    }

    #[test]
    fn tiny_terminal_does_not_panic() -> io::Result<()> {
        let mut terminal = Terminal::new(TestBackend::new(1, 1))?;
        terminal.draw(|frame| render(frame, "Example", "Ready"))?;
        Ok(())
    }
}
