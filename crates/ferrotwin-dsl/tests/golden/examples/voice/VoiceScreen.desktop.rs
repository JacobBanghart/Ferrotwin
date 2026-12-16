/// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
/// binary, which declares it by this name.
#[doc(hidden)]
#[allow(unused, clippy::all, non_snake_case)]
#[unsafe(no_mangle)]
pub fn __ferrotwin_desktop_voice_Voice() -> ::ferrotwin::desktop::Screen {
    use ::ferrotwin::desktop::gpui::prelude::*;
    use ::ferrotwin::desktop::gpui::{div, px, img};
    /// Each change the model tells, a frame.
    struct Relay;
    impl VoiceObserver for Relay {
        fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
            ::ferrotwin::desktop::refresh();
        }
    }
    static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
    let model = VoiceModel::shared();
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
                                            .child(::std::string::String::from("Voice"))
                                            .text_size(px(28f32))
                                            .line_height(px(34f32))
                                            .font_weight(::ferrotwin::desktop::gpui::FontWeight::BOLD)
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
                                                                    "voice-allow-mic",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Allow mic"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                                &button_look,
                                                                move |_| {
                                                                    model.allow_mic();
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
                                                                    "voice-record",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Record 2 s"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                                &button_look,
                                                                move |_| {
                                                                    model.record();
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
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "voice-listen",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Listen in the background"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                &button_look,
                                                move |_| {
                                                    model.listen();
                                                },
                                            )
                                        }
                                            .into_any_element(),
                                    );
                                children
                                    .push(
                                        div()
                                            .child(
                                                ::ferrotwin::__private::ViewText::view_text(&model.mic()),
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
                                                    "voice-transcribe",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Transcribe phrase.wav"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                &button_look,
                                                move |_| {
                                                    model.transcribe();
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
                                                    &model.transcript(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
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
                                                                    "voice-speak",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Speak"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                                &button_look,
                                                                move |_| {
                                                                    model.speak();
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
                                                                    "voice-speak-stop",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Speak, stop"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                                &button_look,
                                                                move |_| {
                                                                    model.speak_and_stop();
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
                                                        {
                                                            let model = model.clone();
                                                            ui.button(
                                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                                    "voice-synthesize",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Phrase to file"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                                &button_look,
                                                                move |_| {
                                                                    model.synthesize();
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
                                                                    "voice-tones",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Tones"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                                &button_look,
                                                                move |_| {
                                                                    model.tones();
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
                                                ::ferrotwin::__private::ViewText::view_text(&model.speech()),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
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
                                                                    "voice-install-v1",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Install v1"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                                &button_look,
                                                                move |_| {
                                                                    model.install_v1();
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
                                                                    "voice-install-v2",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Install v2"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                                &button_look,
                                                                move |_| {
                                                                    model.install_v2();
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
                                        {
                                            let model = model.clone();
                                            ui.button(
                                                &::ferrotwin::desktop::gpui::SharedString::new_static(
                                                    "voice-update-self",
                                                ),
                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                    ::std::string::String::from("Update this app"),
                                                ),
                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                &button_look,
                                                move |_| {
                                                    model.update_self();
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
                                                    &model.install(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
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
                                                                    "voice-allow-sms",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Allow SMS"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                                &button_look,
                                                                move |_| {
                                                                    model.allow_sms();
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
                                                                    "voice-send-sms",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Text myself"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                                &button_look,
                                                                move |_| {
                                                                    model.send_sms();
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
                                                ::ferrotwin::__private::ViewText::view_text(&model.sms()),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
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
                                                                    "voice-allow-contacts",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Allow contacts"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Plain,
                                                                &button_look,
                                                                move |_| {
                                                                    model.allow_contacts();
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
                                                                    "voice-find-ada",
                                                                ),
                                                                ::ferrotwin::desktop::gpui::SharedString::from(
                                                                    ::std::string::String::from("Find Ada"),
                                                                ),
                                                                ::ferrotwin::desktop::ButtonKind::Prominent,
                                                                &button_look,
                                                                move |_| {
                                                                    model.find_ada();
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
                                                ::ferrotwin::__private::ViewText::view_text(
                                                    &model.contacts(),
                                                ),
                                            )
                                            .text_size(px(16f32))
                                            .line_height(px(22f32))
                                            .into_any_element(),
                                    );
                                children
                            })
                            .pt(px(16f64 as f32))
                            .pb(px(16f64 as f32))
                            .pl(px(16f64 as f32))
                            .pr(px(16f64 as f32))
                            .into_any_element(),
                    );
                children
            })
            .size_full()
            .into_any_element()
    })
}
