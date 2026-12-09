mod app;
pub mod aurora;
mod theme;

use crate::aurora::FontFamily;
use color_eyre::Result;
use gpui::{
    App, Bounds, QuitMode, TitlebarOptions, WindowBackgroundAppearance, WindowBounds,
    WindowOptions, prelude::*, px, size,
};
use gpui_platform::application;

pub fn run() -> Result<()> {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |ctx: &mut App| {
            let bounds = Bounds::centered(None, size(px(600.), px(600.)), ctx);
           
            theme::register_fonts(ctx);
           
            ctx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(600.), px(440.))),
                    window_background: WindowBackgroundAppearance::Opaque,
                    titlebar: Some(TitlebarOptions {
                        appears_transparent: true,
                        title: None,
                        traffic_light_position: None,
                    }),
                    ..Default::default()
                },
                |_, ctx| ctx.new(|_| app::App),
            )
            .detach_and_log_err(ctx);
        });

    Ok(())
}
