//! Presentation-only timing for the approved 4.5-second opening.
pub(super) const DURATION: f32 = 4.5;

#[derive(Debug, Clone, Copy)]
pub(super) struct Pose {
    pub studio_alpha: f32,
    pub studio_scale: f32,
    pub wordmark_alpha: f32,
    pub wordmark_y: f32,
    pub hero_alpha: f32,
    pub hero_y: f32,
    pub radar_alpha: f32,
    pub radar_angle: f32,
}

fn unit(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

fn out(value: f32) -> f32 {
    1.0 - (1.0 - unit(value)).powi(4)
}

pub(super) fn pose(seconds: f32) -> Pose {
    let seconds = seconds.clamp(0.0, DURATION);
    let reveal = out((seconds - 1.8) / 0.55);
    let wordmark = out((seconds - 0.55) / 0.55);
    let studio = 1.0 - unit((seconds - 1.65) / 0.4);
    Pose {
        studio_alpha: studio,
        studio_scale: 0.94 + 0.06 * out(seconds / 0.5),
        wordmark_alpha: wordmark * studio,
        wordmark_y: 12.0 * (1.0 - wordmark),
        hero_alpha: reveal,
        hero_y: 20.0 * (1.0 - reveal),
        radar_alpha: unit((seconds - 2.0) / 0.4),
        radar_angle: (-70.0 + 305.0 * unit((seconds - 2.0) / 2.5)).to_radians(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_precedes_title_and_title_holds_at_the_end() {
        assert_eq!(pose(0.0).studio_alpha, 1.0);
        assert_eq!(pose(0.0).hero_alpha, 0.0);
        assert_eq!(pose(0.0).wordmark_alpha, 0.0);
        assert!(pose(0.8).wordmark_alpha > 0.0 && pose(0.8).hero_alpha == 0.0);
        assert_eq!(pose(1.25).wordmark_alpha, 1.0);
        assert!(pose(1.9).studio_alpha > 0.0 && pose(1.9).hero_alpha > 0.0);
        assert_eq!(pose(2.5).studio_alpha, 0.0);
        assert_eq!(pose(2.5).hero_alpha, 1.0);
        assert_eq!(pose(DURATION).hero_y, 0.0);
        assert_eq!(pose(DURATION + 60.0).hero_alpha, 1.0);
    }

    #[test]
    fn all_sampled_poses_are_finite_and_bounded() {
        for index in -30..300 {
            let p = pose(index as f32 / 30.0);
            for alpha in [
                p.studio_alpha,
                p.wordmark_alpha,
                p.hero_alpha,
                p.radar_alpha,
            ] {
                assert!((0.0..=1.0).contains(&alpha));
            }
            assert!(p.radar_angle.is_finite());
            assert!((0.94..=1.0).contains(&p.studio_scale));
            assert!((0.0..=20.0).contains(&p.hero_y));
            assert!((0.0..=12.0).contains(&p.wordmark_y));
        }
    }
}
