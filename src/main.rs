use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode,
    Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions, div,
    px, rgb, size,
};
use gpui_platform::application;

struct GitNest {
    sidebar_collapsed: bool,
    active_account: &'static str,
    active_repository: Option<&'static str>,
    active_tab: &'static str,
}

impl GitNest {
    fn new() -> Self {
        Self {
            sidebar_collapsed: false,
            active_account: "glito-corex",
            active_repository: None,
            active_tab: "Code",
        }
    }

    fn account_item(
        &self,
        label: &'static str,
        subtitle: &'static str,
        icon: &'static str,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.active_account == label;
        let collapsed = self.sidebar_collapsed;

        div()
            .id(id)
            .w_full()
            .px_2()
            .py_2()
            .rounded_md()
            .flex()
            .items_center()
            .gap_3()
            .bg(if selected {
                rgb(0x21262d)
            } else {
                rgb(0x0d1117)
            })
            .hover(|style| style.bg(rgb(0x21262d)))
            .cursor_pointer()
            .on_click(cx.listener(move |app, _, _, cx| {
                app.active_account = label;
                app.active_repository = None;
                cx.notify();
            }))
            .child(
                div()
                    .size(px(30.0))
                    .flex_shrink_0()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(0x484f58))
                    .bg(if label == "Epic Games" {
                        rgb(0x30363d)
                    } else {
                        rgb(0x1f6feb)
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .text_color(rgb(0xffffff))
                    .child(icon),
            )
            .when(!collapsed, |this| {
                this.child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().text_sm().text_color(rgb(0xe6edf3)).child(label))
                        .child(div().text_xs().text_color(rgb(0x8b949e)).child(subtitle)),
                )
            })
    }

    fn repository_card(
        &self,
        name: &'static str,
        description: &'static str,
        language: &'static str,
        visibility: &'static str,
        updated: &'static str,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex_1()
            .min_w(px(280.0))
            .p_4()
            .rounded_lg()
            .border_1()
            .border_color(rgb(0x30363d))
            .bg(rgb(0x0d1117))
            .hover(|style| style.border_color(rgb(0x8b949e)).bg(rgb(0x161b22)))
            .cursor_pointer()
            .on_click(cx.listener(move |app, _, _, cx| {
                app.active_repository = Some(name);
                app.active_tab = "Code";
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .size(px(28.0))
                                    .rounded_md()
                                    .bg(rgb(0x161b22))
                                    .border_1()
                                    .border_color(rgb(0x30363d))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_sm()
                                    .text_color(rgb(0x8b949e))
                                    .child("â‘‚"),
                            )
                            .child(div().text_color(rgb(0x58a6ff)).text_base().child(name)),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(0x30363d))
                            .text_xs()
                            .text_color(rgb(0x8b949e))
                            .child(visibility),
                    ),
            )
            .child(
                div()
                    .mt_3()
                    .text_sm()
                    .text_color(rgb(0x8b949e))
                    .child(description),
            )
            .child(
                div()
                    .mt_4()
                    .flex()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .size(px(9.0))
                                    .rounded_full()
                                    .bg(if language == "Rust" {
                                        rgb(0xdea584)
                                    } else {
                                        rgb(0xf1e05a)
                                    }),
                            )
                            .child(div().text_xs().text_color(rgb(0x8b949e)).child(language)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x6e7681))
                            .child(format!("Updated {updated}")),
                    ),
            )
    }

    fn section_title(title: &'static str, detail: &'static str) -> impl IntoElement {
        div().flex().items_center().justify_between().child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_xl().text_color(rgb(0xe6edf3)).child(title))
                .child(div().text_sm().text_color(rgb(0x8b949e)).child(detail)),
        )
    }

    fn repository_tab(
        &self,
        label: &'static str,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.active_tab == label;
        div()
            .id(id)
            .px_3()
            .py_3()
            .border_b_2()
            .border_color(if selected {
                rgb(0xf78166)
            } else {
                rgb(0x0d1117)
            })
            .text_sm()
            .text_color(if selected {
                rgb(0xe6edf3)
            } else {
                rgb(0x8b949e)
            })
            .hover(|style| style.text_color(rgb(0xe6edf3)))
            .cursor_pointer()
            .on_click(cx.listener(move |app, _, _, cx| {
                app.active_tab = label;
                cx.notify();
            }))
            .child(label)
    }
}

