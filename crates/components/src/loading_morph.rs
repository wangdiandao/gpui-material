use std::{f32::consts::TAU, sync::LazyLock};

use gpui::{Bounds, Path, Pixels, px};
use gpui_material_foundation::{LoopClock, ShapeMorphSequence};
use gpui_material_theme::MaterialShape;
use web_time::Instant;

pub(crate) const MORPH_INTERVAL: f32 = 0.65;

pub(crate) static INDETERMINATE_SHAPES: LazyLock<ShapeMorphSequence> = LazyLock::new(|| {
    ShapeMorphSequence::new(
        [
            MaterialShape::SoftBurst,
            MaterialShape::Cookie9Sided,
            MaterialShape::Pentagon,
            MaterialShape::Pill,
            MaterialShape::Sunny,
            MaterialShape::Cookie4Sided,
            MaterialShape::Oval,
        ],
        true,
    )
    .expect("default indeterminate loading sequence has seven shapes")
});

pub(crate) struct IndeterminateMotion {
    clock: LoopClock,
    visible: bool,
}

impl Default for IndeterminateMotion {
    fn default() -> Self {
        Self {
            clock: LoopClock::default(),
            visible: true,
        }
    }
}

impl IndeterminateMotion {
    pub(crate) fn is_visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn set_visible(&mut self, visible: bool, now: Instant) {
        if self.visible != visible {
            self.visible = visible;
            if !visible {
                self.clock.pause(now);
            }
        }
    }

    pub(crate) fn phase(&mut self, now: Instant, running: bool, reduced: bool) -> f32 {
        self.clock.advance(now, running, reduced).as_secs_f32() / MORPH_INTERVAL
    }
}

pub(crate) struct MorphSample {
    pub(crate) step: usize,
    pub(crate) progress: f32,
    pub(crate) angle: f32,
}

pub(crate) fn indeterminate_sample(sequence: &ShapeMorphSequence, phase: f32) -> MorphSample {
    let phase = if phase.is_finite() && phase >= 0. {
        phase
    } else {
        0.
    };
    let count = sequence.step_count();
    let step_floor = phase.floor();
    let step = step_floor as usize % count;
    let time = phase.fract() * MORPH_INTERVAL;
    let frequency = 200_f32.sqrt();
    let damped = frequency * 0.8 * time;
    let progress =
        (1. - (-0.6 * frequency * time).exp() * (damped.cos() + 0.75 * damped.sin())).clamp(0., 1.);
    MorphSample {
        step,
        progress,
        angle: (phase * MORPH_INTERVAL / 4.666 + (1. + step_floor + progress) / 4.) * TAU,
    }
}

impl MorphSample {
    pub(crate) fn path(
        self,
        bounds: Bounds<Pixels>,
        extent: f32,
        sequence: &ShapeMorphSequence,
    ) -> Option<Path> {
        sequence
            .sample_step_in_envelope(self.step, self.progress, bounds, px(extent), self.angle)
            .map(|shape| shape.fill_path().clone())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{point, size};

    use super::*;

    #[test]
    fn indeterminate_shapes_and_samples_cover_seven_step_cycle_with_valid_geometry() {
        let shapes = &*INDETERMINATE_SHAPES;
        assert_eq!(shapes.step_count(), 7);

        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(48.), px(48.)));
        for step in 0..14 {
            for frac in [0., 0.25, 0.5, 0.85] {
                let sample = indeterminate_sample(shapes, step as f32 + frac);
                assert_eq!(sample.step, step % 7);
                assert!((0. ..=1.).contains(&sample.progress));
                assert!(sample.angle.is_finite());
                assert!(sample.path(bounds, 38., shapes).is_some());
            }
        }

        // Negative and non-finite phases clamp cleanly to phase 0.
        let zero = indeterminate_sample(shapes, 0.);
        for invalid in [-1., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let sample = indeterminate_sample(shapes, invalid);
            assert_eq!(sample.step, zero.step);
            assert_eq!(sample.progress, zero.progress);
            assert_eq!(sample.angle, zero.angle);
        }
    }

    #[test]
    fn indeterminate_motion_pauses_offscreen_and_resets_under_reduced_motion() {
        let now = Instant::now();
        let at = |ms| now + Duration::from_millis(ms);
        let mut motion = IndeterminateMotion::default();
        assert!(motion.is_visible());

        assert_eq!(motion.phase(at(0), true, false), 0.);
        let running_phase = motion.phase(at(650), true, false);
        assert!((running_phase - 1.).abs() < 1e-4);

        motion.set_visible(false, at(650));
        assert!(!motion.is_visible());
        assert!((motion.phase(at(2000), false, false) - running_phase).abs() < 1e-4);

        motion.set_visible(true, at(2000));
        assert!(motion.is_visible());
        // Reduced motion resets phase to zero.
        assert_eq!(motion.phase(at(2500), false, true), 0.);
    }
}
