#![forbid(unsafe_code)]
//! Craft keyframe animation and linear interpolation engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AniError {
    #[error("empty animation track")]
    EmptyTrack,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    pub time_ms: u64,
    pub value: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Track {
    pub property: String,
    pub keyframes: Vec<Keyframe>,
}

impl Track {
    pub fn new(property: impl Into<String>) -> Self {
        Self {
            property: property.into(),
            keyframes: Vec::new(),
        }
    }

    pub fn add_keyframe(&mut self, time_ms: u64, value: f64) {
        self.keyframes.push(Keyframe { time_ms, value });
        self.keyframes.sort_by_key(|k| k.time_ms);
    }

    pub fn sample(&self, time_ms: u64) -> Result<f64, AniError> {
        if self.keyframes.is_empty() {
            return Err(AniError::EmptyTrack);
        }
        if time_ms <= self.keyframes[0].time_ms {
            return Ok(self.keyframes[0].value);
        }
        let last = self.keyframes[self.keyframes.len() - 1];
        if time_ms >= last.time_ms {
            return Ok(last.value);
        }
        for win in self.keyframes.windows(2) {
            let (a, b) = (win[0], win[1]);
            if time_ms >= a.time_ms && time_ms <= b.time_ms {
                let span = (b.time_ms - a.time_ms) as f64;
                if span == 0.0 {
                    return Ok(b.value);
                }
                let t = (time_ms - a.time_ms) as f64 / span;
                return Ok(a.value + (b.value - a.value) * t);
            }
        }
        Ok(last.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_track_linear_interpolation_aaa() {
        // Arrange
        let mut tr = Track::new("opacity");
        tr.add_keyframe(0, 0.0);
        tr.add_keyframe(1000, 1.0);

        // Act
        let mid = tr.sample(500).unwrap();

        // Assert
        assert!((mid - 0.5).abs() < 1e-6);
    }

    #[test]
    fn test_empty_track_fails_fast_aaa() {
        // Arrange
        let tr = Track::new("x");

        // Act & Assert
        assert_eq!(tr.sample(100), Err(AniError::EmptyTrack));
    }
}
