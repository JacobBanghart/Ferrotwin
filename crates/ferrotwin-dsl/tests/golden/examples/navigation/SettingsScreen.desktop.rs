/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_navigation_Settings() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl SettingsObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = SettingsModel::shared();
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
                            .child(::std::string::String::from("Preferences"))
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
                                move |on: bool| model.set_compact(on)
                            };
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    ui
                                        .toggle(
                                            &::ferrotwin::desktop::gpui::SharedString::new_static("e1"),
                                            ::ferrotwin::desktop::gpui::SharedString::from(
                                                ::std::string::String::from("Compact rows"),
                                            ),
                                            model.compact(),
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
                            let model = model.clone();
                            ui.button(
                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                    "settings-person",
                                ),
                                ::ferrotwin::desktop::gpui::SharedString::from(
                                    ::std::string::String::from("Open Grace Hopper"),
                                ),
                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                &button_look,
                                move |_| {
                                    model.open_grace();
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
                                    "Back leaves a tab's stack, then goes to Inbox (Android).",
                                ),
                            )
                            .text_size(px(12f32))
                            .line_height(px(16f32))
                            .text_color(ui.color((0xFF49454F, 0xFFCAC4D0)))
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
