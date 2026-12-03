use gpui_kit::component::{
    setting::{SettingField, SettingGroup, SettingItem, SettingPage, Settings},
    theme::ActiveTheme,
};
use gpui_kit::*;

pub struct SettingsView;

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                Settings::new("wisp-settings")
                    .sidebar_width(px(180.0))
                    .pages(vec![
                        SettingPage::new("General")
                            .default_open(true)
                            .resettable(false)
                            .group(
                                SettingGroup::new()
                                    .title("Application")
                                    .item(placeholder("General preferences")),
                            ),
                        SettingPage::new("Editor").resettable(false).group(
                            SettingGroup::new().title("Editor preferences").items(vec![
                                placeholder("Word Wrap"),
                                placeholder("Line Numbers"),
                                placeholder("Font Size"),
                            ]),
                        ),
                        SettingPage::new("Appearance").resettable(false).group(
                            SettingGroup::new()
                                .title("Theme")
                                .item(placeholder("Color Theme")),
                        ),
                    ]),
            )
    }
}

fn placeholder(title: &'static str) -> SettingItem {
    SettingItem::new(
        title,
        SettingField::render(|_, _, cx| {
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child("Coming soon")
        }),
    )
}

pub fn open(cx: &mut App) {
    if let Err(err) = open_window(
        WindowOptions {
            window_min_size: Some(size(px(640.0), px(420.0))),
            ..Default::default()
        },
        cx,
        |window, cx| {
            window.set_window_title("Settings");
            cx.new(|_| SettingsView)
        },
    ) {
        eprintln!("Failed to open settings: {err}");
    }
}
