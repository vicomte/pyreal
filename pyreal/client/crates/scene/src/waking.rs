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

/// The same once the return was set back [`PATIENCE`] times, ms: the player's settings are slow
/// here, and only a frame on its way to a driver's reset still holds them back.
pub const DANGER_MS: f64 = 1000.0;

/// Steps back after which only [`DANGER_MS`] counts as slow.
const PATIENCE: u32 = 3;

/// Frames, none of them slow, before a step.
const EASY: u32 = 8;

/// The most frames asked for, after steps back doubled it.
const MOST_EASY: u32 = 32;

/// The last step, with the player's own settings: the return is over once it holds. Before it,
/// half the size, three quarters and all of it without the costly effects, then the sun's
/// shadows, the lamps' with ambient occlusion, and the air, smoke and mirrors; light's bounce
/// comes with the last.
const LAST: u8 = 6;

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
    /// Steps taken back.
    backs: u32,
    /// The step last set back from by a frame of [`DANGER_MS`].
    danger: Option<u8>,
    /// The return stopped short: the step after this one is dangerous here.
    settled: bool,
}

impl Default for Waking {
    fn default() -> Self {
        Self {
            step: 0,
            easy: 0,
            need: EASY,
            backs: 0,
            danger: None,
            settled: false,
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
        s.lamp_rays &= self.step >= 4;
        s.ambient_occlusion &= self.step >= 4;
        s.mirror_rays &= self.step >= 5;
        s.smoke &= self.step >= 5;
        if self.step < 5 {
            s.god_rays = 0;
        }
        s.bounce &= self.step >= LAST;
        s
    }

    /// Whether the return stopped at a step short of the player's settings, the next one having
    /// twice brought a frame near a driver's reset.
    #[must_use]
    pub const fn settled(&self) -> bool {
        self.settled
    }

    /// Takes a world frame's time, ms, the GPU's work on it included, and whether land is still
    /// being placed, whose frames say little of the whole world's.
    pub fn note(&mut self, ms: f64, loading: bool) -> Step {
        let slow = if loading || self.backs >= PATIENCE {
            DANGER_MS
        } else {
            SLOW_MS
        };
        if ms >= slow {
            self.easy = 0;
            // Nothing is lower than the first step, so a slow frame there asks for no more.
            if self.step == 0 {
                return Step::Held;
            }
            if ms >= DANGER_MS && !loading {
                self.settled = self.danger == Some(self.step);
                self.danger = Some(self.step);
            }
            self.step -= 1;
            if !loading {
                self.backs += 1;
                self.need = (self.need * 2).min(MOST_EASY);
            }
            return Step::Changed;
        }
        if loading {
            return Step::Held;
        }
        self.easy += 1;
        if self.easy < self.need {
            return Step::Held;
        }
        self.easy = 0;
        self.need = EASY;
        if self.step >= LAST {
            return Step::Done;
        }
        self.step += 1;
        Step::Changed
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
            lamp_rays: true,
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

    /// Easy frames bring the size back first, then the effects a few at a time, and the return
    /// ends only once the player's own settings held.
    #[test]
    fn easy_frames_bring_the_world_back_in_steps() {
        let mut w = Waking::default();
        let mut seen = Vec::new();
        loop {
            let s = w.limit(whole());
            seen.push((
                s.render_scale,
                [s.shadows, s.lamp_rays, s.god_rays > 0, s.bounce],
            ));
            let (frames, step) = until_step(&mut w, 50.0);
            assert_eq!(frames, EASY);
            if step == Step::Done {
                assert!(s == whole(), "the last step is the player's settings");
                break;
            }
        }
        assert_eq!(
            seen,
            [
                (Some(0.5), [false; 4]),
                (Some(0.75), [false; 4]),
                (Some(1.0), [false; 4]),
                (Some(1.0), [true, false, false, false]),
                (Some(1.0), [true, true, false, false]),
                (Some(1.0), [true, true, true, false]),
                (Some(1.0), [true; 4]),
            ]
        );
    }

    /// A slow frame goes a step back and asks for more easy frames, once: the next step asks for
    /// the usual number. At the first step it asks for no more.
    #[test]
    fn a_slow_frame_steps_back_and_asks_for_more() {
        let mut w = Waking::default();
        for _ in 0..40 {
            assert_eq!(w.note(1400.0, false), Step::Held);
        }
        assert_eq!(until_step(&mut w, 50.0), (EASY, Step::Changed));
        assert_eq!(w.note(1400.0, false), Step::Changed);
        assert_eq!(w.limit(whole()).render_scale, Some(0.5));
        assert_eq!(until_step(&mut w, 50.0), (EASY * 2, Step::Changed));
        assert_eq!(until_step(&mut w, 50.0), (EASY, Step::Changed));
    }

    /// Settings that are slow here come back all the same after a few tries; a frame on its way
    /// to a driver's reset still steps back.
    #[test]
    fn slow_settings_come_back_after_a_few_tries() {
        let mut w = Waking::default();
        let mut frames = 0;
        loop {
            // Slow from the sun's shadows on.
            let ms = if w.step >= 3 { 300.0 } else { 100.0 };
            frames += 1;
            if w.note(ms, false) == Step::Done {
                break;
            }
            assert!(frames < 200, "the return never ends");
        }
        let mut w = Waking {
            step: LAST,
            backs: PATIENCE,
            ..Waking::default()
        };
        assert_eq!(w.note(1400.0, false), Step::Changed);
        assert_eq!(w.step, LAST - 1);
    }

    /// A step that twice brings a frame near a driver's reset is not tried again: the return
    /// stays at the step before it.
    #[test]
    fn a_dangerous_step_is_tried_twice_only() {
        let mut w = Waking::default();
        let mut dangers = 0;
        let mut frames = 0;
        while !w.settled() {
            let ms = if w.step == LAST { 1200.0 } else { 100.0 };
            dangers += u32::from(ms > DANGER_MS);
            assert_ne!(w.note(ms, false), Step::Done);
            frames += 1;
            assert!(frames < 200, "it never settles");
        }
        assert_eq!((dangers, w.step), (2, LAST - 1));
    }

    /// Frames drawn while land is being placed neither count towards a step nor undo the count,
    /// and slow ones ask for nothing more.
    #[test]
    fn frames_while_land_loads_do_not_count() {
        let mut w = Waking::default();
        for _ in 0..EASY - 1 {
            assert_eq!(w.note(20.0, false), Step::Held);
        }
        for _ in 0..500 {
            assert_eq!(w.note(400.0, true), Step::Held);
        }
        assert_eq!(until_step(&mut w, 20.0).0, 1);
    }

    /// A player's own smaller scale and effects left off stay so, a dynamic scale is the player's
    /// again past three quarters, and nothing that loads the land again changes.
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
