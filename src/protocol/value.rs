#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValueScale {
    Linear { min: f32, max: f32, steps: u32 },
    Logarithmic { min: f32, max: f32, steps: u32 },
    Level,
}

impl ValueScale {
    pub fn decode(self, raw: f32) -> f32 {
        let raw = raw.clamp(0.0, 1.0);
        match self {
            Self::Linear { min, max, steps } => quantize(
                min + raw * (max - min),
                min,
                (max - min) / steps.max(1) as f32,
            ),
            Self::Logarithmic { min, max, steps } => {
                let value = min * (max / min).powf(raw);
                let position = raw * steps.max(1) as f32;
                let lower = min * (max / min).powf(position.floor() / steps.max(1) as f32);
                let upper = min * (max / min).powf(position.ceil() / steps.max(1) as f32);
                if (value - lower).abs() <= (value - upper).abs() {
                    lower
                } else {
                    upper
                }
            }
            Self::Level => decode_level(raw),
        }
    }

    pub fn encode(self, value: f32) -> f32 {
        match self {
            Self::Linear { min, max, steps } => {
                let step = (max - min) / steps.max(1) as f32;
                ((quantize(value, min, step) - min) / (max - min)).clamp(0.0, 1.0)
            }
            Self::Logarithmic { min, max, steps } => {
                let raw = (value.max(min) / min).ln() / (max / min).ln();
                (raw * steps.max(1) as f32).round() / steps.max(1) as f32
            }
            Self::Level => encode_level(value),
        }
    }
}

pub fn decode_level(raw: f32) -> f32 {
    let raw = raw.clamp(0.0, 1.0);
    if raw == 0.0 {
        f32::NEG_INFINITY
    } else if raw <= 0.0625 {
        -90.0 + raw / 0.0625 * 30.0
    } else if raw <= 0.25 {
        -60.0 + (raw - 0.0625) / 0.1875 * 30.0
    } else if raw <= 0.5 {
        -30.0 + (raw - 0.25) / 0.25 * 20.0
    } else {
        -10.0 + (raw - 0.5) / 0.5 * 20.0
    }
}

pub fn encode_level(db: f32) -> f32 {
    if !db.is_finite() || db <= -90.0 {
        0.0
    } else if db <= -60.0 {
        ((db + 90.0) / 30.0 * 0.0625).clamp(0.0, 0.0625)
    } else if db <= -30.0 {
        0.0625 + (db + 60.0) / 30.0 * 0.1875
    } else if db <= -10.0 {
        0.25 + (db + 30.0) / 20.0 * 0.25
    } else {
        (0.5 + (db + 10.0) / 20.0 * 0.5).clamp(0.0, 1.0)
    }
}

fn quantize(value: f32, min: f32, step: f32) -> f32 {
    if step <= 0.0 {
        value
    } else {
        min + ((value - min) / step).round() * step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_level_piecewise() {
        assert_eq!(decode_level(0.0), f32::NEG_INFINITY);
        assert!((decode_level(0.5) + 10.0).abs() < f32::EPSILON);
        assert!((decode_level(1.0) - 10.0).abs() < f32::EPSILON);
        assert_eq!(encode_level(-90.0), 0.0);
        for db in [-89.0, -60.0, -30.0, -10.0, 0.0, 10.0] {
            assert!((decode_level(encode_level(db)) - db).abs() < 0.001);
        }
    }

    #[test]
    fn quantizes_linear_and_log_values() {
        let linear = ValueScale::Linear {
            min: -18.0,
            max: 18.0,
            steps: 144,
        };
        assert_eq!(linear.decode(linear.encode(-5.0)), -5.0);
        let log = ValueScale::Logarithmic {
            min: 20.0,
            max: 20_000.0,
            steps: 200,
        };
        assert!((log.decode(log.encode(1000.0)) - 1000.0).abs() < 10.0);
    }
}
