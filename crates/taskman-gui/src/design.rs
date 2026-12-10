use rune::{col, text, tok, Color, El};

pub use tok::type_ as type_;

pub mod space {
    pub const TIGHT: f32 = 2.0;
    pub const S1: f32 = 4.0;
    pub const S2: f32 = 8.0;
    pub const S3: f32 = 12.0;
    pub const S4: f32 = 16.0;
    pub const CONTENT_X: f32 = 24.0;
    pub const CONTENT_Y: f32 = 20.0;
}

pub mod radius {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 6.0;
    pub const MD: f32 = 10.0;
}

pub const TITLEBAR_HEIGHT: f32 = 48.0;
pub const NAV_RAIL_WIDTH: f32 = 184.0;
pub const BAR_HEIGHT: f32 = 8.0;

pub const ACCENT: Color = Color {
    r: 0.35,
    g: 0.85,
    b: 0.77,
    a: 1.0,
};
pub const CPU: Color = Color {
    r: 0.36,
    g: 0.82,
    b: 0.57,
    a: 1.0,
};
pub const MEMORY: Color = Color {
    r: 0.33,
    g: 0.68,
    b: 0.94,
    a: 1.0,
};
pub const SWAP: Color = Color {
    r: 0.94,
    g: 0.72,
    b: 0.34,
    a: 1.0,
};
pub const TEXT_ON_ACCENT: Color = Color {
    r: 0.04,
    g: 0.12,
    b: 0.13,
    a: 1.0,
};

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Color,
    pub card: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub indicator: Color,
    pub hover: Color,
    pub press: Color,
    pub control_off: Color,
}

pub const fn theme() -> Theme {
    Theme {
        bg: Color {
            r: 0.035,
            g: 0.055,
            b: 0.075,
            a: 1.0,
        },
        card: Color {
            r: 0.065,
            g: 0.095,
            b: 0.125,
            a: 1.0,
        },
        text: Color {
            r: 0.86,
            g: 0.91,
            b: 0.95,
            a: 1.0,
        },
        text_secondary: Color {
            r: 0.50,
            g: 0.59,
            b: 0.67,
            a: 1.0,
        },
        indicator: Color {
            r: 0.075,
            g: 0.20,
            b: 0.22,
            a: 1.0,
        },
        hover: Color {
            r: 0.10,
            g: 0.15,
            b: 0.19,
            a: 1.0,
        },
        press: Color {
            r: 0.13,
            g: 0.22,
            b: 0.25,
            a: 1.0,
        },
        control_off: Color {
            r: 0.12,
            g: 0.17,
            b: 0.21,
            a: 1.0,
        },
    }
}

pub fn panel(key: impl Into<String>) -> El {
    col()
        .key(key)
        .radius(radius::MD)
        .fill(theme().card)
}

pub fn heading(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::TITLE).color(color)
}

pub fn body(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::BODY).color(color)
}

pub fn label(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::LABEL).color(color)
}
