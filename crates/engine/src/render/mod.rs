//! Procedural terminal graphics. The application supplies geometry and layers.

mod canvas;
mod geometry;

pub use canvas::{Canvas, Layer, Marker, Primitive};
pub use geometry::{Point, Viewport};
pub use ratatui::style::Color;

#[cfg(test)]
mod experiments;
