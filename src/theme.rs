use gpui::{Background, Hsla, Rgba, linear_color_stop, linear_gradient, rgb};

/// Hex colour with alpha.
pub fn c(hex: u32, a: f32) -> Hsla {
    Rgba { a, ..rgb(hex) }.into()
}

pub fn gradient(angle: f32, from: Hsla, to: Hsla) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(from, 0.),
        linear_color_stop(to, 1.),
    )
}

/// A colour that fades to transparent part-way along the gradient line.
pub fn fade(angle: f32, hex: u32, alpha: f32, end: f32) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(c(hex, alpha), 0.),
        linear_color_stop(c(hex, 0.), end),
    )
}

/// A `#rrggbb` colour (a label's), opaque.
pub fn hex_color(color: &str) -> Option<Hsla> {
    let hex = color.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    u32::from_str_radix(hex, 16).ok().map(|hex| c(hex, 1.))
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub sidebar: Hsla,
    pub surface: Hsla,
    pub raised: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub border: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub text2: Hsla,
    pub text3: Hsla,
    pub faint: Hsla,
    pub violet: Hsla,
    pub rose: Hsla,
    pub amber: Hsla,
    pub mint: Hsla,
    pub sky: Hsla,
    /// Labels' colours, in turn: the accents, or Mono's plain icon colour.
    pub tints: [Hsla; 5],
    /// Mono: labels keep its plain colour, even those given one (`label_tint`).
    pub mono: bool,
    pub kbd_bg: Hsla,
    pub kbd_border: Hsla,
    pub shadow: Hsla,
    pub scrim: Hsla,
}

/// How much of the desktop the sidebar lets through: 88% over the window's blur on macOS
/// and Windows (acrylic). Linux compositors give the window no blur, so the desktop would
/// show sharp behind the sidebar: there it is solid.
const SIDEBAR_ALPHA: f32 = if cfg!(target_os = "linux") { 1. } else { 0.88 };

/// A set of colours, each with a light and a dark version (Settings › Appearance › Colors),
/// kept in core's settings beside the theme.
pub use crate::settings::ThemeColors as Colors;

/// The colours a version picks; the rest (hover, borders, keys) come from light or dark.
struct Palette {
    sidebar: u32,
    surface: u32,
    raised: u32,
    text: [u32; 4],
    /// Violet (the accent), rose, amber, mint, sky.
    accents: [u32; 5],
    shadow: u32,
    scrim: u32,
}

