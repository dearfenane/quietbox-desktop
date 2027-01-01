//! A new theme shows in a circle that grows from the last click. Around it stays a picture of the old one.
use crate::{MainWindow, Motion, Theme, controller::apply_theme};
use slint::{Color, ComponentHandle, Image, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode};
use std::{cell::{Cell, RefCell}, time::{Duration, Instant}};

const LENGTH: f32 = 0.7;

thread_local! {
    /// In physical pixels, like the picture.
    static POINTER: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
    static CLICK: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
    static TIMER: RefCell<Timer> = RefCell::default();
}

pub fn pointer_moved(x: f64, y: f64) {
    POINTER.set((x as f32, y as f32));
}

pub fn pointer_pressed() {
    CLICK.set(POINTER.get());
}

pub fn set_theme(ui: &MainWindow, accent: Color, mode: &str) {
    let theme = ui.global::<Theme>();
    let (dark, light, old_mode, shown) = (theme.get_dark_p(), theme.get_light_p(), theme.get_mode(), theme.get_p());
    apply_theme(ui, accent, mode);
    let motion = ui.global::<Motion>();
    if theme.get_p() == shown || !motion.get_on() || !motion.get_allowed() {
        return;
    }
    theme.set_dark_p(dark);
    theme.set_light_p(light);
    theme.set_mode(old_mode);
    // only one circle at a time: the picture must not show one that is still growing
    TIMER.with_borrow(|timer| timer.stop());
    motion.set_old_theme(Image::default());
    let picture = ui.window().take_snapshot();
    apply_theme(ui, accent, mode);
    // without a picture the theme just changes
    let Ok(mut picture) = picture else { return };

    let (x, y) = CLICK.get();
    let (width, height) = (picture.width() as f32, picture.height() as f32);
    let reach = x.max(width - x).hypot(y.max(height - y)) + 1.0;
    motion.set_old_theme(Image::from_rgba8(picture.clone()));
    let (weak, start) = (ui.as_weak(), Instant::now());
    TIMER.with_borrow(|timer| timer.start(TimerMode::Repeated, Duration::from_millis(8), move || {
        let Some(ui) = weak.upgrade() else { return };
        let t = start.elapsed().as_secs_f32() / LENGTH;
        if t >= 1.0 {
            ui.global::<Motion>().set_old_theme(Image::default());
            TIMER.with_borrow(|timer| timer.stop());
            return;
        }
        cut(&mut picture, x, y, reach * t * t * (3.0 - 2.0 * t));
        ui.global::<Motion>().set_old_theme(Image::from_rgba8(picture.clone()));
    }));
}

/// Makes a circle transparent, with a soft edge.
fn cut(picture: &mut SharedPixelBuffer<Rgba8Pixel>, x: f32, y: f32, radius: f32) {
    let width = picture.width() as usize;
    if width == 0 {
        return;
    }
    for (row, pixels) in picture.make_mut_slice().chunks_exact_mut(width).enumerate() {
        let dy = row as f32 + 0.5 - y;
        let outer = (radius + 1.0).powi(2) - dy * dy;
        if outer <= 0.0 {
            continue;
        }
        let clear = (radius * radius - dy * dy).max(0.0).sqrt();
        let (from, to) = ((x - outer.sqrt()).max(0.0) as usize, ((x + outer.sqrt()).max(0.0) as usize + 1).min(width));
        for (column, pixel) in pixels.iter_mut().enumerate().take(to).skip(from) {
            let dx = column as f32 + 0.5 - x;
            let left = if dx.abs() < clear { 0.0 } else { (dx.hypot(dy) - radius).clamp(0.0, 1.0) };
            pixel.a = pixel.a.min((left * 255.0) as u8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hole_grows_over_the_whole_picture() {
        let mut picture = SharedPixelBuffer::new(20, 10);
        picture.make_mut_slice().fill(Rgba8Pixel::new(1, 2, 3, 255));
        cut(&mut picture, 5.0, 5.0, 3.0);
        let alpha = |p: &SharedPixelBuffer<Rgba8Pixel>, x: usize, y: usize| p.as_slice()[y * 20 + x].a;
        assert_eq!((alpha(&picture, 5, 5), alpha(&picture, 12, 5), alpha(&picture, 5, 0)), (0, 255, 255));
        cut(&mut picture, 5.0, 5.0, 30.0);
        assert!(picture.as_slice().iter().all(|p| p.a == 0));
        // a click outside of it, as when the window got smaller
        cut(&mut picture, -50.0, 90.0, 10.0);
        cut(&mut picture, 90.0, 5.0, 10.0);
    }
}
