//! The world brought back a step at a time on an integrated GPU, after Low-Power drew none of it.
//!
//! Such a GPU shares the computer's memory, and what the world is drawn from may have been moved
//! out while another client was in front. Drawn whole at once, the first frames can each take most
//! of the two seconds after which Windows resets the driver, which ends every client running. So
//! the world comes back small and plain, and takes its next step only once its frames come easily.

use crate::settings::Settings;

/// How long no world was drawn before its return is taken in steps.
pub const AWAY: std::time::Duration = std::time::Duration::from_secs(2);

/// A frame's time from which it counts as slow, ms: a step back, well under a driver's reset.
pub const SLOW_MS: f64 = 250.0;

/// Frames in a row, none of them slow, before a step.
const EASY: u32 = 8;

/// The most frames in a row asked for, after slow ones doubled it.
const MOST_EASY: u32 = 128;

/// The steps before the world is whole: half its size, three quarters, all of it without the
/// costly effects, then with its shadows.
const STEPS: u8 = 4;

/// What a frame did to the return.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Nothing: the settings stand.
    Held,
    /// The settings to draw with changed.
    Changed,
    /// The world is whole again.
    Done,
}

/// The world's return, in steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waking {
    step: u8,
    easy: u32,
    need: u32,
}

impl Default for Waking {
    fn default() -> Self {
        Self {
            step: 0,
            easy: 0,
            need: EASY,
        }
    }
}

impl Waking {
    /// The player's settings, less what this step leaves out. Nothing that loads the land again
    /// is touched.
    #[must_use]
    pub fn limit(&self, mut s: Settings) -> Settings {
        let most = match self.step {
            0 => Some(0.5_f32),
            1 => Some(0.75),
            _ => None,
        };
        if let Some(most) = most {
            s.render_scale = Some(s.render_scale.map_or(most, |own| own.min(most)));
        }
        s.shadows &= self.step >= 3;
        s.bounce = false;
        s.ambient_occlusion = false;
        s.mirror_rays = false;
        s.smoke = false;
        s.god_rays = 0;
        s
    }

    /// Takes a world frame's time, ms, the GPU's work on it included, and whether land is still
    /// being placed, whose frames say nothing of the whole world's.
    pub fn note(&mut self, ms: f64, loading: bool) -> Step {
        if ms >= SLOW_MS {
            self.easy = 0;
            self.need = (self.need * 2).min(MOST_EASY);
            if self.step == 0 {
                return Step::Held;
            }
            self.step -= 1;
            return Step::Changed;
        }
        if loading {
            self.easy = 0;
            return Step::Held;
        }
        self.easy += 1;
        if self.easy < self.need {
            return Step::Held;
        }
        self.easy = 0;
        self.step += 1;
        if self.step >= STEPS {
            Step::Done
        } else {
            Step::Changed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pyreal_client_runtime::render_prefs::RenderPreferences;

    fn whole() -> Settings {
        Settings {
            shadows: true,
            bounce: true,
            ambient_occlusion: true,
            mirror_rays: true,
            smoke: true,
            god_rays: 3,
            render_scale: Some(1.0),
            ..Settings::from_preferences(&RenderPreferences::default())
        }
    }

    /// Frames of `ms` until the step changes, and what it then did.
    fn until_step(w: &mut Waking, ms: f64) -> (u32, Step) {
        for n in 1..=1000 {
            let step = w.note(ms, false);
            if step != Step::Held {
                return (n, step);
            }
        }
        panic!("no step in 1000 frames");
    }

    /// Easy frames bring the size back first, then the shadows, then everything.
    #[test]
    fn easy_frames_bring_the_world_back_in_steps() {
        let mut w = Waking::default();
        let mut seen = Vec::new();
        loop {
            let s = w.limit(whole());
            seen.push((s.render_scale, s.shadows, s.bounce));
            if until_step(&mut w, 50.0).1 == Step::Done {
                break;
            }
        }
        assert_eq!(
            seen,
            [
                (Some(0.5), false, false),
                (Some(0.75), false, false),
                (Some(1.0), false, false),
                (Some(1.0), true, false),
            ]
        );
    }

    /// A slow frame goes a step back, and the next step asks for more easy frames.
    #[test]
    fn a_slow_frame_steps_back_and_asks_for_more() {
        let mut w = Waking::default();
        assert_eq!(until_step(&mut w, 50.0), (EASY, Step::Changed));
        assert_eq!(w.note(1400.0, false), Step::Changed);
        assert_eq!(w.limit(whole()).render_scale, Some(0.5));
        assert_eq!(until_step(&mut w, 50.0), (EASY * 2, Step::Changed));
        for _ in 0..40 {
            w.note(1400.0, false);
        }
        assert_eq!(until_step(&mut w, 50.0), (MOST_EASY, Step::Changed));
    }

    /// Frames drawn while land is being placed do not count towards a step.
    #[test]
    fn no_step_is_taken_while_land_loads() {
        let mut w = Waking::default();
        for _ in 0..500 {
            assert_eq!(w.note(20.0, true), Step::Held);
        }
        assert_eq!(until_step(&mut w, 20.0).0, EASY);
    }

    /// A player's own smaller scale and effects left off stay so, a dynamic scale is the player's
    /// again at the whole size, and nothing that loads the land again changes.
    #[test]
    fn the_players_own_settings_are_only_ever_lowered() {
        let mut own = whole();
        own.render_scale = Some(0.4);
        own.shadows = false;
        let mut w = Waking::default();
        assert_eq!(w.limit(own).render_scale, Some(0.4));
        own.render_scale = None;
        assert_eq!(w.limit(own).render_scale, Some(0.5));
        for _ in 0..3 {
            until_step(&mut w, 50.0);
        }
        let s = w.limit(own);
        assert_eq!((s.render_scale, s.shadows), (None, false));
        assert!(s.reach == own.reach && s.smoothing == own.smoothing && s.vsync == own.vsync);
    }
}
