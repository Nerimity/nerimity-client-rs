use nsh_core::element::{IntoElement, ParentElement, component, view};
use nsh_core::prelude::*;

use crate::colors;
#[component]
pub fn Sidebar() -> impl IntoElement {
    view().bg(colors::SIDEBAR).w_14().child(text("Tap"))
}
