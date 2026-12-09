use crate::aurora::FontFamily;
use gpui::Rgba;
use std::borrow::Cow;
use tracing::error;

pub mod color {
    use crate::hex;
    use gpui::Rgba;

    pub const WHITE: Rgba = hex!(#fff);
    pub const TRANSPARENT: Rgba = Rgba {
        r: 0.,
        g: 0.,
        b: 0.,
        a: 0.,
    };

    pub struct Text;

    impl Text {
        pub const DEFAULT: Rgba = hex!(#18181b);
        pub const MUTED: Rgba = hex!("#87878e");
        pub const PLACEHOLDER: Rgba = hex!(#8e8e95);
    }

    pub struct Surface;
    impl Surface {
        pub const APPLICATION: Rgba = hex!(#e3e3ea);
        pub const CARD: Rgba = hex!(#ffffff);
        #[cfg(windows)]
        pub const TITLEBAR: Rgba = hex!(#f3f4f6);
        pub const PRIMARY_DARK: Rgba = hex!(#aa3b3f);
        pub const PRIMARY: Rgba = hex!(#f13848);
    }

    pub mod buttons {
        use crate::hex;
        use gpui::Rgba;

        pub struct Primary;
        impl Primary {
            pub const FOREGROUND: Rgba = super::WHITE;
            pub const BACKGROUND: Rgba = hex!(#f1444e); // Primary Red
            pub const BACKGROUND_HOVER: Rgba = hex!(#f55c5f);
            pub const BACKGROUND_DISABLED: Rgba = hex!(#f8a1a6);
        }

        pub struct Secondary;
        impl Secondary {
            pub const FOREGROUND: Rgba = super::Text::DEFAULT;
            pub const BACKGROUND: Rgba = super::TRANSPARENT;
            pub const BACKGROUND_HOVER: Rgba = hex!(#e5e7eb);
        }

        #[cfg(windows)]
        pub struct Danger;
        #[cfg(windows)]
        impl Danger {
            pub const FOREGROUND: Rgba = hex!(#a43a37);
            pub const FOREGROUND_HOVER: Rgba = super::WHITE;
            pub const BACKGROUND: Rgba = super::TRANSPARENT;
            pub const BACKGROUND_HOVER: Rgba = hex!(#ff4644);
        }
    }
}
pub(crate) fn register_fonts(ctx: &mut gpui::App) {
    let roboto = FontFamily::roboto();
    if let Err(e) = ctx.text_system().add_fonts(
        roboto
            .with_weights(&[400, 600, 800])
            .into_iter()
            .map(Cow::Borrowed)
            .collect(),
    ) {
        error!("Failed to load embedded font Roboto: {e}");
    }
}
pub const fn hex(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 16) & 0xff) as f32 / 255.0,
        g: ((hex >> 8) & 0xff) as f32 / 255.0,
        b: (hex & 0xff) as f32 / 255.0,
        a: 1.0,
    }
}
pub(crate) const fn parse(s: &str) -> Rgba {
    let s = if !s.is_empty() && s.as_bytes()[0] == b'#' {
        s.split_at(1).1
    } else {
        s
    };
    let h = match u32::from_str_radix(s, 16) {
        Ok(v) => v,
        Err(_) => panic!("invalid hex color"),
    };
    hex(h)
}
#[macro_export]
macro_rules! hex {
    ($s:literal) => {
        const { $crate::theme::parse($s) }
    };
    (# $c:tt) => {
        const { $crate::theme::parse(stringify!($c)) }
    };
}
