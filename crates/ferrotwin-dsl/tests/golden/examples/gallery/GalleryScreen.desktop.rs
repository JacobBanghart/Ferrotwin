/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_gallery_Gallery() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl GalleryObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = GalleryModel::shared();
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
            .id(::ferrotwin::desktop::gpui::SharedString::new_static("gallery-scroll"))
            .overflow_y_scroll()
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
                            .child(::std::string::String::from("Text").to_uppercase())
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e1"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Literal"))
                            .text_size(px(28f32))
                            .line_height(px(34f32))
                            .font_weight(::ferrotwin::desktop::gpui::FontWeight::NORMAL)
                            .text_color(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::i18n::translate(
                                    ::std::string::String::from("gallery:translated"),
                                ),
                            )
                            .text_size(px(17f32))
                            .line_height(px(22f32))
                            .font_weight(::ferrotwin::desktop::gpui::FontWeight::MEDIUM)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(&model.name())
                                    .to_uppercase(),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .line_clamp(1f64 as usize)
                            .text_center()
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.nickname(),
                                ),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(::ferrotwin::desktop::gpui::FontWeight::BOLD)
                            .text_color(ui.color((0xFF49454F, 0xFFCAC4D0)))
                            .italic()
                            .line_through()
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
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.expr_ratio(),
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
                                {
                                    let mut words = ::std::string::String::new();
                                    words.push_str(&::std::string::String::from("Runs: "));
                                    words
                                        .push_str(
                                            &::ferrotwin::__private::ViewText::view_text(&model.name()),
                                        );
                                    words
                                        .push_str(&::std::string::String::from(" highlighted"));
                                    words.push_str(&::std::string::String::from(" medium"));
                                    words
                                        .push_str(
                                            &::ferrotwin::i18n::translate(
                                                ::std::string::String::from("gallery:translated"),
                                            ),
                                        );
                                    words.push_str(&::std::string::String::from(" struck"));
                                    for (index, word) in model.words().into_iter().enumerate() {
                                        if word.expr_index_eq_0 {
                                            words
                                                .push_str(
                                                    &::ferrotwin::__private::ViewText::view_text(&word.value),
                                                );
                                        } else {
                                            words
                                                .push_str(
                                                    &::ferrotwin::__private::ViewText::view_text(
                                                        &word.expr_format_word,
                                                    ),
                                                );
                                        }
                                    }
                                    for (_, tile) in model.tiles().into_iter().enumerate() {
                                        if !tile.done {
                                            words
                                                .push_str(
                                                    &::ferrotwin::__private::ViewText::view_text(&tile.title),
                                                );
                                        } else {
                                            words
                                                .push_str(
                                                    &::ferrotwin::__private::ViewText::view_text(&tile.title),
                                                );
                                        }
                                    }
                                    words
                                }
                                    .to_uppercase(),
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
                                    &model.summary(),
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                if !model.scrolled() {
                    children
                        .push(
                            div()
                                .child(
                                    ::std::string::String::from("Scroll for more")
                                        .to_uppercase(),
                                )
                                .text_size(px(12f32))
                                .line_height(px(16f32))
                                .font_weight(
                                    ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                                )
                                .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                                .line_clamp(2f64 as usize)
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e2"),
                                )
                                .role(::ferrotwin::desktop::gpui::Role::Heading)
                                .into_any_element(),
                        );
                } else {}
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from("Rows, stacks and flows")
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e3"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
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
                                            .child(::std::string::String::from("Fills the row"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("Natural width"))
                                            .text_size(px(12f32))
                                            .line_height(px(16f32))
                                            .text_color(ui.color((0xFF49454F, 0xFFCAC4D0)))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let set = {
                                                let model = model.clone();
                                                move |value: ::std::string::String| model.set_name(value)
                                            };
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    ui
                                                        .text_field(
                                                            &::ferrotwin::desktop::gpui::SharedString::new_static("e4"),
                                                            model.name(),
                                                            &::std::string::String::from("In a row"),
                                                            set,
                                                            None,
                                                            &field_look,
                                                            window,
                                                            cx,
                                                        ),
                                                )
                                        }
                                            .flex_none()
                                            .w(px(120f64 as f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .w(px(2f32))
                                            .h_full()
                                            .bg(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("Centered"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                            })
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
                                            .child(::std::string::String::from("Fits"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("beside"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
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
                            .gap(px(12f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::std::string::String::from(
                                                    "A label far too long to share a phone's row with what comes after it",
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .w(px(1f32))
                                            .h_full()
                                            .bg(ui.color((0xFFCAC4D0, 0xFF49454F)))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "gallery-stacks-second",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Its action, also long"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                &button_look,
                                                move |_| {
                                                    model.submit();
                                                },
                                            )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .into_any_element(),
                    );
                children.push(div().relative().child(div().flex_1()).into_any_element());
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(8f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("A fixed width"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children.push(div().flex_1().into_any_element());
                                children
                            })
                            .w(px(120f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap(px(8f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("Top"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(2f32))
                                            .children({
                                                let mut children: ::std::vec::Vec<
                                                    ::ferrotwin::desktop::gpui::AnyElement,
                                                > = ::std::vec::Vec::new();
                                                children
                                                    .push(
                                                        div()
                                                            .child(::std::string::String::from("A"))
                                                            .text_size(px(16f32))
                                                            .line_height(px(22f32))
                                                            .into_any_element(),
                                                    );
                                                children
                                                    .push(
                                                        div()
                                                            .child(::std::string::String::from("B"))
                                                            .text_size(px(16f32))
                                                            .line_height(px(22f32))
                                                            .into_any_element(),
                                                    );
                                                children
                                            })
                                            .flex_1()
                                            .min_w_0()
                                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                                            .pt(px(4f64 as f32))
                                            .pb(px(4f64 as f32))
                                            .pl(px(4f64 as f32))
                                            .pr(px(4f64 as f32))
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
                                                            .child(::std::string::String::from("C"))
                                                            .text_size(px(16f32))
                                                            .line_height(px(22f32))
                                                            .into_any_element(),
                                                    );
                                                children
                                            })
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .child(
                                img(
                                        ::std::path::Path::new(
                                            concat!(
                                                env!("CARGO_MANIFEST_DIR"), "/assets/", "swatch.png"
                                            ),
                                        ),
                                    )
                                    .size(px(48f32)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .child(::std::string::String::from("Center"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32)),
                                    ),
                            )
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .child(
                                div()
                                    .child(::std::string::String::from("Top start"))
                                    .text_size(px(16f32))
                                    .line_height(px(22f32)),
                            )
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .child(
                                div()
                                    .child(::std::string::String::from("Top end"))
                                    .text_size(px(16f32))
                                    .line_height(px(22f32)),
                            )
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .child(
                                div()
                                    .child(::std::string::String::from("Bottom start"))
                                    .text_size(px(16f32))
                                    .line_height(px(22f32)),
                            )
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .child(
                                div()
                                    .child(::std::string::String::from("Bottom end, filling"))
                                    .text_size(px(16f32))
                                    .line_height(px(22f32)),
                            )
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(8f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                for (index, word) in model.words().into_iter().enumerate() {
                                    let index = index as u32;
                                    if model.role_is_chip() {
                                        children
                                            .push(
                                                {
                                                    let model = model.clone();
                                                    ui.button(
                                                        &::ferrotwin::desktop::gpui::SharedString::from(
                                                            format!("gallery-chip-{}", index),
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Chip"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Prominent,
                                                        &button_look,
                                                        move |_| {
                                                            model.set_role_to_chip();
                                                        },
                                                    )
                                                }
                                                    .into_any_element(),
                                            );
                                    } else {
                                        children
                                            .push(
                                                {
                                                    let model = model.clone();
                                                    ui.button(
                                                        &::ferrotwin::desktop::gpui::SharedString::from(
                                                            format!("gallery-chip-{}", index),
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Chip"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.set_role_to_chip();
                                                        },
                                                    )
                                                }
                                                    .into_any_element(),
                                            );
                                    }
                                    children
                                        .push(
                                            div()
                                                .child(
                                                    ::ferrotwin::__private::ViewText::view_text(&word.value),
                                                )
                                                .text_size(px(16f32))
                                                .line_height(px(22f32))
                                                .into_any_element(),
                                        );
                                }
                                children
                            })
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Cards").to_uppercase())
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e5"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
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
                                                .child(::std::string::String::from("Card"))
                                                .text_size(px(16f32))
                                                .line_height(px(22f32))
                                                .into_any_element(),
                                        );
                                    children
                                })
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static(
                                        "gallery-card",
                                    ),
                                )
                                .w_full()
                                .h(px(80f64 as f32))
                                .min_w(px(120f64 as f32))
                                .rounded(px(16f64 as f32))
                                .shadow_md()
                                .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                                .border(px(2f64 as f32))
                                .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                                .pt(px(8f64 as f32))
                                .pb(px(8f64 as f32))
                                .pl(px(16f64 as f32))
                                .pr(px(16f64 as f32))
                                .opacity(0.9f64 as f32)
                                .when(model.strict(), |e| e.opacity(0.5))
                                .aria_label(
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::ferrotwin::__private::ViewText::view_text(
                                            &model.summary(),
                                        ),
                                    ),
                                )
                                .cursor_pointer()
                                .when(model.on(), |e| e.on_click(tapped))
                        }
                            .when(!model.on(), |e| e.opacity(0.5))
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
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(0f32))
                                            .children({
                                                let mut children: ::std::vec::Vec<
                                                    ::ferrotwin::desktop::gpui::AnyElement,
                                                > = ::std::vec::Vec::new();
                                                children
                                                    .push(
                                                        div()
                                                            .text_size(px(24f32))
                                                            .line_height(px(24f32))
                                                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                                                            .child("•")
                                                            .into_any_element(),
                                                    );
                                                children
                                            })
                                            .id(
                                                ::ferrotwin::desktop::gpui::SharedString::new_static("e6"),
                                            )
                                            .flex_none()
                                            .size(px(64f64 as f32))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(px(32f64 as f32))
                                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                            .border(px(1f64 as f32))
                                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                            .border_dashed()
                                            .aria_label(
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Dashed"),
                                                ),
                                            )
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(0f32))
                                            .children({
                                                let mut children: ::std::vec::Vec<
                                                    ::ferrotwin::desktop::gpui::AnyElement,
                                                > = ::std::vec::Vec::new();
                                                children
                                                    .push(
                                                        div()
                                                            .child(::std::string::String::from("Fixed width"))
                                                            .text_size(px(16f32))
                                                            .line_height(px(22f32))
                                                            .into_any_element(),
                                                    );
                                                children
                                            })
                                            .flex_none()
                                            .w(px(100f64 as f32))
                                            .rounded(px(12f64 as f32))
                                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                            .border(px(1f64 as f32))
                                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                            .pt(px(16f64 as f32))
                                            .pb(px(16f64 as f32))
                                            .pl(px(16f64 as f32))
                                            .pr(px(16f64 as f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .items_start()
                                            .gap(px(0f32))
                                            .children({
                                                let mut children: ::std::vec::Vec<
                                                    ::ferrotwin::desktop::gpui::AnyElement,
                                                > = ::std::vec::Vec::new();
                                                children
                                                    .push(
                                                        div()
                                                            .child(::std::string::String::from("Rigid"))
                                                            .text_size(px(16f32))
                                                            .line_height(px(22f32))
                                                            .into_any_element(),
                                                    );
                                                children
                                            })
                                            .id(
                                                ::ferrotwin::desktop::gpui::SharedString::new_static("e7"),
                                            )
                                            .flex_none()
                                            .rounded(px(12f64 as f32))
                                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                            .border(px(1f64 as f32))
                                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                            .pt(px(16f64 as f32))
                                            .pb(px(16f64 as f32))
                                            .pl(px(16f64 as f32))
                                            .pr(px(16f64 as f32))
                                            .aria_label(
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::ferrotwin::i18n::translate(
                                                        ::std::string::String::from("gallery:card"),
                                                    ),
                                                ),
                                            )
                                            .into_any_element(),
                                    );
                                children
                            })
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Inputs").to_uppercase())
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e8"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| model.set_name(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "gallery-plain-field",
                                            ),
                                            model.name(),
                                            &::std::string::String::from("Plain"),
                                            set,
                                            Some({
                                                let model = model.clone();
                                                ::std::boxed::Box::new(move || {
                                                    model.submit();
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
                                move |value: ::std::string::String| {
                                    model.set_form_email(value)
                                }
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "gallery-styled-field",
                                            ),
                                            model.form_email(),
                                            &::ferrotwin::i18n::translate(
                                                ::std::string::String::from("gallery:email"),
                                            ),
                                            set,
                                            Some({
                                                let model = model.clone();
                                                ::std::boxed::Box::new(move || {
                                                    model.submit();
                                                }) as ::std::boxed::Box<dyn Fn()>
                                            }),
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .h(px(48f64 as f32))
                            .rounded(px(16f64 as f32))
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                            .pl(px(12f64 as f32))
                            .pr(px(12f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| model.set_name(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static("e9"),
                                            model.name(),
                                            &::std::string::String::from("Number"),
                                            set,
                                            None,
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .h(px(48f64 as f32))
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| model.set_name(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "e10",
                                            ),
                                            model.name(),
                                            &::std::string::String::from("Phone"),
                                            set,
                                            None,
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .h(px(48f64 as f32))
                            .rounded(px(12f64 as f32))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| model.set_name(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "e11",
                                            ),
                                            model.name(),
                                            &::std::string::String::from("Area"),
                                            set,
                                            None,
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .min_h(px(120f64 as f32))
                            .rounded(px(12f64 as f32))
                            .pt(px(8f64 as f32))
                            .pb(px(8f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| {
                                    model.set_form_email(value)
                                }
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "e12",
                                            ),
                                            model.form_email(),
                                            &::std::string::String::from("The same field"),
                                            set,
                                            None,
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .h(px(48f64 as f32))
                            .rounded(px(12f64 as f32))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| {
                                    model.set_form_type(value)
                                }
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "e13",
                                            ),
                                            model.form_type(),
                                            &::std::string::String::from("A raw identifier"),
                                            set,
                                            None,
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .h(px(48f64 as f32))
                            .rounded(px(12f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |on: bool| model.set_on(on)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .toggle(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "gallery-toggle",
                                            ),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::std::string::String::from("Plain toggle"),
                                            ),
                                            model.on(),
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
                                move |on: bool| model.set_form_agree(on)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .toggle(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "e14",
                                            ),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::ferrotwin::i18n::translate(
                                                    ::std::string::String::from("gallery:agree"),
                                                ),
                                            ),
                                            model.form_agree(),
                                            &button_look,
                                            set,
                                        ),
                                )
                        }
                            .w_full()
                            .into_any_element(),
                    );
                if model.form_agree() {
                    children
                        .push(
                            div()
                                .child(::std::string::String::from("Agreed"))
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                } else {
                    children
                        .push(
                            div()
                                .child(::std::string::String::from("Not yet"))
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                }
                if model.form_plan_is_monthly() {
                    children
                        .push(
                            {
                                let model = model.clone();
                                ui.button(
                                    &::ferrotwin::desktop::gpui::SharedString::new_static(
                                        "e15",
                                    ),
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::std::string::String::from("Monthly"),
                                    ),
                                    ::ferrotwin::desktop::ButtonKind::Prominent,
                                    &button_look,
                                    move |_| {
                                        model.set_form_plan_to_monthly();
                                    },
                                )
                            }
                                .into_any_element(),
                        );
                } else {
                    children
                        .push(
                            {
                                let model = model.clone();
                                ui.button(
                                        &::ferrotwin::desktop::gpui::SharedString::new_static(
                                            "e16",
                                        ),
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("Monthly"),
                                        ),
                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                        &button_look,
                                        move |_| {
                                            model.set_form_plan_to_monthly();
                                        },
                                    )
                                    .aria_label(
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("Monthly plan"),
                                        ),
                                    )
                            }
                                .into_any_element(),
                        );
                }
                if model.form_plan_is_empty() {
                    children
                        .push(
                            {
                                let model = model.clone();
                                ui.button(
                                    &::ferrotwin::desktop::gpui::SharedString::new_static(
                                        "e17",
                                    ),
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::std::string::String::from("Yearly"),
                                    ),
                                    ::ferrotwin::desktop::ButtonKind::Prominent,
                                    &button_look,
                                    move |_| {
                                        model.set_form_plan_to_empty();
                                    },
                                )
                            }
                                .into_any_element(),
                        );
                } else {
                    children
                        .push(
                            {
                                let model = model.clone();
                                ui.button(
                                    &::ferrotwin::desktop::gpui::SharedString::new_static(
                                        "e18",
                                    ),
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::std::string::String::from("Yearly"),
                                    ),
                                    ::ferrotwin::desktop::ButtonKind::Plain,
                                    &button_look,
                                    move |_| {
                                        model.set_form_plan_to_empty();
                                    },
                                )
                            }
                                .into_any_element(),
                        );
                }
                children
                    .push(
                        {
                            let model = model.clone();
                            ui.button(
                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                    "gallery-button",
                                ),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Prominent"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                &button_look,
                                move |_| {
                                    model.show();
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
                                        "gallery-rows",
                                    ),
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::ferrotwin::i18n::translate(
                                            ::std::string::String::from("gallery:plain"),
                                        ),
                                    ),
                                    ::ferrotwin::desktop::ButtonKind::Plain,
                                    &button_look,
                                    move |_| {
                                        model.rows();
                                    },
                                )
                                .aria_label(
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::ferrotwin::i18n::translate(
                                            ::std::string::String::from("gallery:open-rows"),
                                        ),
                                    ),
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
                                        "e19",
                                    ),
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::std::string::String::from("Destructive"),
                                    ),
                                    ::ferrotwin::desktop::ButtonKind::Destructive,
                                    &button_look,
                                    move |_| {
                                        model.dismiss();
                                    },
                                )
                                .aria_label(
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::std::string::String::from("Close"),
                                    ),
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
                                    "gallery-inputs",
                                ),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Pickers and sliders"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Plain,
                                &button_look,
                                move |_| {
                                    model.inputs();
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
                                    "gallery-show-sheet",
                                ),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Bottom sheet"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Plain,
                                &button_look,
                                move |_| {
                                    model.show_sheet();
                                },
                            )
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from("Pictures").to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e20"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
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
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(28f32))
                                            .line_height(px(28f32))
                                            .text_color(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        img(
                                                ::std::path::Path::new(
                                                    concat!(
                                                        env!("CARGO_MANIFEST_DIR"), "/assets/", "swatch.png"
                                                    ),
                                                ),
                                            )
                                            .size(px(40f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        img(
                                                ::std::path::Path::new(
                                                    concat!(
                                                        env!("CARGO_MANIFEST_DIR"), "/assets/", "swatch.png"
                                                    ),
                                                ),
                                            )
                                            .size(px(48f32))
                                            .rounded(px(12f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        img(
                                                ::std::path::Path::new(
                                                    concat!(
                                                        env!("CARGO_MANIFEST_DIR"), "/assets/", "swatch.png"
                                                    ),
                                                ),
                                            )
                                            .size(px(48f32))
                                            .rounded_full()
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
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("🔔")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("•")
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
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported(
                                                    "Image from the web",
                                                    None,
                                                    Some(56f32 as f64),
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
                                                    Some(48f32 as f64),
                                                ),
                                            )
                                            .flex_none()
                                            .bg(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                                            .into_any_element(),
                                    );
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
                                            .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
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
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported(
                                                    "Photo",
                                                    None,
                                                    Some(56f32 as f64),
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
                                                    "Photo",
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
                                                ::ferrotwin::desktop::unsupported(
                                                    "Photo",
                                                    None,
                                                    Some(48f32 as f64),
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
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Canvas",
                                    Some(::std::string::String::from("Pulse")),
                                    Some(120f32 as f64),
                                ),
                            )
                            .w_full()
                            .h(px(120f64 as f32))
                            .rounded(px(12f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Canvas",
                                    Some(::std::string::String::from("Pulse, on")),
                                    Some(200f32 as f64),
                                ),
                            )
                            .w_full()
                            .h(px(200f64 as f32))
                            .rounded(px(12f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .w_full()
                            .h(px(8.))
                            .rounded_full()
                            .bg(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                    .w(
                                        ::ferrotwin::desktop::gpui::relative(
                                            (model.ratio() as f32).clamp(0.0, 1.0),
                                        ),
                                    ),
                            )
                            .w_full()
                            .h(px(8f64 as f32))
                            .rounded(px(4f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .w_full()
                            .h(px(8.))
                            .rounded_full()
                            .bg(ui.color((0xFFCAC4D0, 0xFF49454F)))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                    .w(
                                        ::ferrotwin::desktop::gpui::relative(
                                            (model.progress() as f32).clamp(0.0, 1.0),
                                        ),
                                    ),
                            )
                            .w_full()
                            .h(px(6f64 as f32))
                            .rounded(px(3f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Native(\"GalleryBadge\")",
                                    None,
                                    None,
                                ),
                            )
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .h(px(1f32))
                            .w_full()
                            .bg(ui.color((0xFFCAC4D0, 0xFF49454F)))
                            .into_any_element(),
                    );
                children.push(div().h(px(16f32)).flex_none().into_any_element());
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from("Expressions and looks")
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e21"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                if model.expr_not_tiles_is_empty_and_count_ge_0() {
                    children
                        .push(
                            div()
                                .child(::std::string::String::from("Has tiles"))
                                .text_size(px(12f32))
                                .line_height(px(16f32))
                                .font_weight(
                                    ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                                )
                                .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                                .into_any_element(),
                        );
                } else {}
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.expr_format_of_count_tiles_len(),
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap(px(0f32))
                                .children({
                                    let mut children: ::std::vec::Vec<
                                        ::ferrotwin::desktop::gpui::AnyElement,
                                    > = ::std::vec::Vec::new();
                                    children
                                        .push(
                                            div()
                                                .child(
                                                    ::ferrotwin::__private::ViewText::view_text(
                                                        &model.expr_name_to_uppercase(),
                                                    ),
                                                )
                                                .text_size(px(16f32))
                                                .line_height(px(22f32))
                                                .into_any_element(),
                                        );
                                    children
                                })
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e22"),
                                )
                                .w_full()
                                .rounded(px(16f64 as f32))
                                .bg(ui.color((0x33C4B5FD, 0x33C4B5FD)))
                                .border(px(1f64 as f32))
                                .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                                .pt(px(12f64 as f32))
                                .pb(px(12f64 as f32))
                                .pl(px(12f64 as f32))
                                .pr(px(12f64 as f32))
                                .when(model.expr_ratio_gt_0p5(), |e| e.opacity(0.5))
                                .aria_label(
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::std::string::String::from("Looked"),
                                    ),
                                )
                                .cursor_pointer()
                                .when(model.expr_not_strict(), |e| e.on_click(tapped))
                        }
                            .when(!model.expr_not_strict(), |e| e.opacity(0.5))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from("Values chosen by the state")
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e23"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("Chosen"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .text_color(
                                                ui
                                                    .color(
                                                        (if !model.on() {
                                                            (0xFF6B6880, 0xFFA8A4BD)
                                                        } else {
                                                            (0xFF4C2A85, 0xFFC4B5FD)
                                                        }),
                                                    ),
                                            )
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .text_size(px(0f32))
                                            .line_height(px(0f32))
                                            .child("•")
                                            .into_any_element(),
                                    );
                                children
                                    .push(div().h(px(0f32)).flex_none().into_any_element());
                                children
                            })
                            .w_full()
                            .rounded(px(12f64 as f32))
                            .shadow_md()
                            .bg(
                                ui
                                    .color(
                                        (if model.on() {
                                            (0xFF4C2A85, 0xFFC4B5FD)
                                        } else {
                                            (0xFFF3EEFC, 0xFF2A2140)
                                        }),
                                    ),
                            )
                            .border(px((if model.open() { 2f64 } else { 1f64 }) as f32))
                            .border_color(
                                ui
                                    .color(
                                        (if model.role_is_admin() {
                                            (0xFF4C2A85, 0xFFC4B5FD)
                                        } else {
                                            (if model.strict() {
                                                (0xFF6B6880, 0xFFA8A4BD)
                                            } else {
                                                (0xFFD9CCF5, 0xFF4C3B73)
                                            })
                                        }),
                                    ),
                            )
                            .pt(px((if model.strict() { 16f64 } else { 8f64 }) as f32))
                            .pb(px((if model.strict() { 16f64 } else { 8f64 }) as f32))
                            .pl(px((if model.strict() { 16f64 } else { 8f64 }) as f32))
                            .pr(px((if model.strict() { 16f64 } else { 8f64 }) as f32))
                            .opacity(
                                (if model.expr_count_gt_3() { 0.5f64 } else { 1f64 }) as f32,
                            )
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(div().h(px(0f32)).flex_none().into_any_element());
                                children
                            })
                            .w(
                                px(
                                    (::ferrotwin::__private::ViewNumber::view_number(
                                        &model.expr_self_progress_times_200(),
                                    )) as f32,
                                ),
                            )
                            .h(
                                px(
                                    (::ferrotwin::__private::ViewNumber::view_number(
                                        &model.expr_4_plus_ratio(),
                                    )) as f32,
                                ),
                            )
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .w_full()
                            .h(px(8.))
                            .rounded_full()
                            .bg(ui.color((0xFFCAC4D0, 0xFF49454F)))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                    .w(
                                        ::ferrotwin::desktop::gpui::relative(
                                            (model.expr_ratio_times_0p5() as f32).clamp(0.0, 1.0),
                                        ),
                                    ),
                            )
                            .w_full()
                            .h(px(6f64 as f32))
                            .rounded(px(3f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from(
                                        "The box model: one set of attributes, on every element",
                                    )
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e24"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Chrome on a leaf"))
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .text_color(ui.color((0xFFFFFFFF, 0xFFFFFFFF)))
                            .mt(px(6f64 as f32))
                            .mb(px(6f64 as f32))
                            .ml(px(4f64 as f32))
                            .mr(px(4f64 as f32))
                            .rounded(px(16f64 as f32))
                            .shadow_md()
                            .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .border(px(2f64 as f32))
                            .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                            .border_dashed()
                            .pt(px(4f64 as f32))
                            .pb(px(4f64 as f32))
                            .pl(px(8f64 as f32))
                            .pr(px(8f64 as f32))
                            .opacity(0.9f64 as f32)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Each side"))
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .mt(px(1f64 as f32))
                            .mb(px(2f64 as f32))
                            .ml(px(3f64 as f32))
                            .mr(px(4f64 as f32))
                            .h(px(40f64 as f32))
                            .min_w(px(80f64 as f32))
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .pt(px(1f64 as f32))
                            .pb(px(2f64 as f32))
                            .pl(px(3f64 as f32))
                            .pr(px(4f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .child(::std::string::String::from("A tappable leaf"))
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e25"),
                                )
                                .border(px(1f64 as f32))
                                .border_color(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                .pt(px(8f64 as f32))
                                .pb(px(8f64 as f32))
                                .pl(px(8f64 as f32))
                                .pr(px(8f64 as f32))
                                .when(model.strict(), |e| e.opacity(0.5))
                                .aria_label(
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::ferrotwin::__private::ViewText::view_text(
                                            &model.summary(),
                                        ),
                                    ),
                                )
                                .cursor_pointer()
                                .when(model.on(), |e| e.on_click(tapped))
                        }
                            .when(!model.on(), |e| e.opacity(0.5))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Words of a label"))
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e26"),
                            )
                            .aria_label(
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Grouped"),
                                ),
                            )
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
                                                ::std::string::String::from("A heading with a value"),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e27"),
                            )
                            .aria_value(
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::ferrotwin::__private::ViewText::view_text(
                                        &model.summary(),
                                    ),
                                ),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .text_size(px(20f32))
                                .line_height(px(20f32))
                                .child("★")
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static(
                                        "gallery-boxed-icon",
                                    ),
                                )
                                .ml(px(8f64 as f32))
                                .w(px(48f64 as f32))
                                .h(px(40f64 as f32))
                                .rounded(px(8f64 as f32))
                                .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                                .pt(px(2f64 as f32))
                                .pb(px(2f64 as f32))
                                .pl(px(2f64 as f32))
                                .pr(px(2f64 as f32))
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            img(
                                    ::std::path::Path::new(
                                        concat!(
                                            env!("CARGO_MANIFEST_DIR"), "/assets/", "swatch.png"
                                        ),
                                    ),
                                )
                                .size(px(48f32))
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static(
                                        "gallery-boxed-image",
                                    ),
                                )
                                .mt(px(2f64 as f32))
                                .mb(px(2f64 as f32))
                                .ml(px(2f64 as f32))
                                .mr(px(2f64 as f32))
                                .border(px(1f64 as f32))
                                .border_color(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                .pt(px(2f64 as f32))
                                .pb(px(2f64 as f32))
                                .pl(px(2f64 as f32))
                                .pr(px(2f64 as f32))
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .child(
                                    ::ferrotwin::desktop::unsupported(
                                        "Photo",
                                        None,
                                        Some(48f32 as f64),
                                    ),
                                )
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e28"),
                                )
                                .mt(px(2f64 as f32))
                                .mb(px(2f64 as f32))
                                .shadow_md()
                                .opacity(0.5f64 as f32)
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(0f32))
                                .children({
                                    let mut children: ::std::vec::Vec<
                                        ::ferrotwin::desktop::gpui::AnyElement,
                                    > = ::std::vec::Vec::new();
                                    children
                                        .push(
                                            div()
                                                .child(::std::string::String::from("On its fill's color"))
                                                .text_size(px(16f32))
                                                .line_height(px(22f32))
                                                .text_color(ui.color((0xFFFFFFFF, 0xFFFFFFFF)))
                                                .line_clamp(
                                                    (if model.open() { 1f64 } else { 2f64 }) as usize,
                                                )
                                                .flex_1()
                                                .min_w_0()
                                                .into_any_element(),
                                        );
                                    children
                                        .push(
                                            div()
                                                .text_size(px(20f32))
                                                .line_height(px(20f32))
                                                .text_color(ui.color((0xFFFFFFFF, 0xFFFFFFFF)))
                                                .child("›")
                                                .flex_none()
                                                .into_any_element(),
                                        );
                                    children
                                })
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static(
                                        "gallery-boxed-row",
                                    ),
                                )
                                .w_full()
                                .mb(px(4f64 as f32))
                                .rounded(
                                    px((if model.strict() { 16f64 } else { 8f64 }) as f32),
                                )
                                .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                .pt(px(8f64 as f32))
                                .pb(px(8f64 as f32))
                                .pl(px(8f64 as f32))
                                .pr(px(8f64 as f32))
                                .aria_label(
                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                        ::std::string::String::from("A tappable row"),
                                    ),
                                )
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("A"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("B"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .h(
                                px(
                                    (::ferrotwin::__private::ViewNumber::view_number(
                                        &model.expr_60_plus_ratio(),
                                    )) as f32,
                                ),
                            )
                            .min_w(px(50f64 as f32))
                            .rounded(
                                px(
                                    (::ferrotwin::__private::ViewNumber::view_number(
                                        &model.expr_ratio_times_8(),
                                    )) as f32,
                                ),
                            )
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(2f64 as f32))
                            .pb(px(2f64 as f32))
                            .pl(px(2f64 as f32))
                            .pr(px(2f64 as f32))
                            .opacity(0.9f64 as f32)
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .relative()
                                .child(
                                    div()
                                        .child(::std::string::String::from("Boxed"))
                                        .text_size(px(16f32))
                                        .line_height(px(22f32)),
                                )
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e29"),
                                )
                                .ml(px(8f64 as f32))
                                .mr(px(8f64 as f32))
                                .w(px(120f64 as f32))
                                .h(px(48f64 as f32))
                                .rounded(px(8f64 as f32))
                                .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                                .pt(px(2f64 as f32))
                                .pb(px(2f64 as f32))
                                .pl(px(2f64 as f32))
                                .pr(px(2f64 as f32))
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(px(0f32))
                                .children({
                                    let mut children: ::std::vec::Vec<
                                        ::ferrotwin::desktop::gpui::AnyElement,
                                    > = ::std::vec::Vec::new();
                                    children
                                        .push(
                                            div()
                                                .child(::std::string::String::from("Flow"))
                                                .text_size(px(16f32))
                                                .line_height(px(22f32))
                                                .into_any_element(),
                                        );
                                    children
                                })
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e30"),
                                )
                                .w_full()
                                .mt(px(2f64 as f32))
                                .mb(px(2f64 as f32))
                                .rounded(px(8f64 as f32))
                                .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                                .pt(px(8f64 as f32))
                                .pb(px(8f64 as f32))
                                .pl(px(8f64 as f32))
                                .pr(px(8f64 as f32))
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |value: ::std::string::String| model.set_name(value)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .text_field(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "gallery-boxed-field",
                                            ),
                                            model.name(),
                                            &::std::string::String::from("Boxed"),
                                            set,
                                            None,
                                            &field_look,
                                            window,
                                            cx,
                                        ),
                                )
                        }
                            .w_full()
                            .mt(px(4f64 as f32))
                            .mb(px(4f64 as f32))
                            .h(px(40f64 as f32))
                            .rounded(px(12f64 as f32))
                            .shadow_md()
                            .border(px(2f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(8f64 as f32))
                            .pb(px(8f64 as f32))
                            .pl(px(12f64 as f32))
                            .pr(px(12f64 as f32))
                            .opacity(0.9f64 as f32)
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let set = {
                                let model = model.clone();
                                move |on: bool| model.set_on(on)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .toggle(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                "e31",
                                            ),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::std::string::String::from("Boxed toggle"),
                                            ),
                                            model.on(),
                                            &button_look,
                                            set,
                                        ),
                                )
                        }
                            .w_full()
                            .mt(px(4f64 as f32))
                            .min_w(px(120f64 as f32))
                            .opacity(0.9f64 as f32)
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let model = model.clone();
                            ui.button(
                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                    "e32",
                                ),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Boxed button"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Plain,
                                &button_look,
                                move |_| {
                                    model.show();
                                },
                            )
                        }
                            .mt(px(4f64 as f32))
                            .w(px(160f64 as f32))
                            .h(px(44f64 as f32))
                            .min_w(px(120f64 as f32))
                            .opacity(0.9f64 as f32)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Canvas",
                                    Some(::std::string::String::from("Boxed canvas")),
                                    Some(200f32 as f64),
                                ),
                            )
                            .mt(px(4f64 as f32))
                            .mb(px(4f64 as f32))
                            .w(px(200f64 as f32))
                            .h(px(200f64 as f32))
                            .rounded(px(4f64 as f32))
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .w_full()
                            .h(px(8.))
                            .rounded_full()
                            .bg(ui.color((0xFFCAC4D0, 0xFF49454F)))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_full()
                                    .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                    .w(
                                        ::ferrotwin::desktop::gpui::relative(
                                            (model.ratio() as f32).clamp(0.0, 1.0),
                                        ),
                                    ),
                            )
                            .mt(px(4f64 as f32))
                            .mb(px(4f64 as f32))
                            .w(px(120f64 as f32))
                            .h(px(6f64 as f32))
                            .rounded(px(3f64 as f32))
                            .opacity(0.9f64 as f32)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .h(px(0f32))
                            .w_full()
                            .bg(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .mt(px(4f64 as f32))
                            .mb(px(4f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::std::string::String::from("Numbers from the state"),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .mt(px(2f64 as f32))
                            .mb(px(2f64 as f32))
                            .ml(px(2f64 as f32))
                            .mr(px(2f64 as f32))
                            .rounded(px((if model.on() { 8f64 } else { 12f64 }) as f32))
                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(4f64 as f32))
                            .pb(px(4f64 as f32))
                            .pl(px(4f64 as f32))
                            .pr(px(4f64 as f32))
                            .into_any_element(),
                    );
                children.push(div().into_any_element());
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from(
                                        "What fills, and what's in a fixed box",
                                    )
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e33"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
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
                                            .child(::std::string::String::from("Natural"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("Takes what's free"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_1()
                                            .min_w_0()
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
                                                            .child(::std::string::String::from("A share too"))
                                                            .text_size(px(16f32))
                                                            .line_height(px(22f32))
                                                            .into_any_element(),
                                                    );
                                                children
                                            })
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .relative()
                                            .child(
                                                div()
                                                    .child(::std::string::String::from("A share"))
                                                    .text_size(px(16f32))
                                                    .line_height(px(22f32)),
                                            )
                                            .flex_1()
                                            .min_w_0()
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
                                        div()
                                            .text_size(px(20f32))
                                            .line_height(px(20f32))
                                            .child("★")
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        img(
                                                ::std::path::Path::new(
                                                    concat!(
                                                        env!("CARGO_MANIFEST_DIR"), "/assets/", "swatch.png"
                                                    ),
                                                ),
                                            )
                                            .size(px(24f32))
                                            .flex_1()
                                            .min_w_0()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::desktop::unsupported(
                                                    "Photo",
                                                    None,
                                                    Some(24f32 as f64),
                                                ),
                                            )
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
                                                    "e34",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Share"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                &button_look,
                                                move |_| {
                                                    model.show();
                                                },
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
                                            let set = {
                                                let model = model.clone();
                                                move |value: ::std::string::String| model.set_name(value)
                                            };
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    ui
                                                        .text_field(
                                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                                "e35",
                                                            ),
                                                            model.name(),
                                                            &::std::string::String::from("Natural width"),
                                                            set,
                                                            None,
                                                            &field_look,
                                                            window,
                                                            cx,
                                                        ),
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
                                                    "Canvas",
                                                    Some(::std::string::String::from("Natural")),
                                                    Some(200f32 as f64),
                                                ),
                                            )
                                            .flex_none()
                                            .w(px(40f64 as f32))
                                            .h(px(200f64 as f32))
                                            .rounded(px(12f64 as f32))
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
                                            let set = {
                                                let model = model.clone();
                                                move |on: bool| model.set_on(on)
                                            };
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    ui
                                                        .toggle(
                                                            &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                                "e36",
                                                            ),
                                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                                ::std::string::String::from("Natural"),
                                                            ),
                                                            model.on(),
                                                            &button_look,
                                                            set,
                                                        ),
                                                )
                                        }
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .w_full()
                                            .h(px(8.))
                                            .rounded_full()
                                            .bg(ui.color((0xFFCAC4D0, 0xFF49454F)))
                                            .child(
                                                div()
                                                    .h_full()
                                                    .rounded_full()
                                                    .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                                    .w(
                                                        ::ferrotwin::desktop::gpui::relative(
                                                            (model.ratio() as f32).clamp(0.0, 1.0),
                                                        ),
                                                    ),
                                            )
                                            .flex_none()
                                            .w(px(40f64 as f32))
                                            .h(px(6f64 as f32))
                                            .rounded(px(3f64 as f32))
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
                                        div()
                                            .child(
                                                ::std::string::String::from("Centered in what it holds"),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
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
                                ::std::string::String::from("Centered text, natural width"),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .text_center()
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
                                            .child(::std::string::String::from("As wide as its Column"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .child(
                                div()
                                    .child(::std::string::String::from("As wide"))
                                    .text_size(px(16f32))
                                    .line_height(px(22f32))
                                    .w_full(),
                            )
                            .w_full()
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .size(px(8f64 as f32))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(4f64 as f32))
                            .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(2f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("A"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("B"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .size(px(56f64 as f32))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(2f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("A"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("B"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .flex_none()
                                            .into_any_element(),
                                    );
                                children
                            })
                            .size(px(56f64 as f32))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Square"))
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .size(px(56f64 as f32))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .text_size(px(18f32))
                                .line_height(px(18f32))
                                .child("★")
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e37"),
                                )
                                .size(px(44f64 as f32))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        img(
                                ::std::path::Path::new(
                                    concat!(
                                        env!("CARGO_MANIFEST_DIR"), "/assets/", "swatch.png"
                                    ),
                                ),
                            )
                            .size(px(24f32))
                            .size(px(44f64 as f32))
                            .flex()
                            .items_center()
                            .justify_center()
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Photo",
                                    None,
                                    Some(24f32 as f64),
                                ),
                            )
                            .size(px(44f64 as f32))
                            .flex()
                            .items_center()
                            .justify_center()
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let model = model.clone();
                            ui.button(
                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                    "e38",
                                ),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Natural"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                &button_look,
                                move |_| {
                                    model.show();
                                },
                            )
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from(
                                        "The card look: what a Card is, on anything",
                                    )
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e39"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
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
                                            .child(::std::string::String::from("A Column in the look"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4f32))
                                .children({
                                    let mut children: ::std::vec::Vec<
                                        ::ferrotwin::desktop::gpui::AnyElement,
                                    > = ::std::vec::Vec::new();
                                    children
                                        .push(
                                            div()
                                                .child(::std::string::String::from("A Row in it"))
                                                .text_size(px(16f32))
                                                .line_height(px(22f32))
                                                .flex_1()
                                                .min_w_0()
                                                .into_any_element(),
                                        );
                                    children
                                        .push(
                                            div()
                                                .text_size(px(20f32))
                                                .line_height(px(20f32))
                                                .child("›")
                                                .flex_none()
                                                .into_any_element(),
                                        );
                                    children
                                })
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e40"),
                                )
                                .w_full()
                                .rounded(px(12f64 as f32))
                                .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                .border(px(1f64 as f32))
                                .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                .pt(px(16f64 as f32))
                                .pb(px(16f64 as f32))
                                .pl(px(16f64 as f32))
                                .pr(px(16f64 as f32))
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let tapped = {
                                let model = model.clone();
                                move |
                                    _: &::ferrotwin::desktop::gpui::ClickEvent,
                                    _: &mut ::ferrotwin::desktop::gpui::Window,
                                    _: &mut ::ferrotwin::desktop::gpui::App|
                                {
                                    model.show();
                                }
                            };
                            div()
                                .child(::std::string::String::from("A Text in it"))
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .id(
                                    ::ferrotwin::desktop::gpui::SharedString::new_static("e41"),
                                )
                                .w_full()
                                .rounded(px(12f64 as f32))
                                .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                .border(px(1f64 as f32))
                                .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                                .pt(px(16f64 as f32))
                                .pb(px(16f64 as f32))
                                .pl(px(16f64 as f32))
                                .pr(px(16f64 as f32))
                                .cursor_pointer()
                                .when(true, |e| e.on_click(tapped))
                        }
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .text_size(px(20f32))
                            .line_height(px(20f32))
                            .child("★")
                            .w_full()
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .relative()
                            .w_full()
                            .h(px(8f64 as f32))
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("A Flow in it"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::std::string::String::from(
                                                    "Names a fill: no edge, its `on` color",
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .text_color(ui.color((0xFFFFFFFF, 0xFFFFFFFF)))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::std::string::String::from("Names a fill and an edge"),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .text_color(ui.color((0xFFFFFFFF, 0xFFFFFFFF)))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .w_full()
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap(px(0f32))
                            .children({
                                let mut children: ::std::vec::Vec<
                                    ::ferrotwin::desktop::gpui::AnyElement,
                                > = ::std::vec::Vec::new();
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::std::string::String::from("Keeps its natural size"),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .rounded(px(12f64 as f32))
                            .bg(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .border(px(1f64 as f32))
                            .border_color(ui.color((0xFF6750A4, 0xFFD0BCFF)))
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from(
                                        "Shared attributes at a component's use",
                                    )
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static(
                                    "gallery-caption",
                                ),
                            )
                            .mt(px(8f64 as f32))
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from("Components with children")
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e42"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Panel (a component with children)",
                                    None,
                                    None,
                                ),
                            )
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Panel (a component with children)",
                                    None,
                                    None,
                                ),
                            )
                            .into_any_element(),
                    );
                for (index, word) in model.words().into_iter().enumerate() {
                    let index = index as u32;
                    children
                        .push(
                            div()
                                .child(
                                    ::ferrotwin::desktop::unsupported(
                                        "Panel (a component with children)",
                                        None,
                                        None,
                                    ),
                                )
                                .into_any_element(),
                        );
                }
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from("Rows of records")
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e43"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                if model.has_tiles() {
                    for (index, tile) in model.tiles().into_iter().enumerate() {
                        let index = index as u32;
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
                                                        ::ferrotwin::__private::ViewText::view_text(&tile.title),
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
                                                        ::ferrotwin::__private::ViewText::view_text(&tile.note),
                                                    )
                                                    .text_size(px(16f32))
                                                    .line_height(px(22f32))
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(
                                                        ::ferrotwin::__private::ViewText::view_text(
                                                            &tile.expr_tile_score,
                                                        ),
                                                    )
                                                    .text_size(px(16f32))
                                                    .line_height(px(22f32))
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(
                                                        ::ferrotwin::__private::ViewText::view_text(
                                                            &tile.expr_tile_weight,
                                                        ),
                                                    )
                                                    .text_size(px(16f32))
                                                    .line_height(px(22f32))
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        if tile.done {
                                            children
                                                .push(
                                                    div()
                                                        .text_size(px(20f32))
                                                        .line_height(px(20f32))
                                                        .child("✓")
                                                        .flex_none()
                                                        .into_any_element(),
                                                );
                                        } else {}
                                        children
                                            .push(
                                                {
                                                    let model = model.clone();
                                                    ui.button(
                                                            &::ferrotwin::desktop::gpui::SharedString::from(
                                                                format!("e44-{}", index),
                                                            ),
                                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                                ::std::string::String::from("✕"),
                                                            ),
                                                            ::ferrotwin::desktop::ButtonKind::Plain,
                                                            &button_look,
                                                            move |_| {
                                                                model.remove(index as u32);
                                                            },
                                                        )
                                                        .aria_label(
                                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                                ::std::string::String::from("Remove"),
                                                            ),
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
                                        if tile.expr_tile_score_gt_5_and_index_gt_0 {
                                            children
                                                .push(
                                                    div()
                                                        .child(::std::string::String::from("High"))
                                                        .text_size(px(16f32))
                                                        .line_height(px(22f32))
                                                        .flex_1()
                                                        .min_w_0()
                                                        .into_any_element(),
                                                );
                                        } else {}
                                        children
                                            .push(
                                                div()
                                                    .child(
                                                        ::ferrotwin::__private::ViewText::view_text(
                                                            &tile.expr_format_index_plus_1_tile_title,
                                                        ),
                                                    )
                                                    .text_size(px(16f32))
                                                    .line_height(px(22f32))
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(
                                                        ::ferrotwin::__private::ViewText::view_text(
                                                            &tile.t_gallery_row,
                                                        ),
                                                    )
                                                    .text_size(px(16f32))
                                                    .line_height(px(22f32))
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(::std::string::String::from("Done?"))
                                                    .text_size(px(16f32))
                                                    .line_height(px(22f32))
                                                    .text_color(
                                                        ui
                                                            .color(
                                                                (if tile.done {
                                                                    (0xFF4C2A85, 0xFFC4B5FD)
                                                                } else {
                                                                    (if tile.expr_tile_score_gt_5 {
                                                                        (0xFF6B6880, 0xFFA8A4BD)
                                                                    } else {
                                                                        (0xFF4C2A85, 0xFFC4B5FD)
                                                                    })
                                                                }),
                                                            ),
                                                    )
                                                    .flex_none()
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
                                    let tapped = {
                                        let model = model.clone();
                                        move |
                                            _: &::ferrotwin::desktop::gpui::ClickEvent,
                                            _: &mut ::ferrotwin::desktop::gpui::Window,
                                            _: &mut ::ferrotwin::desktop::gpui::App|
                                        {
                                            model.check(index as u32);
                                        }
                                    };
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
                                                        .text_size(px(20f32))
                                                        .line_height(px(20f32))
                                                        .child("•")
                                                        .flex_none()
                                                        .into_any_element(),
                                                );
                                            children
                                                .push(
                                                    div()
                                                        .child(
                                                            ::ferrotwin::__private::ViewText::view_text(&tile.title),
                                                        )
                                                        .text_size(px(16f32))
                                                        .line_height(px(22f32))
                                                        .flex_none()
                                                        .into_any_element(),
                                                );
                                            children
                                        })
                                        .id(
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                format!("e45-{}", index),
                                            ),
                                        )
                                        .aria_value(
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::ferrotwin::__private::ViewText::view_text(&tile.note),
                                            ),
                                        )
                                        .cursor_pointer()
                                        .when(true, |e| e.on_click(tapped))
                                }
                                    .into_any_element(),
                            );
                    }
                } else {}
                for (__index0, word) in model.words().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    children
                        .push(
                            div()
                                .child(
                                    ::ferrotwin::__private::ViewText::view_text(&word.value),
                                )
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                }
                for (__index0, word) in model.words().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    children
                        .push(
                            div()
                                .child(
                                    ::ferrotwin::__private::ViewText::view_text(
                                        &word.expr_word_len,
                                    ),
                                )
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                }
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Loading").to_uppercase())
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e46"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        {
                            let model = model.clone();
                            ui.button(
                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                    "gallery-load",
                                ),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Load"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Plain,
                                &button_look,
                                move |_| {
                                    model.load();
                                },
                            )
                        }
                            .into_any_element(),
                    );
                if model.loaded_loading() {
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
                                    &model.loaded_error(),
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                for (__index0, item) in model.loaded().into_iter().enumerate() {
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
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::__private::ViewText::view_text(
                                    &model.expr_ticks(),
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
                                ::ferrotwin::__private::ViewText::view_text(&model.r#type()),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from(
                                        "Names and literals the emitters write around",
                                    )
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e47"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                for (__index0, store_) in model.words().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    children
                        .push(
                            div()
                                .child(
                                    ::ferrotwin::__private::ViewText::view_text(&store_.value),
                                )
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                }
                for (when_, object_) in model.tiles().into_iter().enumerate() {
                    let when_ = when_ as u32;
                    if object_.done {
                        children
                            .push(
                                {
                                    let model = model.clone();
                                    ui.button(
                                        &::ferrotwin::desktop::gpui::SharedString::from(
                                            format!("e48-{}", when_),
                                        ),
                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                            ::std::string::String::from("Remove"),
                                        ),
                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                        &button_look,
                                        move |_| {
                                            model.remove(when_ as u32);
                                        },
                                    )
                                }
                                    .into_any_element(),
                            );
                    } else {}
                }
                for (__index0, word) in model.words().into_iter().enumerate() {
                    let __index0 = __index0 as u32;
                    children
                        .push(
                            div()
                                .child(
                                    ::ferrotwin::__private::ViewText::view_text(&word.value),
                                )
                                .text_size(px(16f32))
                                .line_height(px(22f32))
                                .into_any_element(),
                        );
                    if model.on() {
                        children
                            .push(
                                div()
                                    .child(::std::string::String::from("Beside it"))
                                    .text_size(px(16f32))
                                    .line_height(px(22f32))
                                    .into_any_element(),
                            );
                    } else {}
                }
                children
                    .push(
                        div()
                            .child(
                                ::std::string::String::from(
                                    "A\rcarriage return and a \u{7} bell",
                                ),
                            )
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Tighter"))
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(::std::string::String::from("Computed"))
                            .text_size(px(16f32))
                            .line_height(px(22f32))
                            .line_clamp(
                                (::ferrotwin::__private::ViewNumber::view_number(
                                    &model.expr_self_progress_plus_1(),
                                )) as usize,
                            )
                            .mt(
                                px(
                                    (::ferrotwin::__private::ViewNumber::view_number(
                                        &model.expr_ratio_times_4(),
                                    )) as f32,
                                ),
                            )
                            .mb(px(2f64 as f32))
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
                            .w_full()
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
                                            .child(::std::string::String::from("1"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("2"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("3"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("4"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("5"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("6"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("7"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("8"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("9"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("10"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("11"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("12"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("13"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("14"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(::std::string::String::from("15"))
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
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
                                ::std::string::String::from(
                                        "Fills, around a slot and under a use",
                                    )
                                    .to_uppercase(),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .font_weight(
                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                            )
                            .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                            .id(
                                ::ferrotwin::desktop::gpui::SharedString::new_static("e49"),
                            )
                            .role(::ferrotwin::desktop::gpui::Role::Heading)
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Filled (a component with children)",
                                    None,
                                    None,
                                ),
                            )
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
                                                ::ferrotwin::desktop::unsupported(
                                                    "Filled (a component with children)",
                                                    None,
                                                    None,
                                                ),
                                            )
                                            .into_any_element(),
                                    );
                                children
                            })
                            .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .into_any_element(),
                    );
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Plain (a component with children)",
                                    None,
                                    None,
                                ),
                            )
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
                                                ::ferrotwin::desktop::unsupported(
                                                    "Plain (a component with children)",
                                                    None,
                                                    None,
                                                ),
                                            )
                                            .into_any_element(),
                                    );
                                children
                            })
                            .bg(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                            .into_any_element(),
                    );
                children.push(div().into_any_element());
                children
                    .push(
                        div()
                            .child(
                                ::ferrotwin::desktop::unsupported(
                                    "Sheet (a component with children)",
                                    None,
                                    None,
                                ),
                            )
                            .into_any_element(),
                    );
                children.push(div().into_any_element());
                children.push(div().into_any_element());
                if model.on() {
                    children.push(div().into_any_element());
                } else {
                    children.push(div().into_any_element());
                }
                children
            })
            .size_full()
            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
            .pt(px(8f64 as f32))
            .pb(px(8f64 as f32))
            .pl(px(16f64 as f32))
            .pr(px(16f64 as f32))
            .into_any_element()
    })
}
