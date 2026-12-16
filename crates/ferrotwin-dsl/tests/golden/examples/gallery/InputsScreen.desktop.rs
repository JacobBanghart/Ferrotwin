/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_gallery_Inputs() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl InputsObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = InputsModel::shared();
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
            .id(::ferrotwin::desktop::gpui::SharedString::new_static("e1"))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_start()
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
                                &::ferrotwin::desktop::gpui::SharedString::new_static("e2"),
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
                                ::ferrotwin::desktop::unsupported("Picker", None, None),
                            )
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.expr_format_size_size(),
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported("Picker", None, None),
                            )
                            .mt(px(4f64 as f32))
                            .w(px(280f64 as f32))
                            .h(px(64f64 as f32))
                            .min_w(px(200f64 as f32))
                            .opacity(0.9f64 as f32)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported("Segmented", None, None),
                            )
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.expr_format_unit_unit(),
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported("Segmented", None, None),
                            )
                            .w_full()
                            .mt(px(4f64 as f32))
                            .mb(px(4f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: f64| model.set_volume(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .slider(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "inputs-volume",
                                            ),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::std::string::String::from("Volume"),
                                            ),
                                            model.volume(),
                                            0f64 as f64,
                                            10f64 as f64,
                                            Some(1f64 as f64),
                                            ::ferrotwin::__private::ViewText::view_text(
                                                &model.expr_volume(),
                                            ),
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
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.expr_format_volume_volume(),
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
                                move |value: f64| model.set_settings_gain(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .slider(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static("e3"),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::ferrotwin::i18n::translate(
                                                    ::std::string::String::from("gallery:gain"),
                                                ),
                                            ),
                                            model.settings_gain(),
                                            -1f64 as f64,
                                            1f64 as f64,
                                            None,
                                            ::ferrotwin::__private::ViewText::view_text(
                                                &model.gain_words(),
                                            ),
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
                        {
                            let set = {
                                let model = model.clone();
                                move |value: f64| model.set_level(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .slider(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static("e4"),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::std::string::String::from("Level"),
                                            ),
                                            model.level(),
                                            0f64 as f64,
                                            (::ferrotwin::__private::ViewNumber::view_number(
                                                &model.expr_self_top(),
                                            )) as f64,
                                            None,
                                            ::ferrotwin::__private::ViewText::view_text(
                                                &model.expr_level(),
                                            ),
                                            &button_look,
                                            set,
                                        ),
                                )
                        }
                            .w(px(200f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(8f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported("DatePicker", None, None),
                                            )
                                            .w_full()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::__private::ViewText::view_text(
                                                    &model.expr_birthday(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported("DatePicker", None, None),
                                            )
                                            .w_full()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::__private::ViewText::view_text(
                                                    &model.expr_alarm(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported("DatePicker", None, None),
                                            )
                                            .w_full()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::__private::ViewText::view_text(
                                                    &model.remind_utc(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::__private::ViewText::view_text(
                                                    &model.expr_remind_at(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported("DatePicker", None, None),
                                            )
                                            .w_full()
                                            .mb(px(4f64 as f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |on: bool| model.set_locked(on)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .toggle(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "inputs-locked",
                                            ),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::std::string::String::from("Locked"),
                                            ),
                                            model.locked(),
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
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported("Picker", None, None),
                                            )
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let set = {
                                                let model = model.clone();
                                                move |value: f64| model.set_level(value)
                                            };
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    ui
                                                        .slider(
                                                            &::ferrotwin::desktop::gpui::SharedString::new_static("e5"),
                                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                                ::std::string::String::from("Level in a row"),
                                                            ),
                                                            model.level(),
                                                            0f64 as f64,
                                                            1f64 as f64,
                                                            None,
                                                            ::ferrotwin::__private::ViewText::view_text(
                                                                &model.expr_level(),
                                                            ),
                                                            &button_look,
                                                            set,
                                                        ),
                                                )
                                        }
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .into_any_element(),
                    );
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