fn palette(colors: Colors, dark: bool) -> Palette {
    let p = |sidebar, surface, raised, text, accents, shadow, scrim| Palette {
        sidebar,
        surface,
        raised,
        text,
        accents,
        shadow,
        scrim,
    };
    match (colors, dark) {
        (Colors::Nimbra, true) => p(
            0x101017,
            0x0e0e14,
            0x17171f,
            [0xf5f3ef, 0xc6c4ce, 0x918f9a, 0x62616d],
            [0x8b7cff, 0xff7ab6, 0xffb86b, 0x5ee6b0, 0x6cc4ff],
            0x000000,
            0x050508,
        ),
        (Colors::Nimbra, false) => p(
            0xf4f2ee,
            0xffffff,
            0xffffff,
            [0x17161c, 0x45434d, 0x75737e, 0xa5a3ad],
            [0x6e5cf6, 0xe4528f, 0xe58a2e, 0x1faf7c, 0x2b93e0],
            0x1a1233,
            0xe7e3dd,
        ),
        // Black, white and greys; red only for what deletes.
        (Colors::Mono, true) => p(
            0x0a0a0a,
            0x000000,
            0x111111,
            [0xededed, 0xb4b4b4, 0x8f8f8f, 0x5a5a5a],
            [0x808080, 0xe5484d, 0xa1a1a1, 0x8f8f8f, 0xb4b4b4],
            0x000000,
            0x000000,
        ),
        (Colors::Mono, false) => p(
            0xfafafa,
            0xffffff,
            0xffffff,
            [0x0a0a0a, 0x404040, 0x737373, 0xa3a3a3],
            [0x171717, 0xdc2626, 0x737373, 0x525252, 0x8a8a8a],
            0x000000,
            0xf5f5f5,
        ),
        // Atom's One Dark and One Light.
        (Colors::One, true) => p(
            0x21252b,
            0x282c34,
            0x2c313a,
            [0xd7dae0, 0xabb2bf, 0x7f848e, 0x5c6370],
            [0x61afef, 0xe06c75, 0xd19a66, 0x98c379, 0x56b6c2],
            0x000000,
            0x181a1f,
        ),
        (Colors::One, false) => p(
            0xeaeaeb,
            0xfafafa,
            0xffffff,
            [0x232324, 0x383a42, 0x696c77, 0xa0a1a7],
            [0x4078f2, 0xe45649, 0xc18401, 0x50a14f, 0x0184bc],
            0x000000,
            0xe5e5e6,
        ),
        // Polar Night with Frost, and Snow Storm for light.
        (Colors::Nord, true) => p(
            0x292e39,
            0x2e3440,
            0x3b4252,
            [0xeceff4, 0xd8dee9, 0x9aa5ba, 0x667084],
            [0x88c0d0, 0xbf616a, 0xd08770, 0xa3be8c, 0x81a1c1],
            0x000000,
            0x242933,
        ),
        (Colors::Nord, false) => p(
            0xe5e9f0,
            0xeceff4,
            0xf8f9fb,
            [0x2e3440, 0x3b4252, 0x4c566a, 0x8a93a6],
            [0x5e81ac, 0xbf616a, 0xd08770, 0x7b9a62, 0x4c8ba3],
            0x2e3440,
            0xd8dee9,
        ),
        // The IDEs' new UI: Dark and Light.
        (Colors::JetBrains, true) => p(
            0x2b2d30,
            0x1e1f22,
            0x2b2d30,
            [0xdfe1e5, 0xced0d6, 0x868a91, 0x6f737a],
            [0x548af7, 0xdb5c5c, 0xd6ae58, 0x5fad65, 0x2fc3d2],
            0x000000,
            0x111214,
        ),
        (Colors::JetBrains, false) => p(
            0xf7f8fa,
            0xffffff,
            0xffffff,
            [0x000000, 0x494b57, 0x6c707e, 0xa8adbd],
            [0x3574f0, 0xe55233, 0xc27d04, 0x208a3c, 0x1a9ead],
            0x000000,
            0xebecf0,
        ),
        // Cool grey with a steel-blue accent and clay (shadcn/ui's Meridian).
        (Colors::Meridian, true) => p(
            0x15181d,
            0x111418,
            0x1c2027,
            [0xe8ebef, 0xc0c6cf, 0x8a929e, 0x5c6470],
            [0x6b8db8, 0xd18866, 0xd9a55b, 0x6fae8e, 0x6fa8d6],
            0x000000,
            0x0b0d10,
        ),
        (Colors::Meridian, false) => p(
            0xeef0f3,
            0xf8f9fb,
            0xffffff,
            [0x1b2330, 0x3c4656, 0x6a7383, 0xa2a9b4],
            [0x3b608f, 0xb8694a, 0xb7862f, 0x3f8a64, 0x3f7fb5],
            0x1b2330,
            0xe2e5ea,
        ),
    }
}

/// The primary button's gradient, as `0xRRGGBB` (both themes): Nimbra's violet to rose.
pub fn primary() -> (u32, u32) {
    match colors() {
        Colors::Nimbra => (0x8b7cff, 0xff7ab6),
        Colors::Mono => (0x404040, 0x262626),
        Colors::One => (0x4078f2, 0x528bff),
        Colors::Nord => (0x5e81ac, 0x81a1c1),
        Colors::JetBrains => (0x3574f0, 0x3574f0),
        Colors::Meridian => (0x3b608f, 0x6b8db8),
    }
}

