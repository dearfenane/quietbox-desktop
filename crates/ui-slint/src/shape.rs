//! The wavy shapes of Material 3 Expressive, as SVG paths for Slint's `Path`.
use crate::{MainWindow, Shape};
use slint::ComponentHandle;
use std::{f32::consts::TAU, fmt::Write};

pub fn install(ui: &MainWindow) {
    let s = ui.global::<Shape>();
    s.on_cookie(|lobes, depth, next_lobes, next_depth, part| cookie([(lobes, depth), (next_lobes, next_depth)], part).into());
    s.on_wave(|width, phase, height| wave(width, phase, height).into());
}

fn path(points: impl Iterator<Item = (f32, f32)>) -> String {
    let mut out = String::new();
    for (i, (x, y)) in points.enumerate() {
        let _ = write!(out, "{}{x:.2} {y:.2}", if i == 0 { 'M' } else { 'L' });
    }
    out
}

/// A circle with a wavy outline on a 100 grid. The second wave lies on top of the first, to change from one shape into
/// another. Less than the whole `part` gives an open arc from the top.
fn cookie(waves: [(f32, f32); 2], part: f32) -> String {
    let steps = (120.0 * part.clamp(0.0, 1.0)).ceil().max(1.0) as usize;
    let mut out = path((0..=steps).map(|i| {
        let angle = TAU * part.clamp(0.0, 1.0) * i as f32 / steps as f32;
        let dent: f32 = waves.iter().map(|(lobes, depth)| depth * (1.0 - (lobes * angle).cos()) / 2.0).sum();
        let r = 50.0 * (1.0 - dent);
        (50.0 + r * angle.sin(), 50.0 - r * angle.cos())
    }));
    if part >= 1.0 {
        out.push('Z');
    }
    out
}

/// A wave around y = 0 that is flat at both ends. `phase` runs from 0 to 1.
fn wave(width: f32, phase: f32, height: f32) -> String {
    const LENGTH: f32 = 40.0;
    let steps = (width / 3.0).ceil().max(1.0) as usize;
    path((0..=steps).map(|i| {
        let x = width * i as f32 / steps as f32;
        let calm = (x.min(width - x) / 12.0).clamp(0.0, 1.0);
        (x, height * calm * (TAU * (x / LENGTH - phase)).sin())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_stay_in_their_box() {
        let numbers = |s: &str| s.split(['M', 'L', 'Z', ' ']).filter(|n| !n.is_empty()).map(|n| n.parse::<f32>().unwrap()).collect::<Vec<_>>();
        for part in [0.0, 0.4, 1.0] {
            let c = cookie([(9.0, 0.12), (5.0, 0.14)], part);
            assert!(numbers(&c).iter().all(|n| (0.0..=100.0).contains(n)), "{c}");
            assert_eq!(c.ends_with('Z'), part == 1.0);
        }
        for width in [0.0, 5.0, 300.0] {
            let w = numbers(&wave(width, 0.3, 3.0));
            assert!(w.chunks(2).all(|p| (0.0..=width).contains(&p[0]) && p[1].abs() <= 3.0));
            assert_eq!(w[1], 0.0);
        }
    }
}
