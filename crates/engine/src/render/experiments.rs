//! Reproducible, synthetic renderer comparison. Explicitly run in release CI.
use std::time::{Duration, Instant};

use ratatui::{Terminal, backend::TestBackend};

use super::{Canvas, Color, Layer, Marker, Point, Primitive, Viewport};
use crate::ui::Rect;

const WARMUP: usize = 12;
const SAMPLES: usize = 120;

fn fixture(view: Viewport, marker: Marker, count: usize, frame: usize) -> Canvas {
    let mut canvas = Canvas::new(view, marker);
    let mut stars = Layer::default();
    let points = (0..count).map(|i| {
        let x = ((i * 73 + frame) % 997) as f64 / 997.0;
        let y = ((i * 131) % 991) as f64 / 991.0;
        view.at(x, y)
    }).collect();
    stars.push(Primitive::Points { points, color: Color::DarkGray });
    canvas.push(stars);
    let mut lines = Layer::default();
    for radius in [0.2, 0.4, 0.75] {
        lines.push(Primitive::Circle { center: Point::new(0.0,0.0), radius, color: Color::Gray });
    }
    lines.push(Primitive::Line { from: Point::new(-100.0,0.0), to: Point::new(100.0,0.0), color: Color::Cyan });
    canvas.push(lines);
    let mut bodies = Layer::default();
    let offset = (frame as f64 * 0.025).sin() * 0.4;
    let disk = (-6..=6).flat_map(|x| (-6..=6).filter_map(move |y| {
        (x*x + y*y <= 36).then(|| Point::new(offset + f64::from(x)*0.012, f64::from(y)*0.012))
    })).collect();
    bodies.push(Primitive::Points { points: disk, color: Color::Yellow });
    bodies.push(Primitive::Label { position: Point::new(offset + 0.1, 0.0), text: "BODY".into() });
    canvas.push(bodies);
    canvas
}

fn summary(samples: &mut [Duration]) -> (f64, f64) {
    samples.sort_unstable();
    let mean = samples.iter().map(Duration::as_secs_f64).sum::<f64>() * 1000.0 / samples.len() as f64;
    let index = (samples.len() * 95).div_ceil(100) - 1;
    (mean, samples[index].as_secs_f64() * 1000.0)
}

#[test]
#[ignore = "explicit release-mode experiment in CI"]
fn marker_comparison() -> std::io::Result<()> {
    println!("PERF marker,size,points,samples,prepare_mean_ms,render_mean_ms,render_p95_ms,occupied_cells");
    for (width, height) in [(80,24),(160,48)] {
        let area = Rect::new(0,0,width,height);
        let view = Viewport::fit(area,1.0,2.0).unwrap();
        for count in [180,1800] {
            for marker in [Marker::Braille, Marker::HalfBlock, Marker::Block] {
                let mut terminal = Terminal::new(TestBackend::new(width,height))?;
                let mut preparation = Vec::with_capacity(SAMPLES);
                let mut render = Vec::with_capacity(SAMPLES);
                for i in 0..WARMUP+SAMPLES {
                    let start = Instant::now();
                    let canvas = fixture(view,marker,count,i);
                    let prepare = start.elapsed();
                    let start = Instant::now();
                    terminal.draw(|frame| canvas.render(frame,area))?;
                    let drawn = start.elapsed();
                    if i >= WARMUP {
                        preparation.push(prepare);
                        render.push(drawn);
                    }
                }
                let buffer = terminal.backend().buffer();
                let occupied = (0..height).map(|y| (0..width).filter(|&x| {
                    let cell = &buffer[(x,y)];
                    cell.symbol() != " " || cell.bg != Color::Black
                }).count()).sum::<usize>();
                assert!(occupied > 0 && occupied <= usize::from(width)*usize::from(height));
                let (prepare_mean, _) = summary(&mut preparation);
                let (render_mean, render_p95) = summary(&mut render);
                println!("PERF {marker:?},{width}x{height},{count},{SAMPLES},{prepare_mean:.6},{render_mean:.6},{render_p95:.6},{occupied}");
            }
        }
    }
    Ok(())
}
