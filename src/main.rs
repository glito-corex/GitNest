use gpui::{
    App, AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement,
    QuitMode, Render, StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds,
    WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;

struct GitNest {
    active_page: String,
}

impl GitNest {
    fn new() -> Self {
        Self {
            active_page: "Overview".to_string(),
        }
    }

    fn navigation_item(
        &self,
        label: &'static str,
        page: &'static str,
        id: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self.active_page == page;

        div()
            .id(id)
            .w_full()
            .px_3()
            .py_2()
            .rounded_md()
            .flex()
            .items_center()
            .bg(if selected { rgb(0x252b36) } else { rgb(0x171b23) })
            .text_color(if selected { rgb(0xf1f5f9) } else { rgb(0x9aa4b2) })
            .hover(|style| style.bg(rgb(0x252b36)))
            .cursor_pointer()
            .on_click(cx.listener(move |app, _, _, cx| {
                app.active_page = page.to_string();
                cx.notify();
            }))
            .child(label)
    }

    fn repository_row(
        name: &'static str,
        description: &'static str,
        language: &'static str,
        updated: &'static str,
    ) -> impl IntoElement {
        div()
            .w_full()
            .px_4()
            .py_3()
            .flex()
            .flex_col()
            .gap_2()
            .border_b_1()
            .border_color(rgb(0x252b36))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_color(rgb(0x8ab4ff))
                            .text_base()
                            .child(name),
                    )
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(0x343d4b))
                            .text_xs()
                            .text_color(rgb(0x9aa4b2))
                            .child("Private"),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0x9aa4b2))
                    .child(description),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xb9c2cf))
                            .child(format!("●  {language}")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x737f8f))
                            .child(format!("Updated {updated}")),
                    ),
            )
    }
}

impl Render for GitNest {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar = div()
            .w(px(236.0))
            .h_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .bg(rgb(0x171b23))
            .border_r_1()
            .border_color(rgb(0x252b36))
            .child(
                div()
                    .px_3()
                    .py_4()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(30.0))
                            .rounded_lg()
                            .bg(rgb(0x6d7cff))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0xffffff))
                            .child("G"),
                    )
                    .child(
                        div()
                            .text_lg()
                            .text_color(rgb(0xf1f5f9))
                            .child("GitNest"),
                    ),
            )
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .text_xs()
                    .text_color(rgb(0x687586))
                    .child("WORKSPACE"),
            )
            .child(self.navigation_item("Overview", "Overview", "nav-overview", cx))
            .child(self.navigation_item("Repositories", "Repositories", "nav-repositories", cx))
            .child(self.navigation_item("Pull requests", "Pull requests", "nav-pulls", cx))
            .child(self.navigation_item("Issues", "Issues", "nav-issues", cx))
            .child(self.navigation_item("Actions", "Actions", "nav-actions", cx))
            .child(
                div()
                    .px_3()
                    .pt_5()
                    .pb_2()
                    .text_xs()
                    .text_color(rgb(0x687586))
                    .child("ACCOUNT"),
            )
            .child(self.navigation_item("Your profile", "Your profile", "nav-profile", cx))
            .child(self.navigation_item("Settings", "Settings", "nav-settings", cx))
            .child(div().flex_1())
            .child(
                div()
                    .m_1()
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(0x202631))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0xe2e8f0))
                            .child("GitHub connection"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0xd5a85b))
                            .child("Not connected"),
                    ),
            );

        let page_content = if self.active_page == "Repositories" {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_2xl()
                                .text_color(rgb(0xf1f5f9))
                                .child("Repositories"),
                        )
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(rgb(0x6d7cff))
                                .text_sm()
                                .text_color(rgb(0xffffff))
                                .child("+  New repository"),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(0x252b36))
                        .bg(rgb(0x171b23))
                        .flex()
                        .flex_col()
                        .child(Self::repository_row(
                            "gitnest",
                            "A clean, native desktop client for GitHub.",
                            "Rust",
                            "just now",
                        ))
                        .child(Self::repository_row(
                            "yt-install",
                            "A lightweight tool to install media utilities.",
                            "Rust",
                            "yesterday",
                        ))
                        .child(Self::repository_row(
                            "WebForge",
                            "An experimental language and toolkit for the web.",
                            "JavaScript",
                            "3 days ago",
                        )),
                )
        } else if self.active_page == "Overview" {
            div()
                .flex()
                .flex_col()
                .gap_5()
                .child(
                    div()
                        .text_2xl()
                        .text_color(rgb(0xf1f5f9))
                        .child("Your workspace"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(0x9aa4b2))
                        .child("A clearer place to manage your GitHub activity."),
                )
                .child(
                    div()
                        .flex()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .p_4()
                                .rounded_lg()
                                .border_1()
                                .border_color(rgb(0x252b36))
                                .bg(rgb(0x171b23))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0x8491a2))
                                        .child("REPOSITORIES"),
                                )
                                .child(
                                    div()
                                        .text_2xl()
                                        .text_color(rgb(0xf1f5f9))
                                        .child("—"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0x687586))
                                        .child("Waiting for GitHub"),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p_4()
                                .rounded_lg()
                                .border_1()
                                .border_color(rgb(0x252b36))
                                .bg(rgb(0x171b23))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0x8491a2))
                                        .child("OPEN PULL REQUESTS"),
                                )
                                .child(
                                    div()
                                        .text_2xl()
                                        .text_color(rgb(0xf1f5f9))
                                        .child("—"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0x687586))
                                        .child("Waiting for GitHub"),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p_4()
                                .rounded_lg()
                                .border_1()
                                .border_color(rgb(0x252b36))
                                .bg(rgb(0x171b23))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0x8491a2))
                                        .child("OPEN ISSUES"),
                                )
                                .child(
                                    div()
                                        .text_2xl()
                                        .text_color(rgb(0xf1f5f9))
                                        .child("—"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(0x687586))
                                        .child("Waiting for GitHub"),
                                ),
                        ),
                )
                .child(
                    div()
                        .p_4()
                        .rounded_lg()
                        .border_1()
                        .border_color(rgb(0x252b36))
                        .bg(rgb(0x171b23))
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_base()
                                .text_color(rgb(0xe2e8f0))
                                .child("Getting started"),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(rgb(0x9aa4b2))
                                .child("Connect a GitHub account to load your repositories, pull requests, issues and activity."),
                        )
                        .child(
                            div()
                                .w(px(150.0))
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(rgb(0x6d7cff))
                                .text_sm()
                                .text_color(rgb(0xffffff))
                                .child("Connect GitHub"),
                        ),
                )
        } else {
            div()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(rgb(0x252b36))
                .bg(rgb(0x171b23))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_lg()
                        .text_color(rgb(0xf1f5f9))
                        .child(self.active_page.clone()),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(rgb(0x9aa4b2))
                        .child("This section is part of the application structure and will be connected in a later step."),
                )
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x11151c))
            .text_color(rgb(0xe2e8f0))
            .child(
                div()
                    .h(px(54.0))
                    .w_full()
                    .px_5()
                    .flex()
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(rgb(0x252b36))
                    .bg(rgb(0x141922))
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(0x8d99a9))
                            .child("GitNest  /  Workspace"),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .border_1()
                            .border_color(rgb(0x343d4b))
                            .text_xs()
                            .text_color(rgb(0x9aa4b2))
                            .child("GitHub API  ·  Offline preview"),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .child(sidebar)
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .p_6()
                            .flex()
                            .flex_col()
                            .gap_5()
                            .child(page_content),
                    ),
            )
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1180.0), px(760.0)), cx);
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