static COLORS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The colours every window draws with.
pub fn set_colors(colors: Colors) {
    let at = Colors::ALL.iter().position(|c| *c == colors).unwrap_or(0);
    COLORS.store(at as u8, std::sync::atomic::Ordering::Relaxed);
}

pub fn colors() -> Colors {
    Colors::ALL[COLORS.load(std::sync::atomic::Ordering::Relaxed) as usize]
}

impl Theme {
    /// The dark theme, or the light one, in the colours chosen.
    pub fn of(dark: bool) -> Self {
        Self::of_colors(colors(), dark)
    }

    pub fn dark() -> Self {
        Self::of(true)
    }

    pub fn of_colors(colors: Colors, dark: bool) -> Self {
        let p = palette(colors, dark);
        let ink = if dark { 0xffffff } else { 0x000000 };
        let [text, text2, text3, faint] = p.text.map(|hex| c(hex, 1.));
        let [violet, rose, amber, mint, sky] = p.accents.map(|hex| c(hex, 1.));
        let (hover, selected, border, border_strong, kbd_bg, kbd_border, shadow, scrim) = if dark {
            (0.045, 0.13, 0.07, 0.13, 0.06, 0.10, 0.45, 0.66)
        } else {
            (0.035, 0.09, 0.07, 0.12, 0.04, 0.09, 0.14, 0.6)
        };
        let tints = if colors == Colors::Mono {
            [text2; 5]
        } else {
            [violet, rose, amber, sky, mint]
        };
        Self {
            dark,
            sidebar: c(p.sidebar, SIDEBAR_ALPHA),
            surface: c(p.surface, 1.),
            raised: c(p.raised, 1.),
            hover: c(ink, hover),
            selected: c(p.accents[0], selected),
            border: c(ink, border),
            border_strong: c(ink, border_strong),
            text,
            text2,
            text3,
            faint,
            violet,
            rose,
            amber,
            mint,
            sky,
            tints,
            mono: colors == Colors::Mono,
            kbd_bg: c(ink, kbd_bg),
            kbd_border: c(ink, kbd_border),
            shadow: c(p.shadow, shadow),
            scrim: c(p.scrim, scrim),
        }
    }

    /// The dark surface as `[r, g, b]`, for the page under a darkened email (`dark_mail.js`).
    pub fn dark_surface() -> [u8; 3] {
        let p = palette(colors(), true);
        [
            (p.surface >> 16) as u8,
            (p.surface >> 8) as u8,
            p.surface as u8,
        ]
    }

    /// Words and icons on an accent colour (a swipe's buttons): white in both themes, as
    /// iOS's `OnAccent`.
    pub fn on_accent(&self) -> Hsla {
        gpui::white()
    }

    /// A label's colour: the one it was given (`#rrggbb`, `label_colors`), else the tint of
    /// its place in the label list. Mono keeps its plain colour for every label.
    pub fn label_tint(&self, color: Option<&str>, index: usize) -> Hsla {
        match color.filter(|_| !self.mono).and_then(hex_color) {
            Some(given) => given,
            None => self.tints[index % self.tints.len()],
        }
    }

    /// A label chip's colour.
    pub fn accent(&self, a: Accent) -> Hsla {
        match a {
            Accent::Violet => self.tints[0],
            Accent::Rose => self.tints[1],
            Accent::Amber => self.tints[2],
            Accent::Sky => self.tints[3],
            Accent::Mint => self.tints[4],
        }
    }
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Accent {
    Violet,
    Rose,
    #[allow(dead_code)]
    Amber,
    #[allow(dead_code)]
    Mint,
    Sky,
}

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
pub enum Tone {
    Violet,
    Rose,
    #[allow(dead_code)]
    Amber,
    #[allow(dead_code)]
    Mint,
    Sky,
    #[default]
    Graphite,
}

impl Tone {
    pub fn gradient(self) -> Background {
        let (a, b) = self.stops();
        gradient(135., c(a, 1.), c(b, 1.))
    }

