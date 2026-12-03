mod settings;

use gpui_kit::component::Sizable;
use gpui_kit::component::{
    setting::{SettingField, SettingGroup, SettingItem, SettingPage, Settings},
    theme::ActiveTheme,
};
use gpui_kit::*;
use gpui_kit::{
    base::StyledExt,
    component::{
        ThemeMode, TitleBar,
        button::{Button, ButtonVariants},
        highlighter::LanguageRegistry,
        input::{Editor, EditorState},
        menu::{DropdownMenu, PopupMenuItem},
        theme::{Theme, ThemeRegistry},
    },
};

const APP_NAME: &str = "rs-notepad";
const TITLE_BAR_HEIGHT: f32 = 38.0;

struct Wisp {
    text: Entity<EditorState>,
    word_wrap: bool,
    markdown_preview: bool,
    line_numbers: bool,
    show_settings: bool,
}

impl Wisp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            text: cx.new(|cx| {
                EditorState::new(window, cx)
                    .soft_wrap(true)
                    .language("markdown")
                    .line_number(false)
                    .scroll_bounce(true)
            }),
            word_wrap: true,
            line_numbers: false,
            markdown_preview: false,
            show_settings: false,
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| {
            text.set_value("", window, cx);
        });
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let content = self.text.read(cx).value().to_string();

        let file = rfd::AsyncFileDialog::new()
            .set_parent(window)
            .set_title("Save Note")
            .set_file_name("untitled.md")
            .add_filter("Markdown", &["md", "markdown"])
            .add_filter("Text Files", &["txt"])
            .save_file();

        cx.spawn(async move |_, _| {
            if let Some(file) = file.await {
                // let _ = std::fs::write(file.path(), content);
                let _ = file.write(content.as_bytes()).await;
            }
        })
        .detach();
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pick_future = rfd::AsyncFileDialog::new()
            .set_parent(window)
            .set_title("Open Note")
            .add_filter("Notes", &["md", "markdown", "txt"])
            .pick_file();

        cx.spawn_in(window, async move |this, cx| {
            let Some(file) = pick_future.await else {
                return;
            };
            let path = file.path().to_path_buf();

            let result = cx
                .background_spawn(async move { std::fs::read_to_string(path) })
                .await;

            match result {
                Ok(content) => {
                    let _ = this.update_in(cx, |wisp, window, cx| {
                        wisp.text.update(cx, |text, cx| {
                            text.set_value(content, window, cx);
                        });
                        cx.notify();
                    });
                }
                Err(err) => eprintln!("Open failed: {err}"),
            }
        })
        .detach();
    }

    fn toggle_word_wrap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.word_wrap = !self.word_wrap;
        let enabled = self.word_wrap;
        self.text.update(cx, |text, cx| {
            text.set_soft_wrap(enabled, window, cx);
        });
        cx.notify();
    }

    fn toggle_settings(&mut self, cx: &mut Context<Self>) {
        self.show_settings = !self.show_settings;
        cx.notify();
    }

    fn toggle_md_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.markdown_preview = !self.markdown_preview;
        let enabled = self.markdown_preview;
        self.text.update(cx, |text, cx| {
            //md preview logic
        });
        cx.notify();
    }

    // fn toggle_line_numbers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
    //     self.line_numbers = !self.line_numbers;
    //     let enabled = self.line_numbers;
    //     self.text.update(cx, |text, cx| {
    //         text.set_line_number(enabled, window, cx);
    //     });
    //     cx.notify();
    // }

    fn render_titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let file_view = cx.entity();
        let edit_view = cx.entity();
        let view_menu = cx.entity();
        let word_wrap = self.word_wrap;
        let markdown_preview = self.markdown_preview;

        TitleBar::new()
            .h(px(TITLE_BAR_HEIGHT))
            .bg(cx.theme().title_bar)
            .border_color(cx.theme().title_bar_border)
            .text_color(cx.theme().foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        Button::new("menu-file")
                            .ghost()
                            .label("File")
                            .px_3()
                            .h(px(26.0))
                            .dropdown_menu(move |menu, window, _cx| {
                                menu.item(PopupMenuItem::new("Open...").on_click(
                                    window.listener_for(&file_view, |this, _, window, cx| {
                                        this.open(window, cx);
                                    }),
                                ))
                                .item(PopupMenuItem::new("Save...").on_click(window.listener_for(
                                    &file_view,
                                    |this, _, window, cx| {
                                        this.save(window, cx);
                                    },
                                )))
                                .separator()
                                .item(PopupMenuItem::new("Settings").on_click(window.listener_for(
                                    &file_view,
                                    |this, _, _, cx| {
                                        this.toggle_settings(cx);
                                    },
                                )))
                                .separator()
                                .item(
                                    PopupMenuItem::new("Exit").on_click(|_, window, _| {
                                        window.remove_window();
                                    }),
                                )
                            }),
                    )
                    .child(
                        Button::new("menu-edit")
                            .ghost()
                            .label("Edit")
                            .px_3()
                            .h(px(26.0))
                            .dropdown_menu(move |menu, window, _cx| {
                                menu.item(PopupMenuItem::new("Select All").on_click(
                                    window.listener_for(&edit_view, |this, _, window, cx| {
                                        this.text.update(cx, |text, cx| {
                                            text.select_all(window, cx);
                                        });
                                    }),
                                ))
                                .separator()
                                .item(
                                    PopupMenuItem::new("Clear").on_click(window.listener_for(
                                        &edit_view,
                                        |this, _, window, cx| {
                                            this.clear(window, cx);
                                        },
                                    )),
                                )
                            }),
                    )
                    .child(
                        Button::new("menu-view")
                            .ghost()
                            .label("View")
                            .px_3()
                            .h(px(26.0))
                            .dropdown_menu(move |menu, window, _cx| {
                                menu.item(
                                    PopupMenuItem::new(if word_wrap {
                                        "Disable Word Wrap"
                                    } else {
                                        "Enable Word Wrap"
                                    })
                                    .on_click(
                                        window.listener_for(&view_menu, |this, _, window, cx| {
                                            this.toggle_word_wrap(window, cx);
                                        }),
                                    ),
                                )
                                .item(
                                    PopupMenuItem::new(if markdown_preview {
                                        "Enable Markdown Preview"
                                    } else {
                                        "Disable Markdown Preview"
                                    })
                                    .on_click(
                                        window.listener_for(&view_menu, |this, _, window, cx| {
                                            this.toggle_md_preview(window, cx);
                                        }),
                                    ),
                                )
                            }),
                    ),
            )
    }

    fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .p_2()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        Button::new("back-to-editor")
                            .ghost()
                            .label("← Back to Editor")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.show_settings = false;
                                cx.notify();
                            })),
                    ),
            )
            .child(div().flex_1().min_h_0().overflow_hidden().child(
                Settings::new("wisp-settings").pages(vec![
                                SettingPage::new("General")
                                    .default_open(true)
                                    .resettable(false)
                                    .group(
                                        SettingGroup::new()
                                            .title("Application")
                                            .item(
                                                SettingItem::new(
                                                    "Preferences",
                                                    SettingField::render(
                                                        |_, _, _| {
                                                            "Coming soon"
                                                        },
                                                    ),
                                                ),
                                            ),
                                    ),
                                SettingPage::new("Editor")
                                    .resettable(false)
                                    .group(
                                        SettingGroup::new()
                                            .title("Editor Preferences")
                                            .items(vec![
                                                SettingItem::new(
                                                    "Word Wrap",
                                                    SettingField::render(
                                                        |_, _, _| "Coming soon",
                                                    ),
                                                ),
                                                SettingItem::new(
                                                    "Line Numbers",
                                                    SettingField::render(
                                                        |_, _, _| "Coming soon",
                                                    ),
                                                ),
                                            ]),
                                    ),
                                SettingPage::new("Appearance")
                                    .resettable(false)
                                    .group(
                                        SettingGroup::new()
                                            .title("Theme")
                                            .item(
                                                SettingItem::new(
                                                    "Color Theme",
                                                    SettingField::render(
                                                        |_, _, _| "Coming soon",
                                                    ),
                                                ),
                                            ),
                                    ),
                            ]),
            ))
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .w_full()
            .h(px(TITLE_BAR_HEIGHT))
            .flex_shrink_0()
            .child(self.render_titlebar(cx))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_sm()
                            .font_semibold()
                            .text_color(cx.theme().primary)
                            .child(APP_NAME),
                    ),
            )
    }
}

