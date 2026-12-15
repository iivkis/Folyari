use std::io::{self, stdout};

use crossterm::{
    cursor::{Hide, Show},
    execute,
    event::{DisableMouseCapture, EnableMouseCapture},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

/// Owns the terminal modes changed by the runtime, including partial initialization.
pub(crate) struct Session {
    raw: bool,
    alternate: bool,
    cursor_hidden: bool,
    mouse: bool,
}

impl Session {
    pub(crate) fn enter() -> io::Result<Self> {
        let mut session = Self {
            raw: false,
            alternate: false,
            cursor_hidden: false,
            mouse: false,
        };

        enable_raw_mode()?;
        session.raw = true;
        // A write can partially succeed before returning an error.
        session.alternate = true;
        execute!(stdout(), EnterAlternateScreen)?;
        session.cursor_hidden = true;
        execute!(stdout(), Hide)?;
        session.mouse = true;
        execute!(stdout(), EnableMouseCapture)?;
        Ok(session)
    }

    /// Attempt every cleanup operation even if an earlier operation fails.
    pub(crate) fn restore(&mut self) -> io::Result<()> {
        let mut first_error = None;
        if self.mouse {
            match execute!(stdout(), DisableMouseCapture) {
                Ok(()) => self.mouse = false,
                Err(error) => first_error = Some(error),
            }
        }
        if self.cursor_hidden {
            match execute!(stdout(), Show) {
                Ok(()) => self.cursor_hidden = false,
                Err(error) => { first_error.get_or_insert(error); }
            }
        }
        if self.alternate {
            match execute!(stdout(), LeaveAlternateScreen) {
                Ok(()) => self.alternate = false,
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        if self.raw {
            match disable_raw_mode() {
                Ok(()) => self.raw = false,
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // Best effort on unwinding or partial initialization. Explicit shutdown
        // reports errors, and Drop retries any unfinished restoration.
        let _ = self.restore();
    }
}
