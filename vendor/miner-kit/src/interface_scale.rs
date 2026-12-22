// ! The desktop window's interface size, in percent: the webview's own zoom,
// so every page scales as one, text, pictures and spacing alike.
pub const INTERFACE_SCALES: [u16; 6] = [80, 90, 100, 110, 125, 150];

pub const DEFAULT_INTERFACE_SCALE: u16 = 100;

pub fn is_interface_scale(percent: u16) -> bool {
    INTERFACE_SCALES.contains(&percent)
}

pub fn zoom_factor(percent: u16) -> f64 {
    f64::from(percent) / 100.0
}
