use crate::aurora::Icon;
use crate::theme::color::Surface;
use crate::theme::color::buttons::Danger;
use gpui::{
    FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled, Window,
    WindowControlArea, div, svg, text,
};

#[derive(Default, IntoElement)]
pub struct Titlebar;

impl RenderOnce for Titlebar {
    fn render(self, window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .bg(Surface::TITLEBAR)
            .h_8()
            .window_control_area(WindowControlArea::Drag)
            .child(
                div()
                    .pl_1()
                    .text_lg()
                    .font_weight(FontWeight::BOLD)
                    .size_full()
                    .child(text!("GPUI Todo App")),
            )
            .child(
                div()
                    .id("window-close-button")
                    .bg(Danger::BACKGROUND)
                    .text_color(Danger::FOREGROUND)
                    .cursor_pointer()
                    .w_12()
                    .h_full()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .data(Icon::material_symbols().minimize_rounded().as_bytes())
                            .text_color(Danger::FOREGROUND)
                    )
                    .occlude()
                    .window_control_area(WindowControlArea::Close),
            )
    }
}
