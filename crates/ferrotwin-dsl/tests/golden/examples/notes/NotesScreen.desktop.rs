/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_notes_Notes() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl NotesObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = NotesModel::shared();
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
                                                img(
                                                        ::std::path::Path::new(
                                                            concat!(env!("CARGO_MANIFEST_DIR"), "/assets/", "icon.png"),
                                                        ),
                                                    )
                                                    .size(px(40f32))
                                                    .rounded(px(12f32))
                                                    .flex_none()
                                                    .into_any_element(),
                                            );
                                        children
                                            .push(
                                                div()
                                                    .child(::std::string::String::from("Notes"))
                                                    .text_size(px(28f32))
                                                    .line_height(px(34f32))
                                                    .font_weight(::ferrotwin::desktop::gpui::FontWeight::BOLD)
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
                                                                        "notes-draft",
                                                                    ),
                                                                    model.draft(),
                                                                    &::std::string::String::from("New note"),
                                                                    set,
                                                                    Some({
                                                                        let model = model.clone();
                                                                        ::std::boxed::Box::new(move || {
                                                                            model.add();
                                                                        }) as ::std::boxed::Box<dyn Fn()>
                                                                    }),
                                                                    &field_look,
                                                                    window,
                                                                    cx,
                                                                ),
                                                        )
                                                }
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
                                                            "notes-add",
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Add"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Prominent,
                                                        &button_look,
                                                        move |_| {
                                                            model.add();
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
                                        ::ferrotwin::desktop::unsupported(
                                            "Canvas",
                                            Some(::std::string::String::from("Orbit visualization")),
                                            Some(140f32 as f64),
                                        ),
                                    )
                                    .w_full()
                                    .h(px(140f64 as f32))
                                    .rounded(px(12f64 as f32))
                                    .into_any_element(),
                            );
                        children
                            .push(
                                {
                                    let set = {
                                        let model = model.clone();
                                        move |on: bool| model.set_paused(on)
                                    };
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            ui
                                                .toggle(
                                                    &::ferrotwin::desktop::gpui::SharedString::new_static("e2"),
                                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                                        ::std::string::String::from("Pause orbits"),
                                                    ),
                                                    model.paused(),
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
                                                    .child(::std::string::String::from("Focus length"))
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
                                                            &model.focus_words(),
                                                        ),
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
                                {
                                    let set = {
                                        let model = model.clone();
                                        move |value: f64| model.set_focus_minutes(value)
                                    };
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            ui
                                                .slider(
                                                    &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                        "notes-focus-length",
                                                    ),
                                                    ::ferrotwin::desktop::gpui::SharedString::from(
                                                        ::std::string::String::from("Focus length"),
                                                    ),
                                                    model.focus_minutes(),
                                                    1f64 as f64,
                                                    30f64 as f64,
                                                    Some(1f64 as f64),
                                                    ::ferrotwin::__private::ViewText::view_text(
                                                        &model.focus_words(),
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
                                                {
                                                    let model = model.clone();
                                                    ui.button(
                                                        &::ferrotwin::desktop::gpui::SharedString::new_static("e3"),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Remind in 10 s"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.remind();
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
                                                        &::ferrotwin::desktop::gpui::SharedString::new_static("e4"),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Focus"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.focus();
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
                                                        &::ferrotwin::desktop::gpui::SharedString::new_static("e5"),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Stop"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.stop_focus();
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
                                                        &::ferrotwin::desktop::gpui::SharedString::new_static("e6"),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Call"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.call();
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
                                    .gap(px(0f32))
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
                                                            "notes-notification-settings",
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Notification settings"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.notification_settings();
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
                                                            "notes-pick-number",
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Pick a number"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Plain,
                                                        &button_look,
                                                        move |_| {
                                                            model.pick_number();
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
                                                div()
                                                    .child(
                                                        ::ferrotwin::__private::ViewText::view_text(
                                                                &model.status_line(),
                                                            )
                                                            .to_uppercase(),
                                                    )
                                                    .text_size(px(12f32))
                                                    .line_height(px(16f32))
                                                    .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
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
                                                            "notes-clear",
                                                        ),
                                                        ::ferrotwin::desktop::gpui::SharedString::from(
                                                            ::std::string::String::from("Clear"),
                                                        ),
                                                        ::ferrotwin::desktop::ButtonKind::Destructive,
                                                        &button_look,
                                                        move |_| {
                                                            model.clear();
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
                        if model.alarms_off() {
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
                                                            ::std::string::String::from(
                                                                "Reminders may come late with the phone locked",
                                                            ),
                                                        )
                                                        .text_size(px(12f32))
                                                        .line_height(px(16f32))
                                                        .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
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
                                                                "notes-allow-alarms",
                                                            ),
                                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                                ::std::string::String::from("Allow"),
                                                            ),
                                                            ::ferrotwin::desktop::ButtonKind::Plain,
                                                            &button_look,
                                                            move |_| {
                                                                model.allow_alarms();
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
                        } else {}
                        if model.has_notes() {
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
                                                model.open_latest();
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
                                                                                ::std::string::String::from("Newest note").to_uppercase(),
                                                                            )
                                                                            .text_size(px(12f32))
                                                                            .line_height(px(16f32))
                                                                            .font_weight(
                                                                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                                                                            )
                                                                            .text_color(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                                                            .flex_1()
                                                                            .min_w_0()
                                                                            .into_any_element(),
                                                                    );
                                                                children
                                                                    .push(
                                                                        div()
                                                                            .text_size(px(16f32))
                                                                            .line_height(px(16f32))
                                                                            .text_color(ui.color((0xFF4C2A85, 0xFFC4B5FD)))
                                                                            .child("›")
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
                                                                ::ferrotwin::__private::ViewText::view_text(&model.latest()),
                                                            )
                                                            .text_size(px(17f32))
                                                            .line_height(px(22f32))
                                                            .font_weight(
                                                                ::ferrotwin::desktop::gpui::FontWeight::SEMIBOLD,
                                                            )
                                                            .line_clamp(1f64 as usize)
                                                            .into_any_element(),
                                                    );
                                                children
                                            })
                                            .id(
                                                ::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "notes-latest",
                                                ),
                                            )
                                            .w_full()
                                            .rounded(px(16f64 as f32))
                                            .shadow_md()
                                            .bg(ui.color((0xFFF3EEFC, 0xFF2A2140)))
                                            .border(px(1f64 as f32))
                                            .border_color(ui.color((0xFFD9CCF5, 0xFF4C3B73)))
                                            .pt(px(16f64 as f32))
                                            .pb(px(16f64 as f32))
                                            .pl(px(16f64 as f32))
                                            .pr(px(16f64 as f32))
                                            .cursor_pointer()
                                            .when(true, |e| e.on_click(tapped))
                                    }
                                        .into_any_element(),
                                );
                        } else {}
                        children
                    }),
            )
            .children({
                let mut rows: ::std::vec::Vec<::ferrotwin::desktop::gpui::AnyElement> = ::std::vec::Vec::new();
                for (index, note) in model.notes().into_iter().enumerate() {
                    let index = index as u32;
                    let row = div()
                        .id(
                            ::ferrotwin::desktop::gpui::SharedString::from(
                                format!("e7-{}", index),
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
                                            ::ferrotwin::__private::ViewText::view_text(&note.text),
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
                                            ::ferrotwin::__private::ViewText::view_text(&note.added),
                                        )
                                        .text_size(px(12f32))
                                        .line_height(px(16f32))
                                        .text_color(ui.color((0xFF6B6880, 0xFFA8A4BD)))
                                        .flex_none()
                                        .into_any_element(),
                                );
                            children
                                .push(
                                    {
                                        let model = model.clone();
                                        ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::from(
                                                    format!("e8-{}", index),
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
                                                    ::std::string::String::from("Delete note"),
                                                ),
                                            )
                                    }
                                        .flex_none()
                                        .into_any_element(),
                                );
                            children
                        });
                    let row = {
                        let model = model.clone();
                        row.cursor_pointer().on_click(move |_, _, _| model.open(index))
                    };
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
