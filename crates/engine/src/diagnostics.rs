//! Runtime measurements and scene-supplied diagnostic context.
use std::{num::NonZeroU16, time::Duration};

use crate::{Event, Screen, render::Marker, ui::{Rect, Theme, Tone, hit}};

/// Metadata is supplied by the active scene; unavailable values stay absent.
#[derive(Clone, Copy, Default)]
pub struct SceneInfo {
    pub name: Option<&'static str>,
    pub objects: Option<usize>,
    pub zoom: Option<f64>,
    pub marker: Option<Marker>,
}

/// Measurements for the preceding completed frame, including its wait.
#[derive(Clone, Copy, Debug)]
pub struct FrameMetrics {
    pub frame: Duration,
    pub update: Duration,
    pub render: Duration,
}

impl FrameMetrics {
    pub fn fps(self) -> Option<f64> {
        (!self.frame.is_zero()).then(|| 1.0 / self.frame.as_secs_f64())
    }
}

pub(crate) struct Diagnostics {
    target: NonZeroU16,
    pub(crate) metrics: Option<FrameMetrics>,
    visible: bool,
    area: Rect,
    theme: Theme,
}

impl Diagnostics {
    pub(crate) fn new(target: NonZeroU16) -> Self {
        Self { target, metrics: None, visible: false, area: Rect::default(), theme: Theme::default() }
    }

    pub(crate) fn toggle(&mut self) { self.visible = !self.visible; }

    pub(crate) fn captures(&self, event: Event) -> bool {
        self.visible && matches!(event, Event::Mouse(mouse) if hit(self.area, mouse.column, mouse.row))
    }

    fn lines(&self, size: (u16, u16), info: SceneInfo) -> [String; 9] {
        let ms = |value: Duration| format!("{:.3} ms", value.as_secs_f64() * 1000.0);
        let metric = |select: fn(FrameMetrics) -> Duration| {
            self.metrics.map_or_else(|| "N/A".into(), |m| ms(select(m)))
        };
        [
            format!("FPS:{}", self.metrics.and_then(FrameMetrics::fps).map_or_else(|| "N/A".into(), |v| format!("{v:.1}"))),
            format!("Frame:{}", metric(|m| m.frame)),
            format!("Update:{}", metric(|m| m.update)),
            format!("Render:{}", metric(|m| m.render)),
            format!("Terminal:{}x{}", size.0, size.1),
            format!("Scene:{}", info.name.unwrap_or("N/A")),
            format!("Objects:{}", info.objects.map_or_else(|| "N/A".into(), |v| v.to_string())),
            format!("Zoom:{}", info.zoom.map_or_else(|| "N/A".into(), |v| format!("{v:.2}x"))),
            format!("Marker:{}", info.marker.map_or_else(|| "N/A".into(), |v| format!("{v:?}"))),
        ]
    }

    pub(crate) fn render(&mut self, screen: &mut Screen<'_, '_>, info: SceneInfo) {
        let bounds = screen.area();
        self.area = Rect::new(bounds.x, bounds.y, bounds.width.min(36), bounds.height.min(13));
        if !self.visible || self.area.width < 3 || self.area.height < 3 {
            self.area = Rect::default();
            return;
        }
        screen.panel(self.area, "DIAGNOSTICS", &self.theme);
        let lines = self.lines(screen.size(), info);
        let target = format!("Target:{} FPS | F3 close", self.target);
        for (i, line) in lines.iter().chain(std::iter::once(&target)).enumerate() {
            if i + 2 >= usize::from(self.area.height) { break; }
            let row = Rect::new(self.area.x + 1, self.area.y + 1 + i as u16, self.area.width - 2, 1);
            screen.label(row, line, Tone::Normal, &self.theme);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn full_frame_interval_and_missing_values_are_reported() {
        let mut d = Diagnostics::new(NonZeroU16::new(60).unwrap());
        let info = SceneInfo::default();
        assert_eq!(d.lines((80,24), info)[0], "FPS:N/A");
        d.metrics = Some(FrameMetrics {
            frame: Duration::from_millis(20),
            update: Duration::from_millis(2),
            render: Duration::from_millis(3),
        });
        let lines = d.lines((80,24), info);
        assert_eq!(lines[0], "FPS:50.0");
        assert_eq!(lines[1], "Frame:20.000 ms");
        assert_eq!(lines[2], "Update:2.000 ms");
        assert_eq!(lines[3], "Render:3.000 ms");
        assert_eq!(lines[7], "Zoom:N/A");
        assert_eq!(lines[8], "Marker:N/A");
        assert!(FrameMetrics { frame: Duration::ZERO, update: Duration::ZERO, render: Duration::ZERO }.fps().is_none());
    }

    #[test]
    fn overlay_toggles_and_survives_tiny_terminal() -> std::io::Result<()> {
        let mut d = Diagnostics::new(NonZeroU16::new(60).unwrap());
        let mut terminal = Terminal::new(TestBackend::new(40, 16))?;
        let info = SceneInfo { name: Some("Fixture"), objects: Some(3), zoom: Some(2.0), marker: Some(Marker::Braille) };
        let row = |terminal: &Terminal<TestBackend>, y| (0..40).map(|x| terminal.backend().buffer()[(x,y)].symbol()).collect::<String>();
        terminal.draw(|frame| d.render(&mut Screen::new(frame), info))?;
        assert!(!row(&terminal, 0).contains("DIAGNOSTICS"));
        d.toggle();
        terminal.draw(|frame| d.render(&mut Screen::new(frame), info))?;
        assert!(row(&terminal, 0).contains("DIAGNOSTICS"));
        assert!(row(&terminal, 6).contains("Scene:Fixture"));
        assert!(row(&terminal, 7).contains("Objects:3"));
        assert!(row(&terminal, 8).contains("Zoom:2.00x"));
        assert!(row(&terminal, 9).contains("Marker:Braille"));
        assert!(row(&terminal, 10).contains("Target:60"));
        d.toggle();
        terminal.draw(|frame| d.render(&mut Screen::new(frame), info))?;
        assert!(!row(&terminal, 0).contains("DIAGNOSTICS"));
        d.toggle();
        terminal.backend_mut().resize(1,1);
        terminal.draw(|frame| d.render(&mut Screen::new(frame), info))?;
        assert_eq!(d.area, Rect::default());
        Ok(())
    }
}
