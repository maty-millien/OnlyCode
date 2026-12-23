use gpui::{
    Action, AnyView, App, Context, Keystroke, OperatingSystem, Render, Window, div, prelude::*,
};

use crate::theme;

#[cfg(target_os = "macos")]
const SYSTEM: OperatingSystem = OperatingSystem::Mac;
#[cfg(target_os = "windows")]
const SYSTEM: OperatingSystem = OperatingSystem::Windows;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const SYSTEM: OperatingSystem = OperatingSystem::Linux;

struct Tooltip {
    label: &'static str,
    action: Box<dyn Action>,
}

pub fn for_action(
    label: &'static str,
    action: &dyn Action,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let action = action.boxed_clone();
    move |_, cx| {
        let action = action.boxed_clone();
        cx.new(|_| Tooltip { label, action }).into()
    }
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let binding = window.highest_precedence_binding_for_action(self.action.as_ref());
        let shortcut = binding.map(|binding| {
            let keys = binding.keystrokes().iter();
            keys.map(|key| describe(key.inner())).collect::<String>()
        });
        div()
            .debug_selector(|| format!("tooltip-{}", self.label))
            .flex()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(theme::border())
            .bg(theme::background())
            .text_color(theme::text())
            .text_sm()
            .child(self.label)
            .children(shortcut.map(|shortcut| {
                div()
                    .text_color(theme::line_number_on_change())
                    .child(shortcut)
            }))
    }
}

fn describe(keystroke: &Keystroke) -> String {
    let text = keystroke.display(SYSTEM).to_string();
    let Some(modifiers) = text.strip_suffix(&keystroke.key) else {
        return text;
    };
    let (first, rest) = keystroke.key.split_at(1);
    format!("{modifiers}{}{rest}", first.to_uppercase())
}
