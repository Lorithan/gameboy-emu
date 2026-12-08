use std::ops::{Add, AddAssign, Div, Mul};

pub const NATIVE_RATE: u32 = 1_048_576;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StereoFrame {
    pub left: f32, // -1.0..=1.0
    pub right: f32,
}

impl StereoFrame {
    pub fn new(left: f32, right: f32) -> Self {
        Self { left, right }
    }

    pub fn zero() -> Self {
        Self::default()
    }
}

impl Add for StereoFrame {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            left: self.left + rhs.left,
            right: self.right + rhs.right,
        }
    }
}

impl AddAssign for StereoFrame {
    fn add_assign(&mut self, rhs: Self) {
        self.left += rhs.left;
        self.right += rhs.right;
    }
}

impl Div<usize> for StereoFrame {
    type Output = Self;

    fn div(self, rhs: usize) -> Self::Output {
        let rhs = rhs as f32;

        Self {
            left: self.left / rhs,
            right: self.right / rhs,
        }
    }
}

impl Mul<f32> for StereoFrame {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        Self {
            left: self.left * rhs,
            right: self.right * rhs,
        }
    }
}

pub struct Resampler {
    accumulator: u32,
    output_rate: u32,
    output_frame: StereoFrame,
    count: usize,
}

impl Resampler {
    pub fn new(output_rate: u32) -> Self {
        Self {
            output_rate,
            accumulator: 0,
            output_frame: StereoFrame::zero(),
            count: 0,
        }
    }

    pub fn resample(&mut self, native: &[StereoFrame], out: &mut Vec<StereoFrame>) {
        for &frame in native {
            self.count += 1;
            self.output_frame += frame;
            self.accumulator += self.output_rate;

            if self.accumulator >= NATIVE_RATE {
                out.push(self.output_frame / self.count);
                self.output_frame = StereoFrame::zero();
                self.count = 0;
                self.accumulator -= NATIVE_RATE;
            }
        }
    }
}

pub struct HighPass {
    k: f64,
    left_capacitor: f64,
    right_capacitor: f64,
}

impl HighPass {
    const BASE_FREQUENCY: f64 = 4_194_304.0;
    const CHARGE_FACTOR_PER_TICK: f64 = 0.999958;

    pub fn new(rate: u32) -> Self {
        let ticks_per_frame = Self::BASE_FREQUENCY / rate as f64;
        let k = Self::CHARGE_FACTOR_PER_TICK.powf(ticks_per_frame);

        Self {
            k,
            left_capacitor: 0.0,
            right_capacitor: 0.0,
        }
    }

    pub fn filter(&mut self, out: &mut [StereoFrame]) {
        for frame in out {
            let StereoFrame { left, right } = *frame;
            let left = left as f64;
            let right = right as f64;

            let left_out = left - self.left_capacitor;
            let right_out = right - self.right_capacitor;
            self.left_capacitor = left - (left_out * self.k);
            self.right_capacitor = right - (right_out * self.k);

            frame.left = left_out as f32;
            frame.right = right_out as f32;
        }
    }
}
