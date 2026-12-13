//! Provisional Tomorrow Night Bright roles from tokens.dark.json and DESIGN.md.
use eframe::egui::Color32;

pub const BG: Color32 = Color32::BLACK;
pub const SURFACE: Color32 = Color32::from_gray(42);
pub const FG: Color32 = Color32::from_gray(234);
pub const MUTED: Color32 = Color32::from_rgb(150, 152, 150);
pub const PRIMARY: Color32 = Color32::from_rgb(122, 166, 218);
pub const FOCUS: Color32 = Color32::from_rgb(231, 197, 71);
pub const SUCCESS: Color32 = Color32::from_rgb(185, 202, 74);
pub const INFO: Color32 = Color32::from_rgb(112, 192, 177);
pub const STRIPE: [Color32; 6] = [
    Color32::from_rgb(213, 78, 83),
    Color32::from_rgb(231, 140, 69),
    FOCUS,
    SUCCESS,
    INFO,
    PRIMARY,
];

pub const BODY: f32 = 14.;
pub const LEAD: f32 = 17.;
pub const INTENT: f32 = 21.;
pub const GAP: f32 = 8.;
pub const PAD: f32 = 16.;
pub const EDGE: f32 = 24.;
pub const GOAL_WIDTH: f32 = 190.;
pub const BUTTON_HEIGHT: f32 = 32.;
