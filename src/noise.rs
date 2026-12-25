use std::f64::consts::TAU;

use crate::random::Random;

/// A smooth random value from -1 to 1 for each angle. It repeats after a full turn.
pub struct Noise([Wave; 5]);

struct Wave {
    frequency: f64,
    amplitude: f64,
    phase: f64,
}

impl Noise {
    pub fn new(frequencies: [f64; 5], random: &mut Random) -> Self {
        let mut waves = frequencies.map(|frequency| Wave {
            frequency,
            amplitude: (0.5 + 0.5 * random.next()) / frequency,
            phase: TAU * random.next(),
        });
        let total: f64 = waves.iter().map(|wave| wave.amplitude).sum();
        for wave in &mut waves {
            wave.amplitude /= total;
        }
        Self(waves)
    }

    pub fn value(&self, angle: f64) -> f64 {
        self.0
            .iter()
            .map(|wave| wave.amplitude * (wave.frequency * angle + wave.phase).cos())
            .sum()
    }
}
