/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_notes_NoteDetail() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl NoteDetailObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = NoteDetailModel::shared();
    OBSERVED.call_once(|| model.observe(::std::sync::Arc::new(Relay)));
    let button_look = ::ferrotwin::desktop::ButtonLook {
        accent: (0xFF4C2A85, 0xFFC4B5FD),
        on_accent: (0xFFFFFFFF, 0xFF381E72),
        destructive: (0xFFB3261E, 0xFFF2B8B5),
        border: (0xFFD9CCF5, 0xFF4C3B73),
    };
    let field_look = ::ferrotwin::desktop::FieldLook {
        accent: (0xFF4C2A85, 0xFFC4B5FD),
        border: (0xFFD9CCF5, 0xFF4C3B73),
        fill: (0xFFF3EEFC, 0xFF2A2140),
    };
    ::ferrotwin::desktop::Screen::new(move |ui, window, cx| {
        let model = &model;
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(16f32))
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
                                    ::std::string::String::from("‹ Notes"),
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
                                ::ferrotwin::__private::ViewText::view_text(&model.text()),
                            )
                            .text_size(px(28f32))
                            .line_height(px(34f32))
                            .font_weight(::ferrotwin::desktop::gpui::FontWeight::BOLD)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(&model.added()),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let model = model.clone();
                            ui.button(
                                &::ferrotwin::desktop::gpui::SharedString::new_static("e2"),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Delete note"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Destructive,
                                &button_look,
                                move |_| {
                                    model.delete();
                                },
                            )
                        }
                            .into_any_element(),
                    );
                if model.has_others() {
                    children
                        .push(
                            div()
                                .child(
                                    ::std::string::String::from("Other notes").to_uppercase(),
                                )
                                .text_size(px(12f32))
                                .line_height(px(16f32))
                                .font_weight(
                                    ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                                )
                                .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                                .into_any_element(),
                        );
                    for (__index0, other) in model.others().into_iter().enumerate() {
                        let __index0 = __index0 as u32;
                        children
                            .push(
                                div()
                                    .child(::ferrotwin::__private::ViewText::view_text(&other))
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
