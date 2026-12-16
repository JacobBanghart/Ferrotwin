/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_feed_Pictures() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl PicturesObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = PicturesModel::shared();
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
                                            "pictures-back",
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
                                    .child(::std::string::String::from("Pictures"))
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
                                        move |value: ::std::string::String| model.set_server(value)
                                    };
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            ui
                                                .text_field(
                                                    &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                        "pictures-server",
                                                    ),
                                                    model.server(),
                                                    &::std::string::String::from("https://10.0.2.2:8443"),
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
                                    let model = model.clone();
                                    ui.button(
                                        &::ferrotwin::desktop::gpui::SharedString::new_static(
                                            "pictures-load",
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
                            .push(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(12f32))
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
                                                            Some(72f32 as f64),
                                                        ),
                                                    )
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(
                                                        ::ferrotwin::desktop::unsupported(
                                                            "Image from the web",
                                                            None,
                                                            Some(72f32 as f64),
                                                        ),
                                                    )
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(
                                                        ::ferrotwin::desktop::unsupported(
                                                            "Image from the web",
                                                            None,
                                                            Some(72f32 as f64),
                                                        ),
                                                    )
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(
                                                        ::ferrotwin::desktop::unsupported(
                                                            "Image from the web",
                                                            None,
                                                            Some(72f32 as f64),
                                                        ),
                                                    )
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                    })
                                    .into_any_element(),
                            );
                        children
                    }),
            )
            .children({
                let mut rows: ::std::vec::Vec<::ferrotwin::desktop::gpui::AnyElement> = ::std::vec::Vec::new();
                for (__index0, row) in model.rows().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    let row = div()
                        .id(
                            ::ferrotwin::desktop::gpui::SharedString::from(
                                format!("e2-{}", __index0),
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
                                                Some(48f32 as f64),
                                            ),
                                        )
                                        .flex_none()
                                        .into_any_element(),
                                );
                            children
                                .push(
                                    div()
                                        .child(
                                            ::ferrotwin::__private::ViewText::view_text(&row.title),
                                        )
                                        .text_size(px(16f32))
                                        .line_height(px(22f32))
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
