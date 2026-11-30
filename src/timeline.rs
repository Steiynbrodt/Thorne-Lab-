//! Visual clock and frame navigation. Physical timestamps come from the source.

pub struct Timeline {
    pub selected: u64,
    pub playing: bool,
    pub loop_playback: bool,
    pub speed: f64,
    pub updates_per_second: u32,
    pub playback_seconds: f64,
    fractional_frame: f64,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            speed: 1.0,
            updates_per_second: 30,
            fractional_frame: 0.0,
            selected: 0,
            playing: false,
            loop_playback: false,
            playback_seconds: 0.0,
        }
    }
}

impl Timeline {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seek(&mut self, index: u64, count: u64) {
        self.selected = index.min(count.saturating_sub(1));
        self.fractional_frame = 0.0;
    }

    pub fn fraction(&self) -> f64 {
        self.fractional_frame
    }

    pub fn seek_between(&mut self, position: f64, count: u64) {
        let position = position.clamp(0.0, count.saturating_sub(1) as f64);
        self.selected = position.floor() as u64;
        self.fractional_frame = position - self.selected as f64;
    }

    pub fn advance(&mut self, elapsed_wall: f64, count: u64) {
        if !self.playing || count < 2 || !elapsed_wall.is_finite() || elapsed_wall <= 0.0 {
            return;
        }
        // At 1× the complete recorded interval takes 12 wall seconds to display.
        self.playback_seconds += elapsed_wall;
        self.fractional_frame += elapsed_wall * self.speed * (count - 1) as f64 / 12.0;
        let nearest = self.fractional_frame.round();
        if (self.fractional_frame - nearest).abs() <= 32.0 * f64::EPSILON * nearest.abs().max(1.0) {
            self.fractional_frame = nearest;
        }
        let frames = self.fractional_frame.floor() as u64;
        self.fractional_frame -= frames as f64;
        let next = self.selected.saturating_add(frames);
        if self.loop_playback {
            self.selected = next % count;
        } else if next >= count - 1 {
            self.seek(count - 1, count);
            self.playing = false;
        } else {
            self.selected = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_update_partition_does_not_control_sample_count() {
        let mut a = Timeline::new();
        let mut b = Timeline::new();
        a.playing = true;
        b.playing = true;
        a.advance(3.0, 257);
        for _ in 0..24 {
            b.advance(0.125, 257);
        }
        assert_eq!(a.selected, 64);
        assert_eq!(a.selected, b.selected);
        b.advance(10.0, 257);
        assert_eq!(b.selected, 256);
        assert!(!b.playing);
    }
}
