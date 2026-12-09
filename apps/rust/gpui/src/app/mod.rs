pub mod titlebar;

use crate::theme::color::Surface;
use gpui::{div, Context, IntoElement, ParentElement, Render, Styled, Window};

#[derive(Default)]
pub struct App;

impl Render for App {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .font_family("Roboto")
            .bg(Surface::APPLICATION)
            .flex()
            .flex_col()
            .child(titlebar::Titlebar)
    }
}