    /// The gradient's two colours, as `0xRRGGBB`: top left, then bottom right.
    pub fn stops(self) -> (u32, u32) {
        match self {
            Tone::Violet => (0x9b8cff, 0x5b47e0),
            Tone::Rose => (0xff9cc8, 0xe0457f),
            Tone::Amber => (0xffd08a, 0xf07d2e),
            Tone::Mint => (0x8bf0c7, 0x16a979),
            Tone::Sky => (0x9dd8ff, 0x2f7fe0),
            Tone::Graphite => (0x6d6c78, 0x2a2a33),
        }
    }
}

/// How much of a control shows while it can do nothing.
pub const DISABLED: f32 = 0.5;

pub const SANS: &str = "Geist";
pub const MONO: &str = "Geist Mono";
pub const SERIF: &str = "Instrument Serif";

/// The serif of big titles in the language shown. Instrument Serif has only the Latin
/// alphabet (with Hungarian's ő ű and Romanian's ș ț): Cyrillic, Greek and the Chinese,
/// Japanese and Korean scripts get a serif of each system that has them (on a system without it, GPUI falls back to its own).
pub fn serif() -> &'static str {
    use crate::i18n::Language;
    let mac = cfg!(target_os = "macos");
    let windows = cfg!(target_os = "windows");
    match crate::i18n::language() {
        Language::Russian | Language::Ukrainian if mac => "PT Serif",
        Language::Russian | Language::Ukrainian if windows => "Georgia",
        Language::Russian | Language::Ukrainian => "Noto Serif",
        // Neither Instrument Serif nor PT Serif has Greek; Georgia has, with its italic.
        Language::Greek if mac || windows => "Georgia",
        Language::Greek => "Noto Serif",
        Language::Japanese if mac => "Hiragino Mincho ProN",
        Language::Japanese if windows => "Yu Mincho",
        Language::Japanese => "Noto Serif CJK JP",
        Language::ChineseSimplified if mac => "Songti SC",
        Language::ChineseSimplified if windows => "SimSun",
        Language::ChineseSimplified => "Noto Serif CJK SC",
        Language::ChineseTraditional if mac => "Songti TC",
        Language::ChineseTraditional if windows => "MingLiU",
        Language::ChineseTraditional => "Noto Serif CJK TC",
        Language::Korean if mac => "AppleMyungjo",
        Language::Korean if windows => "Batang",
        Language::Korean => "Noto Serif CJK KR",
        _ => SERIF,
    }
}

/// Whether the big titles' italic tail is set in italic: Chinese, Japanese and Korean have
/// no italic, and a slanted Mincho only looks broken.
pub fn serif_italic() -> bool {
    use crate::i18n::Language;
    !matches!(
        crate::i18n::language(),
        Language::Japanese
            | Language::ChineseSimplified
            | Language::ChineseTraditional
            | Language::Korean
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_is_in_the_colour_it_was_given_else_its_places_tint() {
        let t = Theme::of_colors(Colors::Nimbra, true);
        assert_eq!(t.label_tint(Some("#4a86e8"), 3), c(0x4a86e8, 1.));
        assert_eq!(t.label_tint(None, 6), t.tints[1]);
        assert_eq!(t.label_tint(Some("blue"), 2), t.tints[2]);
        // Mono keeps every label plain, given a colour or not.
        let mono = Theme::of_colors(Colors::Mono, false);
        assert_eq!(mono.label_tint(Some("#4a86e8"), 0), mono.text2);
        assert_eq!(hex_color("#fb4c2f"), Some(c(0xfb4c2f, 1.)));
        assert_eq!(hex_color("#fb4c2"), None);
    }
}
