/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_feed_Feed() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl FeedObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = FeedModel::shared();
    OBSERVED.call_once(|| model.observe(::std::sync::Arc::new(Relay)));
    let button_look = ::ferrotwin::desktop::ButtonLook {
        accent: (0xFF6750A4, 0xFFD0BCFF),
        on_accent: (0xFFFFFFFF, 0xFF381E72),
        destructive: (0xFFB3261E, 0xFFF2B8B5),
        border: (0xFFCAC4D0, 0xFF49454F),
    };
    let field_look = ::ferrotwin::desktop::FieldLook {
        accent: (0xFF6750A4, 0xFFD0BCFF),
        border: (0xFFCAC4D0, 0xFF49454F),
        fill: (0xFFF3EDF7, 0xFF2B2930),
    };
    ::ferrotwin::desktop::Screen::new(move |ui, window, cx| {
        let model = &model;
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12f32))
            .children({
                let mut children: ::std::vec::Vec<
                    ::ferrotwin::desktop::gpui::AnyElement,
                > = ::std::vec::Vec::new();
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Feed"))
                            .text_size(px(28f32))
                            .line_height(px(34f32))
                            .font_weight(::ferrotwin::desktop::gpui::FontWeight::BOLD)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.expr_seconds(),
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| model.set_draft(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "feed-draft",
                                            ),
                                            model.draft(),
                                            &::std::string::String::from("Type while it loads"),
                                            set,
                                            None,
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-block",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Block"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                &button_look,
                                                move |_| {
                                                    model.load_blocking();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-thread",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Thread"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                &button_look,
                                                move |_| {
                                                    model.load_thread();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-task",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Task"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                &button_look,
                                                move |_| {
                                                    model.load();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-twice",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Twice"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                &button_look,
                                                move |_| {
                                                    model.load_twice();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-stop",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Stop"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                &button_look,
                                                move |_| {
                                                    model.stop();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-race",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Race"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                &button_look,
                                                move |_| {
                                                    model.race();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::__private::ViewText::view_text(
                                                    &model.expr_count(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-http",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("HTTP"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                &button_look,
                                                move |_| {
                                                    model.open_posts();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "feed-pictures",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Pictures"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                &button_look,
                                                move |_| {
                                                    model.open_pictures();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(&model.status()),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .text_color(ui.color((0xFF49454F, 0xFFCAC4D0)))
                            .into_any_element(),
                    );
                if model.items_loading() {
                    children
                        .push(
                            div()
                                .child(::std::string::String::from("Loading…"))
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                } else {}
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.items_error(),
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                if model.has_items() {
                    for (__index0, item) in model.items().into_iter().enumerate() {
                        let __index0 = __index0 as u32;
                        children
                            .push(
                                div()
                                    .child(::ferrotwin::__private::ViewText::view_text(&item))
                                    .text_size(px(16f32))
                                    .line_height(px(22f32))
                                    .into_any_element(),
                            );
                    }
                } else {}
                children.push(div().flex_1().min_h_0().flex_1().into_any_element());
                children
            })
            .size_full()
            .pt(px(16f64 as f32))
            .pb(px(16f64 as f32))
            .pl(px(16f64 as f32))
            .pr(px(16f64 as f32))
            .into_any_element()
    })
}
