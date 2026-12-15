//! Terminal application runtime and scene API.

mod app;
mod event;
mod scene;
mod screen;
mod terminal;
pub mod ui;
pub mod render;

pub use app::run;
pub use event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
pub use scene::{Scene, Transition};
pub use screen::Screen;
