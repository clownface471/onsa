//! Float samples as the integers a device takes.

/// A float sample as a `valid`-bit integer. A sample that came from an
/// integer file of at most `valid` bits comes back exactly as it was.
pub(crate) fn quantize(sample: f32, valid: u16) -> i32 {
    let scale = (1i64 << (valid - 1)) as f32;
    let top = ((1i64 << (valid - 1)) - 1) as f32;
    // `as` saturates, which covers the 32-bit top that f32 cannot spell.
    (sample * scale).round().clamp(-scale, top) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_samples_come_back_exactly() {
        for value in [-8_388_608i32, -1, 0, 1, 1234567, 8_388_607] {
            let sample = value as f32 / 8_388_608.0;
            assert_eq!(quantize(sample, 24), value);
            assert_eq!(quantize(sample, 32), value << 8);
        }
        for value in [-32768i32, -1, 0, 1, 32767] {
            assert_eq!(quantize(value as f32 / 32768.0, 16), value);
        }
    }

    #[test]
    fn full_scale_is_held_at_the_top() {
        assert_eq!(quantize(1.0, 16), 32767);
        assert_eq!(quantize(1.0, 24), 8_388_607);
        assert_eq!(quantize(1.0, 32), i32::MAX);
        assert_eq!(quantize(-1.5, 16), -32768);
    }
}