impl Render for GitNest {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar_width = if self.sidebar_collapsed { 64.0 } else { 232.0 };
        let sidebar = div()
            .w(px(sidebar_width))
            .h_full()
            .p_2()
            .flex()
            .flex_col()
            .gap_2()
            .bg(rgb(0x010409))
            .border_r_1()
            .border_color(rgb(0x30363d))
            .child(
                div()
                    .h(px(42.0))
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .size(px(30.0))
                                    .rounded_lg()
                                    .bg(rgb(0xf0f6fc))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(rgb(0x010409))
                                    .text_lg()
                                    .child("âŒ˜"),
                            )
                            .when(!self.sidebar_collapsed, |this| {
                                this.child(
                                    div().text_base().text_color(rgb(0xe6edf3)).child("GitNest"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("collapse-sidebar")
                            .size(px(28.0))
                            .rounded_md()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0x8b949e))
                            .hover(|style| style.bg(rgb(0x21262d)).text_color(rgb(0xe6edf3)))
                            .cursor_pointer()
                            .on_click(cx.listener(|app, _, _, cx| {
                                app.sidebar_collapsed = !app.sidebar_collapsed;
                                cx.notify();
                            }))
                            .child(if self.sidebar_collapsed {
                                "Â»"
                            } else {
                                "Â«"
                            }),
                    ),
            )
            .child(
                div()
                    .px_2()
                    .pt_4()
                    .pb_1()
                    .text_xs()
                    .text_color(rgb(0x6e7681))
                    .when(!self.sidebar_collapsed, |this| this.child("WORKSPACES")),
            )
            .child(self.account_item(
                "glito-corex",
                "Personal account",
                "G",
                "account-personal",
                cx,
            ))
            .child(self.account_item("Epic Games", "Organization", "E", "account-epic", cx))
            .child(div().flex_1())
            .when(!self.sidebar_collapsed, |this| {
                this.child(
                    div()
                        .p_2()
                        .rounded_md()
                        .bg(rgb(0x0d1117))
                        .border_1()
                        .border_color(rgb(0x30363d))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(0x8b949e))
                                .child("GITHUB ACCOUNT"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0xe6edf3))
                                .child("Not connected"),
                        ),
                )
            });

        let content = if let Some(repository) = self.active_repository {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0x58a6ff))
                                .child(self.active_account),
                        )
                        .child(div().text_sm().text_color(rgb(0x6e7681)).child("/"))
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0x58a6ff))
                                .child(repository),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(
                                    div()
                                        .size(px(42.0))
                                        .rounded_lg()
                                        .bg(rgb(0x161b22))
                                        .border_1()
                                        .border_color(rgb(0x30363d))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .text_xl()
                                        .text_color(rgb(0x8b949e))
                                        .child("â‘‚"),
                                )
                                .child(
                                    div()
                                        .text_2xl()
                                        .text_color(rgb(0x58a6ff))
                                        .child(repository),
                                ),
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .border_1()
                                .border_color(rgb(0x30363d))
                                .text_sm()
                                .text_color(rgb(0xe6edf3))
                                .child("â˜†  Star"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .border_b_1()
                        .border_color(rgb(0x30363d))
                        .child(self.repository_tab("Code", "tab-code", cx))
                        .child(self.repository_tab("Issues", "tab-issues", cx))
                        .child(self.repository_tab("Pull requests", "tab-pulls", cx))
                        .child(self.repository_tab("Actions", "tab-actions", cx))
                        .child(self.repository_tab("Settings", "tab-settings", cx)),
                )
                .child(
                    div()
                        .p_4()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(0x30363d))
                        .bg(rgb(0x0d1117))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_base()
                                .text_color(rgb(0xe6edf3))
                                .child(self.active_tab),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0x8b949e))
                                .child("Repository content will appear here when the GitHub connection is implemented."),
                        ),
                )
        } else if self.active_account == "Epic Games" {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(Self::section_title("Epic Games", "Organization workspace"))
                .child(
                    div()
                        .p_4()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(0x30363d))
                        .bg(rgb(0x0d1117))
                        .text_sm()
                        .text_color(rgb(0x8b949e))
                        .child("Organization repositories will be loaded from GitHub when account authentication is added."),
                )
        } else {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(Self::section_title(
                    "Repositories",
                    "Browse and open your projects",
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .border_1()
                                .border_color(rgb(0x30363d))
                                .bg(rgb(0x0d1117))
                                .text_sm()
                                .text_color(rgb(0x6e7681))
                                .child("âŒ•   Find a repositoryâ€¦"),
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(rgb(0x238636))
                                .text_sm()
                                .text_color(rgb(0xffffff))
                                .child("+  New"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(self.repository_card(
                            "GitNest",
                            "A native desktop client for Git and GitHub.",
                            "Rust",
                            "Private",
                            "just now",
                            "repo-gitnest",
                            cx,
                        ))
                        .child(self.repository_card(
                            "yt-install",
                            "A lightweight Windows installer for media tools.",
                            "Rust",
                            "Public",
                            "yesterday",
                            "repo-yt-install",
                            cx,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(self.repository_card(
                            "WebForge",
                            "An experimental language and toolkit for the web.",
                            "JavaScript",
                            "Private",
                            "3 days ago",
                            "repo-webforge",
                            cx,
                        ))
                        .child(self.repository_card(
                            "discord-themes-vault",
                            "A desktop tool for managing Discord themes.",
                            "JavaScript",
                            "Private",
                            "1 week ago",
                            "repo-themevault",
                            cx,
                        )),
                )
                .child(div().text_xs().text_color(rgb(0x6e7681)).child(
                    "Showing preview repositories Â· GitHub authentication is not connected yet",
                ))
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x010409))
            .text_color(rgb(0xe6edf3))
            .child(
                div()
                    .h(px(56.0))
                    .w_full()
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgb(0x30363d))
                    .bg(rgb(0x010409))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .size(px(30.0))
                                    .rounded_md()
                                    .bg(rgb(0xf0f6fc))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(rgb(0x010409))
                                    .child("âŒ˜"),
                            )
                            .child(div().text_sm().text_color(rgb(0xe6edf3)).child(
                                if self.active_repository.is_some() {
                                    "Repository"
                                } else {
                                    "Dashboard"
                                },
                            )),
                    )
                    .child(
                        div()
                            .w(px(300.0))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(0x30363d))
                            .bg(rgb(0x0d1117))
                            .text_sm()
                            .text_color(rgb(0x6e7681))
                            .child("âŒ•   Search or jump toâ€¦"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(rgb(0x30363d))
                                    .text_sm()
                                    .text_color(rgb(0xe6edf3))
                                    .child("+"),
                            )
                            .child(
                                div()
                                    .size(px(30.0))
                                    .rounded_full()
                                    .bg(rgb(0x1f6feb))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_xs()
                                    .text_color(rgb(0xffffff))
                                    .child("G"),
                            ),
                    ),
            )
            .child(
                div().flex_1().flex().child(sidebar).child(
                    div()
                        .flex_1()
                        .h_full()
                        .p_6()
                        .flex()
                        .flex_col()
                        .gap_5()
                        .child(content),
                ),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|_| GitNest::new()),
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
