/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_feed_Posts() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl PostsObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = PostsModel::shared();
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
            .id(::ferrotwin::desktop::gpui::SharedString::new_static("e1"))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .w_full()
                    .gap(px(12f32))
                    .mb(px(8f32))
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
                                            "posts-back",
                                        ),
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("‹ Feed"),
                                        ),
                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                        &button_look,
                                        move |_| {
                                            model.back();
                                        },
                                    )
                                }
                                    .into_any_element(),
                            );
                        children
                            .push(
                                div()
                                    .child(::std::string::String::from("Posts"))
                                    .text_size(px(28f32))
                                    .line_height(px(34f32))
                                    .font_weight(::ferrotwin::desktop::gpui::FontWeight::BOLD)
                                    .into_any_element(),
                            );
                        children
                            .push(
                                {
                                    let set = {
                                        let model = model.clone();
                                        move |value: ::std::string::String| model.set_url(value)
                                    };
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            ui
                                                .text_field(
                                                    &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                        "feed-url",
                                                    ),
                                                    model.url(),
                                                    &::std::string::String::from(
                                                        "https://jsonplaceholder.typicode.com/posts",
                                                    ),
                                                    set,
                                                    Some({
                                                        let model = model.clone();
                                                        ::std::boxed::Box::new(move || {
                                                            model.load();
                                                        }) as ::std::boxed::Box<dyn Fn()>
                                                    }),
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
                                {
                                    let set = {
                                        let model = model.clone();
                                        move |on: bool| model.set_platform(on)
                                    };
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            ui
                                                .toggle(
                                                    &::ferrotwin::desktop::gpui::SharedString::new_static("e2"),
                                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                                        ::std::string::String::from("Platform client"),
                                                    ),
                                                    model.platform(),
                                                    &button_look,
                                                    set,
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
                                                            "feed-load",
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Load"),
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
                                                            "feed-measure",
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Measure 1 MB"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.measure();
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
                        children
                    }),
            )
            .children({
                let mut rows: ::std::vec::Vec<::ferrotwin::desktop::gpui::AnyElement> = ::std::vec::Vec::new();
                for (index, post) in model.posts().into_iter().enumerate() {
                    let index = index as u32;
                    let row = div()
                        .id(
                            ::ferrotwin::desktop::gpui::SharedString::from(
                                format!("e3-{}", index),
                            ),
                        )
                        .flex()
                        .flex_row()
                        .items_center()
                        .w_full()
                        .gap(px(8f32))
                        .py(px(4f32))
                        .children({
                            let mut children: ::std::vec::Vec<
                                ::ferrotwin::desktop::gpui::AnyElement,
                            > = ::std::vec::Vec::new();
                            children
                                .push(
                                    div()
                                        .child(
                                            ::ferrotwin::desktop::unsupported(
                                                "Image from the web",
                                                None,
                                                Some(40f32 as f64),
                                            ),
                                        )
                                        .flex_none()
                                        .into_any_element(),
                                );
                            children
                                .push(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_start()
                                        .gap(px(4f32))
                                        .children({
                                            let mut children: ::std::vec::Vec<
                                                ::ferrotwin::desktop::gpui::AnyElement,
                                            > = ::std::vec::Vec::new();
                                            children
                                                .push(
                                                    div()
                                                        .child(
                                                            ::ferrotwin::__private::ViewText::view_text(&post.title),
                                                        )
                                                        .text_size(px(17f32))
                                                        .line_height(px(22f32))
                                                        .font_weight(
                                                            ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                                                        )
                                                        .into_any_element(),
                                                );
                                            children
                                                .push(
                                                    div()
                                                        .child(
                                                            ::ferrotwin::__private::ViewText::view_text(&post.body),
                                                        )
                                                        .text_size(px(12f32))
                                                        .line_height(px(16f32))
                                                        .text_color(ui.color((0xFF49454F, 0xFFCAC4D0)))
                                                        .line_clamp(3f64 as usize)
                                                        .into_any_element(),
                                                );
                                            children
                                        })
                                        .flex_1()
                                        .min_w_0()
                                        .into_any_element(),
                                );
                            children
                        });
                    rows.push(row.into_any_element());
                }
                rows
            })
            .size_full()
            .pt(px(16f64 as f32))
            .pb(px(16f64 as f32))
            .pl(px(16f64 as f32))
            .pr(px(16f64 as f32))
            .into_any_element()
    })
}
