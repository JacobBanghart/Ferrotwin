/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_gallery_Keyed() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl KeyedObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = KeyedModel::shared();
    OBSERVED.call_once(|| model.observe(::std::sync::Arc::new(Relay)));
    model.appeared();
    let button_look = ::ferrotwin::desktop::ButtonLook {
        accent: (0xFF4C2A85, 0xFFC4B5FD),
        on_accent: (0xFFFFFFFF, 0xFF381E72),
        destructive: (0xFFB3261E, 0xFFF2B8B5),
        border: (0xFFCAC4D0, 0xFF49454F),
    };
    let field_look = ::ferrotwin::desktop::FieldLook {
        accent: (0xFF4C2A85, 0xFFC4B5FD),
        border: (0xFFCAC4D0, 0xFF49454F),
        fill: (0xFFF3EDF7, 0xFF2B2930),
    };
    ::ferrotwin::desktop::Screen::new(move |ui, window, cx| {
        let model = &model;
        div()
            .id(::ferrotwin::desktop::gpui::SharedString::new_static("keyed-list"))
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
                                        &::ferrotwin::desktop::gpui::SharedString::new_static("e1"),
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("‹ Back"),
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
                                {
                                    let model = model.clone();
                                    ui.button(
                                        &::ferrotwin::desktop::gpui::SharedString::new_static("e2"),
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("Add above"),
                                        ),
                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                        &button_look,
                                        move |_| {
                                            model.prepend();
                                        },
                                    )
                                }
                                    .into_any_element(),
                            );
                        children
                    }),
            )
            .children({
                let mut rows: ::std::vec::Vec<::ferrotwin::desktop::gpui::AnyElement> = ::std::vec::Vec::new();
                for (__index0, entry) in model.entries().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    let row = div()
                        .id(
                            ::ferrotwin::desktop::gpui::SharedString::from(
                                format!("e3-{}", __index0),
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
                                                Some(32f32 as f64),
                                            ),
                                        )
                                        .flex_none()
                                        .into_any_element(),
                                );
                            children
                                .push(
                                    div()
                                        .child(
                                            ::ferrotwin::__private::ViewText::view_text(&entry.title),
                                        )
                                        .text_size(px(16f32))
                                        .line_height(px(22f32))
                                        .flex_1()
                                        .min_w_0()
                                        .into_any_element(),
                                );
                            children
                                .push(
                                    div()
                                        .child(
                                            ::ferrotwin::__private::ViewText::view_text(
                                                &entry.expr_entry_id,
                                            ),
                                        )
                                        .text_size(px(16f32))
                                        .line_height(px(22f32))
                                        .flex_none()
                                        .into_any_element(),
                                );
                            children
                        });
                    rows.push(row.into_any_element());
                }
                rows
            })
            .size_full()
            .into_any_element()
    })
}
