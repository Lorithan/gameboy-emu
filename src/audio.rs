#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StereoFrame {
    pub left: f32, // -1.0..=1.0
    pub right: f32,
}