impl Render for Wisp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = if self.show_settings {
            self.render_settings(cx).into_any_element()
        } else {
            Editor::new(&self.text)
                .flex_1()
                .h_full()
                .bordered(false)
                .bg(cx.theme().secondary)
                .border_color(cx.theme().border)
                .rounded(px(5.0))
                .text_color(cx.theme().foreground)
                .aria_label("Markdown editor")
                .into_any_element()
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(self.render_header(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(content),
            )
    }
}

fn configure_markdown() {
    let registry = LanguageRegistry::singleton();

    if let Some(mut config) = registry.language("markdown") {
        let highlights = config
            .highlights
            .to_string()
            .replace("@text.uri", "@link_uri")
            .replace("@text.reference", "@link_text")
            .replace(
                "(code_fence_content) @none",
                "(code_fence_content) @text.literal",
            );

        config.highlights =
            format!("{}\n{}", highlights, include_str!("./syntax/markdown.scm")).into();

        registry.register("markdown", &config);
    }

    if let Some(mut config) = registry.language("markdown_inline") {
        config.highlights = format!(
            "{}\n{}",
            config.highlights,
            include_str!("./syntax/markdown_inline.scm")
        )
        .into();

        registry.register("markdown_inline", &config);
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        configure_markdown();
        Theme::change(ThemeMode::Dark, None, cx);

        ThemeRegistry::global_mut(cx)
            .load_themes_from_str(include_str!("./themes/theme.json"))
            .expect("Failed to load embedded theme");

        let theme = ThemeRegistry::global(cx)
            .themes()
            .get("Phantom")
            .cloned()
            .expect("Theme not found");

        Theme::update(cx, |current| {
            current.apply_config(&theme);
            current.focus_ring = false;
        });

        open_window(
            WindowOptions {
                window_min_size: Some(size(px(560.0), px(320.0))),
                ..TitleBar::window_options()
            },
            cx,
            |window, cx| {
                window.set_window_title(APP_NAME);
                cx.new(|cx| Wisp::new(window, cx))
            },
        )
        .expect("Failed to open Wisp");
    });
}
