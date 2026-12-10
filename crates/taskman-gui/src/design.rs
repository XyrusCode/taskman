use rune::{col, text, Color, El};

pub mod type_ {
    use rune::{Family, TextStyle};

    pub const PAGE: TextStyle = TextStyle::new(22.0, 600.0).lh(28.0);
    pub const TITLE: TextStyle = TextStyle::new(16.0, 600.0).lh(22.0);
    pub const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(21.0);
    pub const LABEL: TextStyle = TextStyle::new(12.0, 500.0).lh(16.0);
    pub const META: TextStyle = TextStyle::new(11.0, 400.0).lh(14.0);
    pub const NUMERIC: TextStyle = TextStyle::new(13.0, 500.0)
        .lh(20.0)
        .family(Family::Named("Geist Mono"))
        .features("'tnum' 1");
}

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

const ACCENT_DARK: Color = Color {
    r: 0.35,
    g: 0.85,
    b: 0.77,
    a: 1.0,
};
const ON_ACCENT_DARK: Color = Color {
    r: 0.04,
    g: 0.12,
    b: 0.13,
    a: 1.0,
};
const ACCENT_LIGHT: Color = Color {
    r: 0.04,
    g: 0.40,
    b: 0.36,
    a: 1.0,
};
const ON_ACCENT_LIGHT: Color = Color {
    r: 0.98,
    g: 1.0,
    b: 1.0,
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
    pub accent: Color,
    pub on_accent: Color,
}

pub const fn theme(dark_mode: bool) -> Theme {
    if dark_mode {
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
            accent: ACCENT_DARK,
            on_accent: ON_ACCENT_DARK,
        }
    } else {
        Theme {
            bg: Color {
                r: 0.94,
                g: 0.96,
                b: 0.97,
                a: 1.0,
            },
            card: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            text: Color {
                r: 0.08,
                g: 0.14,
                b: 0.18,
                a: 1.0,
            },
            text_secondary: Color {
                r: 0.31,
                g: 0.40,
                b: 0.46,
                a: 1.0,
            },
            indicator: Color {
                r: 0.82,
                g: 0.94,
                b: 0.92,
                a: 1.0,
            },
            hover: Color {
                r: 0.89,
                g: 0.93,
                b: 0.95,
                a: 1.0,
            },
            press: Color {
                r: 0.84,
                g: 0.90,
                b: 0.92,
                a: 1.0,
            },
            control_off: Color {
                r: 0.88,
                g: 0.92,
                b: 0.94,
                a: 1.0,
            },
            accent: ACCENT_LIGHT,
            on_accent: ON_ACCENT_LIGHT,
        }
    }
}

pub fn panel(key: impl Into<String>, palette: Theme) -> El {
    col()
        .key(key)
        .radius(radius::MD)
        .fill(palette.card)
}

pub fn heading(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::PAGE).color(color)
}

pub fn title(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::TITLE).color(color)
}

pub fn body(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::BODY).color(color)
}

pub fn label(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::LABEL).color(color)
}

pub fn numeric(value: impl Into<String>, color: Color) -> El {
    text(value.into()).font(type_::NUMERIC).color(color)
}
