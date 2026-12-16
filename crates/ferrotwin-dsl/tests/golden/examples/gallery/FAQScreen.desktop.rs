/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_gallery_FAQ() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl FAQObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = FAQModel::shared();
    OBSERVED.call_once(|| model.observe(::std::sync::Arc::new(Relay)));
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
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8f32))
            .children({
                let mut children: ::std::vec::Vec<
                    ::ferrotwin::desktop::gpui::AnyElement,
                > = ::std::vec::Vec::new();
                for (__index0, question) in model.questions().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    children
                        .push(
                            div()
                                .child(
                                    ::ferrotwin::__private::ViewText::view_text(&question.title),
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
                                        &question.r#type,
                                    ),
                                )
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                }
                for (__index0, item) in model.a().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    children
                        .push(
                            div()
                                .child(
                                    ::ferrotwin::__private::ViewText::view_text(
                                        &item.expr_item_len,
                                    ),
                                )
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                }
                if model.expr_read_and_write() {
                    children
                        .push(
                            div()
                                .child(::std::string::String::from("Both"))
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                } else {}
                children
                    .push(
                        {
                            let model = model.clone();
                            ui.button(
                                &::ferrotwin::desktop::gpui::SharedString::new_static("e1"),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Lock"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                &button_look,
                                move |_| {
                                    model.lock();
                                },
                            )
                        }
                            .into_any_element(),
                    );
                children
            })
            .size_full()
            .into_any_element()
    })
}
