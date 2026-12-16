/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_gallery_Rows() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl RowsObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = RowsModel::shared();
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
            .id(::ferrotwin::desktop::gpui::SharedString::new_static("rows-list"))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .w_full()
                    .gap(px(0f32))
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
                                div()
                                    .child(
                                        ::ferrotwin::__private::ViewText::view_text(
                                            &model.expr_picked(),
                                        ),
                                    )
                                    .text_size(px(16f32))
                                    .line_height(px(22f32))
                                    .into_any_element(),
                            );
                        children
                            .push(
                                {
                                    let model = model.clone();
                                    ui.button(
                                        &::ferrotwin::desktop::gpui::SharedString::new_static(
                                            "rows-keyed",
                                        ),
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("Keyed rows"),
                                        ),
                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                        &button_look,
                                        move |_| {
                                            model.keyed();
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
                                        &::ferrotwin::desktop::gpui::SharedString::new_static(
                                            "rows-tabs",
                                        ),
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("Tabs"),
                                        ),
                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                        &button_look,
                                        move |_| {
                                            model.sections();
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
                for (index, item) in model.items().into_iter().enumerate() {
                    let index = index as u32;
                    let row = div()
                        .id(
                            ::ferrotwin::desktop::gpui::SharedString::from(
                                format!("e2-{}", index),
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
                                            ::ferrotwin::__private::ViewText::view_text(&item.value),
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
                                            &::ferrotwin::desktop::gpui::SharedString::from(
                                                format!("e3-{}", index),
                                            ),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::std::string::String::from("Pick"),
                                            ),
                                            ::ferrotwin::desktop::ButtonKind::Plain,
                                            &button_look,
                                            move |_| {
                                                model.pick(index as u32);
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
                                            ::ferrotwin::desktop::unsupported(
                                                "Native(\"GalleryRowMark\")",
                                                None,
                                                None,
                                            ),
                                        )
                                        .flex_1()
                                        .min_w_0()
                                        .into_any_element(),
                                );
                            if item.expr_index_rem_2_eq_0 {
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::__private::ViewText::view_text(
                                                    &item.expr_item_to_uppercase,
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                            } else {}
                            children
                        });
                    let row = {
                        let model = model.clone();
                        row.cursor_pointer().on_click(move |_, _, _| model.pick(index))
                    };
                    rows.push(row.into_any_element());
                }
                rows
            })
            .size_full()
            .mt(px(2f64 as f32))
            .rounded(px(8f64 as f32))
            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
            .pt(px(2f64 as f32))
            .pb(px(16f64 as f32))
            .pl(px(16f64 as f32))
            .pr(px(16f64 as f32))
            .into_any_element()
    })
}
