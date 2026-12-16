//! The desktop's side of a screen: its view as GPUI elements (ferrotwin's `desktop` module),
//! compiled into the app crate beside the model when the CLI builds for the desktop
//! ([`DESKTOP`] set). It prints [`Lowered`], as swift.rs and kotlin.rs do, but as Rust: the
//! elements read the model through its own methods, in the app's process, with nothing between.
//!
//! The screen is exported by a symbol (`__ferrotwin_desktop_<crate>_<Screen>`) that the generated
//! binary declares, so a screen in a private module (`mod contacts;`) needs no path from outside.
//!
//! Not drawn yet, each a placeholder that says so: Canvas, Native, Photo, Modal, components with
//! children, and the Picker, Segmented and DatePicker inputs.

use std::path::Path;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::check::{ActionRef, Binding, BoxAlign, ButtonStyle, Chosen, Color, Control, Edges, Num, Picture, Run, Screen, Shape, Test, TextSource, TextStyle, Weight};
use crate::lower::{self, Axis, Fill, Ink, Kind, Lowered, Node, Parent};
use crate::theme::Theme;

/// The variable ferrotwin-cli sets when it builds an app for the desktop: then each `screen!` also
/// expands to its desktop view.
pub const DESKTOP: &str = "FERROTWIN_DESKTOP";

/// What a `screen!` adds for the desktop, when [`DESKTOP`] is set: its view, exported under a
/// name with `crate_name` (the library's, as the generated binary knows it).
pub fn emit(screen: &Screen, crate_dir: Option<&Path>, crate_name: &str) -> TokenStream {
    let theme = crate_dir.and_then(|dir| Theme::load(dir).ok()).unwrap_or_default();
    let lowered = lower::lower(screen);
    let mut e = Emitter { theme: &theme, lowered: &lowered, next_id: 0, rows: Vec::new() };
    let name = &screen.name;
    let model = format_ident!("{}Model", name);
    let observer = format_ident!("{}Observer", name);
    let export = format_ident!("__ferrotwin_desktop_{}_{}", crate_name, name.to_string());
    let body = if screen.tabs.is_some() {
        // A tab screen shows its tabs' screens; the window draws its bar.
        quote!(::ferrotwin::desktop::gpui::div().into_any_element())
    } else {
        let root = e.node(&lowered.root);
        quote!(#root.into_any_element())
    };
    let looks = e.looks();
    let hooks = &screen.hooks;
    let entered = hooks.on_enter.as_ref().map(|hook| quote!(model.#hook();));
    quote! {
        /// The desktop's view of this screen (ferrotwin::desktop), exported for the generated
        /// binary, which declares it by this name.
        #[doc(hidden)]
        #[allow(unused, clippy::all, non_snake_case)]
        #[unsafe(no_mangle)]
        pub fn #export() -> ::ferrotwin::desktop::Screen {
            use ::ferrotwin::desktop::gpui::prelude::*;
            use ::ferrotwin::desktop::gpui::{div, px, img};
            /// Each change the model tells, a frame.
            struct Relay;
            impl #observer for Relay {
                fn changed(&self, _names: ::std::vec::Vec<::std::string::String>) {
                    ::ferrotwin::desktop::refresh();
                }
            }
            static OBSERVED: ::std::sync::Once = ::std::sync::Once::new();
            let model = #model::shared();
            OBSERVED.call_once(|| model.observe(::std::sync::Arc::new(Relay)));
            #entered
            #looks
            ::ferrotwin::desktop::Screen::new(move |ui, window, cx| {
                let model = &model;
                #body
            })
        }
    }
}

struct Emitter<'a> {
    theme: &'a Theme,
    lowered: &'a Lowered<'a>,
    next_id: usize,
    /// The index locals of the rows the element is in, outermost first: its id names them.
    rows: Vec<syn::Ident>,
}

/// Colors a theme may lack, Material's: (light, dark).
const ACCENT: (u32, u32) = (0xFF6750A4, 0xFFD0BCFF);
const ON_ACCENT: (u32, u32) = (0xFFFFFFFF, 0xFF381E72);
const DESTRUCTIVE: (u32, u32) = (0xFFB3261E, 0xFFF2B8B5);
const BORDER: (u32, u32) = (0xFFCAC4D0, 0xFF49454F);
const SURFACE: (u32, u32) = (0xFFF3EDF7, 0xFF2B2930);
const SECONDARY: (u32, u32) = (0xFF49454F, 0xFFCAC4D0);

impl Emitter<'_> {
    /// A theme color by name (a role, or a palette color, the same in the dark), or `fallback`.
    fn named(&self, name: &str, fallback: (u32, u32)) -> (u32, u32) {
        self.theme.colors.get(name).copied().or_else(|| self.theme.palette.get(name).map(|c| (*c, *c))).unwrap_or(fallback)
    }

    /// The controls' colors, from the theme's roles.
    fn looks(&self) -> TokenStream {
        let accent = pair(self.named("primary", ACCENT));
        let on_accent = pair(self.named("on_primary", ON_ACCENT));
        let destructive = pair(self.named("error", DESTRUCTIVE));
        let border = pair(self.named("border", BORDER));
        let fill = pair(self.named("surface", SURFACE));
        quote! {
            let button_look = ::ferrotwin::desktop::ButtonLook { accent: #accent, on_accent: #on_accent, destructive: #destructive, border: #border };
            let field_look = ::ferrotwin::desktop::FieldLook { accent: #accent, border: #border, fill: #fill };
        }
    }

    /// A new element id (a SharedString): a literal, or with the rows around it, `id-<index>-<index>`.
    fn id(&mut self, style_id: Option<&TextSource>) -> TokenStream {
        let base = match style_id {
            Some(TextSource::Literal(id)) => id.clone(),
            _ => {
                self.next_id += 1;
                format!("e{}", self.next_id)
            }
        };
        if self.rows.is_empty() {
            quote!(::ferrotwin::desktop::gpui::SharedString::new_static(#base))
        } else {
            let rows = &self.rows;
            let pattern = std::iter::once(base).chain(rows.iter().map(|_| "{}".to_string())).collect::<Vec<_>>().join("-");
            quote!(::ferrotwin::desktop::gpui::SharedString::from(format!(#pattern, #(#rows),*)))
        }
    }

    fn node(&mut self, node: &Node) -> TokenStream {
        let (element, stateful) = self.kind(node);
        self.dress(node, element, stateful)
    }

    /// A list of nodes as children: each pushed, an `if`'s branch or a `for`'s rows where they are.
    fn children(&mut self, nodes: &[Node]) -> TokenStream {
        let pushes = nodes.iter().map(|n| self.push(n)).collect::<Vec<_>>();
        quote! {{
            let mut children: ::std::vec::Vec<::ferrotwin::desktop::gpui::AnyElement> = ::std::vec::Vec::new();
            #(#pushes)*
            children
        }}
    }

    fn push(&mut self, node: &Node) -> TokenStream {
        match &node.kind {
            Kind::If { test, then, otherwise } => {
                let test = self.test(test);
                let then = then.nodes.iter().map(|n| self.push(n)).collect::<Vec<_>>();
                let otherwise = otherwise.nodes.iter().map(|n| self.push(n)).collect::<Vec<_>>();
                quote!(if #test { #(#then)* } else { #(#otherwise)* })
            }
            Kind::For { field, item, index, children, .. } => {
                let item = format_ident!("{}", item);
                let index = if index == "_" { format_ident!("__index{}", self.rows.len()) } else { format_ident!("{}", index) };
                self.rows.push(index.clone());
                let pushes = children.iter().map(|n| self.push(n)).collect::<Vec<_>>();
                self.rows.pop();
                quote! {
                    for (#index, #item) in model.#field().into_iter().enumerate() {
                        let #index = #index as u32;
                        #(#pushes)*
                    }
                }
            }
            _ => {
                let element = self.node(node);
                quote!(children.push(#element.into_any_element());)
            }
        }
    }

    /// The element itself, and whether it has an id (it can take a click).
    fn kind(&mut self, node: &Node) -> (TokenStream, bool) {
        let style = &node.style;
        match &node.kind {
            Kind::Column { gap, center, children } => {
                let gap = num(gap);
                let children = self.children(children);
                let across = if *center { quote!(.items_center()) } else { quote!(.items_start()) };
                (quote!(div().flex().flex_col() #across .gap(px(#gap)).children(#children)), false)
            }
            Kind::Row { gap, center: _, top, children, .. } => {
                let gap = num(gap);
                let children = self.children(children);
                let along = if *top { quote!(.items_start()) } else { quote!(.items_center()) };
                (quote!(div().flex().flex_row() #along .gap(px(#gap)).children(#children)), false)
            }
            Kind::Flow { gap, children } => {
                let gap = num(gap);
                let children = self.children(children);
                (quote!(div().flex().flex_row().flex_wrap().gap(px(#gap)).children(#children)), false)
            }
            Kind::Box { align, children } => {
                // The first child sizes the box; the others lie over it, placed as `align` says.
                let (first, rest) = children.split_first().map_or((None, &[][..]), |(f, r)| (Some(f), r));
                let first = first.map(|n| self.node(n)).map(|first| quote!(.child(#first)));
                let place = match align {
                    BoxAlign::Center => quote!(.items_center().justify_center()),
                    BoxAlign::TopStart => quote!(.items_start().justify_start()),
                    BoxAlign::TopEnd => quote!(.items_start().justify_end()),
                    BoxAlign::BottomStart => quote!(.items_end().justify_start()),
                    BoxAlign::BottomEnd => quote!(.items_end().justify_end()),
                };
                let over = rest.iter().map(|n| self.node(n)).collect::<Vec<_>>();
                (quote!(div().relative() #first #(.child(div().absolute().inset_0().flex() #place .child(#over)))*), false)
            }
            Kind::Scroll { gap, center, children, .. } => {
                let gap = num(gap);
                let id = self.id(style.id.as_ref());
                let children = self.children(children);
                let across = if *center { quote!(.items_center()) } else { quote!(.items_start()) };
                (quote!(div().id(#id).overflow_y_scroll().flex().flex_col() #across .gap(px(#gap)).children(#children)), true)
            }
            Kind::List { field, item, index, header, header_gap, on_select, children, .. } => {
                let id = self.id(style.id.as_ref());
                let header_gap = num(header_gap);
                let header = (!header.is_empty()).then(|| {
                    let header = self.children(header);
                    let below = lower::HEADER_BELOW as f32;
                    quote!(.child(div().flex().flex_col().items_start().w_full().gap(px(#header_gap)).mb(px(#below)).children(#header)))
                });
                let item = format_ident!("{}", item);
                let index = if index == "_" { format_ident!("__index{}", self.rows.len()) } else { format_ident!("{}", index) };
                self.rows.push(index.clone());
                let row_id = self.id(None);
                let cells = self.children(children);
                self.rows.pop();
                let select = on_select.as_ref().map(|action| {
                    quote! {
                        let row = {
                            let model = model.clone();
                            row.cursor_pointer().on_click(move |_, _, _| model.#action(#index))
                        };
                    }
                });
                let (gap, padding) = (lower::ROW_GAP as f32, lower::ROW_PADDING as f32);
                let rows = quote! {{
                    let mut rows: ::std::vec::Vec<::ferrotwin::desktop::gpui::AnyElement> = ::std::vec::Vec::new();
                    for (#index, #item) in model.#field().into_iter().enumerate() {
                        let #index = #index as u32;
                        let row = div().id(#row_id).flex().flex_row().items_center().w_full().gap(px(#gap)).py(px(#padding)).children(#cells);
                        #select
                        rows.push(row.into_any_element());
                    }
                    rows
                }};
                (quote!(div().id(#id).overflow_y_scroll().flex().flex_col() #header .children(#rows)), true)
            }
            Kind::Text { source, style: text_style, ink, options, runs } => {
                let words = if runs.is_empty() { self.words(source) } else { self.runs(runs) };
                let words = if options.upper { quote!(#words.to_uppercase()) } else { words };
                let mut out = quote!(div().child(#words));
                out.extend(self.text_style(text_style, options.weight.as_ref()));
                out.extend(match ink {
                    Ink::Named(color) => {
                        let color = self.color(color);
                        quote!(.text_color(ui.color(#color)))
                    }
                    Ink::Secondary => {
                        let color = pair(self.named("text_secondary", SECONDARY));
                        quote!(.text_color(ui.color(#color)))
                    }
                    Ink::Platform => quote!(),
                });
                if let Some(lines) = &options.lines {
                    let lines = self.number(lines);
                    out.extend(quote!(.line_clamp(#lines as usize)));
                }
                if options.center {
                    out.extend(quote!(.text_center()));
                }
                if options.italic {
                    out.extend(quote!(.italic()));
                }
                if options.strike {
                    out.extend(quote!(.line_through()));
                }
                (out, false)
            }
            Kind::Button { title, action, style: button_style, label } => {
                let id = self.id(style.id.as_ref());
                let title = self.words(title);
                let kind = match button_style {
                    ButtonStyle::Prominent => quote!(Prominent),
                    ButtonStyle::Plain => quote!(Plain),
                    ButtonStyle::Destructive => quote!(Destructive),
                };
                let call = self.action(action);
                let label = label.as_ref().map(|label| {
                    let label = self.words(label);
                    quote!(.aria_label(::ferrotwin::desktop::gpui::SharedString::from(#label)))
                });
                (
                    quote! {{
                        let model = model.clone();
                        ui.button(&#id, ::ferrotwin::desktop::gpui::SharedString::from(#title), ::ferrotwin::desktop::ButtonKind::#kind, &button_look, move |_| { #call; }) #label
                    }},
                    true,
                )
            }
            Kind::TextField { field, placeholder, on_submit, look: _ } => {
                let id = self.id(style.id.as_ref());
                let placeholder = self.words(placeholder);
                let setter = format_ident!("set_{}", field);
                let submit = match on_submit {
                    Some(action) => {
                        let call = self.action(action);
                        quote!(Some({ let model = model.clone(); ::std::boxed::Box::new(move || { #call; }) as ::std::boxed::Box<dyn Fn()> }))
                    }
                    None => quote!(None),
                };
                (
                    quote! {{
                        let set = { let model = model.clone(); move |value: ::std::string::String| model.#setter(value) };
                        div().flex().flex_col().child(ui.text_field(&#id, model.#field(), &#placeholder, set, #submit, &field_look, window, cx))
                    }},
                    false,
                )
            }
            Kind::Toggle { title, field } => {
                let id = self.id(style.id.as_ref());
                let title = self.words(title);
                let setter = format_ident!("set_{}", field);
                (
                    quote! {{
                        let set = { let model = model.clone(); move |on: bool| model.#setter(on) };
                        div().flex().flex_col().child(ui.toggle(&#id, ::ferrotwin::desktop::gpui::SharedString::from(#title), model.#field(), &button_look, set))
                    }},
                    false,
                )
            }
            Kind::Input(input) => match &input.control {
                Control::Slider { min, max, step, value } => {
                    let id = self.id(style.id.as_ref());
                    let label = self.words(&input.label);
                    let (min, max) = (self.number(min), self.number(max));
                    let step = match step {
                        Some(step) => {
                            let step = self.number(step);
                            quote!(Some(#step as f64))
                        }
                        None => quote!(None),
                    };
                    let words = self.words(value);
                    let field = &input.field;
                    let setter = format_ident!("set_{}", field);
                    (
                        quote! {{
                            let set = { let model = model.clone(); move |value: f64| model.#setter(value) };
                            div().flex().flex_col().child(ui.slider(&#id, ::ferrotwin::desktop::gpui::SharedString::from(#label), model.#field(), #min as f64, #max as f64, #step, #words, &button_look, set))
                        }},
                        false,
                    )
                }
                Control::Picker(_) => (unsupported("Picker", None, None), false),
                Control::Segmented(_) => (unsupported("Segmented", None, None), false),
                Control::DatePicker(_) => (unsupported("DatePicker", None, None), false),
            },
            Kind::Progress { value, color, track } => {
                let color = self.color(color);
                let track = match track {
                    Some(track) => self.color(track),
                    None => {
                        pair(self.named("border", BORDER))
                    }
                };
                (
                    quote!(div().w_full().h(px(8.)).rounded_full().bg(ui.color(#track)).child(div().h_full().rounded_full().bg(ui.color(#color)).w(::ferrotwin::desktop::gpui::relative((model.#value() as f32).clamp(0.0, 1.0))))),
                    false,
                )
            }
            Kind::Image { source: Picture::Asset(asset), label, size, shape } => {
                let size = num(size);
                let file = &asset.file;
                let corner = match shape {
                    Shape::Square => quote!(),
                    Shape::Rounded => {
                        let r = lower::ROUNDED as f32;
                        quote!(.rounded(px(#r)))
                    }
                    Shape::Circle => quote!(.rounded_full()),
                };
                let _ = label;
                (quote!(img(::std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/", #file))).size(px(#size)) #corner), false)
            }
            Kind::Image { source: Picture::Url { .. }, size, .. } => {
                let size = num(size);
                (unsupported("Image from the web", None, Some(size)), false)
            }
            Kind::Icon { symbol, size, color, .. } => {
                let glyph = match symbol.fixed() {
                    Some(symbol) => glyph(&symbol.name),
                    None => "•",
                };
                let size = num(size);
                let color = color.as_ref().map(|color| {
                    let color = self.color(color);
                    quote!(.text_color(ui.color(#color)))
                });
                (quote!(div().text_size(px(#size)).line_height(px(#size)) #color .child(#glyph)), false)
            }
            Kind::Spacer => (quote!(div()), false),
            Kind::Gap { size, axis } => {
                let size = num(size);
                match axis {
                    Axis::Horizontal => (quote!(div().w(px(#size)).flex_none()), false),
                    Axis::Vertical => (quote!(div().h(px(#size)).flex_none()), false),
                }
            }
            Kind::Divider { color, thickness, axis } => {
                let color = match color {
                    Some(color) => self.color(color),
                    None => {
                        pair(self.named("border", BORDER))
                    }
                };
                let thickness = num(thickness);
                match axis {
                    Axis::Horizontal => (quote!(div().w(px(#thickness)).h_full().bg(ui.color(#color))), false),
                    Axis::Vertical => (quote!(div().h(px(#thickness)).w_full().bg(ui.color(#color))), false),
                }
            }
            Kind::Canvas { label, .. } => {
                let height = style.height.as_ref().and_then(|h| h.fixed().copied()).unwrap_or(120.0);
                (unsupported("Canvas", Some(label.clone()), Some(height as f32)), false)
            }
            Kind::Native { name, .. } => (unsupported(&format!("Native(\"{name}\")"), None, None), false),
            Kind::Photo { size, .. } => {
                let size = num(size);
                (unsupported("Photo", None, Some(size)), false)
            }
            Kind::Modal { .. } => (quote!(div()), false),
            Kind::Use { function, .. } => {
                let component = self.lowered.functions.get(*function).map_or("component".to_string(), |f| f.component.clone());
                (unsupported(&format!("{component} (a component with children)"), None, None), false)
            }
            Kind::Slot(_) => (quote!(div()), false),
            // Pushed where they are by [`Self::push`]: here only as a root.
            Kind::If { .. } | Kind::For { .. } => {
                let pushes = self.push(node);
                (quote!(div().flex().flex_col().children({ let mut children: ::std::vec::Vec<::ferrotwin::desktop::gpui::AnyElement> = ::std::vec::Vec::new(); #pushes children })), false)
            }
        }
    }

    /// The box model on an element (decision D9a): where it sits (`fill`), then from the outside in.
    fn dress(&mut self, node: &Node, element: TokenStream, stateful: bool) -> TokenStream {
        let style = &node.style;
        let mut out = element;
        // A tap, a label or a value needs an id.
        let interactive = style.action.is_some() || style.label.is_some() || style.value.is_some() || style.heading;
        if interactive && !stateful {
            let id = self.id(style.id.as_ref());
            out = quote!(#out.id(#id));
        }
        out.extend(match (node.fill, node.parent) {
            (Fill::Natural, Parent::Row) => quote!(.flex_none()),
            (Fill::Natural, _) => quote!(),
            (Fill::Width, _) => quote!(.w_full()),
            (Fill::Share, Parent::Row) => quote!(.flex_1().min_w_0()),
            (Fill::Share, _) => quote!(.flex_1().min_h_0()),
            (Fill::Rest, _) => quote!(.flex_1().min_h_0().w_full()),
            (Fill::All, _) => quote!(.size_full()),
        });
        // A Spacer takes what's free.
        if matches!(node.kind, Kind::Spacer) {
            out.extend(quote!(.flex_1()));
        }
        out.extend(self.edges(&style.margin, "m"));
        if let Some(frame) = &style.frame {
            let frame = self.number(frame);
            out.extend(quote!(.size(px(#frame as f32)).flex().items_center().justify_center()));
        }
        if let Some(width) = &style.width {
            let width = self.number(width);
            out.extend(quote!(.w(px(#width as f32))));
        }
        if let Some(height) = &style.height {
            let height = self.number(height);
            out.extend(quote!(.h(px(#height as f32))));
        }
        if let Some(width) = &style.min_width {
            let width = self.number(width);
            out.extend(quote!(.min_w(px(#width as f32))));
        }
        if let Some(height) = &style.min_height {
            let height = self.number(height);
            out.extend(quote!(.min_h(px(#height as f32))));
        }
        if let Some(radius) = &style.radius {
            let radius = self.number(radius);
            out.extend(quote!(.rounded(px(#radius as f32))));
        }
        if let Some(shadow) = &style.shadow
            && shadow.fixed().is_none_or(|s| *s > 0.0)
        {
            out.extend(quote!(.shadow_md()));
        }
        if let Some(background) = &style.background {
            let background = self.color(background);
            out.extend(quote!(.bg(ui.color(#background))));
        }
        if let Some(edge) = &style.edge {
            let color = self.color(&edge.color);
            let width = self.number(&edge.width);
            out.extend(quote!(.border(px(#width as f32)).border_color(ui.color(#color))));
            if edge.dashed {
                out.extend(quote!(.border_dashed()));
            }
        }
        out.extend(self.edges(&style.padding, "p"));
        if let Some(opacity) = &style.opacity {
            let opacity = self.number(opacity);
            out.extend(quote!(.opacity(#opacity as f32)));
        }
        if let Some(dimmed) = &style.dimmed {
            out.extend(quote!(.when(model.#dimmed(), |e| e.opacity(0.5))));
        }
        if let Some(label) = &style.label {
            let label = self.words(label);
            out.extend(quote!(.aria_label(::ferrotwin::desktop::gpui::SharedString::from(#label))));
        }
        if let Some(value) = &style.value {
            let value = self.words(value);
            out.extend(quote!(.aria_value(::ferrotwin::desktop::gpui::SharedString::from(#value))));
        }
        if style.heading {
            out.extend(quote!(.role(::ferrotwin::desktop::gpui::Role::Heading)));
        }
        if let Some(action) = &style.action {
            let call = self.action(action);
            let enabled = style.enabled.as_ref().map_or(quote!(true), |enabled| quote!(model.#enabled()));
            out = quote! {{
                let tapped = { let model = model.clone(); move |_: &::ferrotwin::desktop::gpui::ClickEvent, _: &mut ::ferrotwin::desktop::gpui::Window, _: &mut ::ferrotwin::desktop::gpui::App| { #call; } };
                #out.cursor_pointer().when(#enabled, |e| e.on_click(tapped))
            }};
        }
        if let Some(enabled) = &style.enabled {
            out = quote!(#out.when(!model.#enabled(), |e| e.opacity(0.5)));
        }
        out
    }

    /// `margin*` (`m`) or `padding*` (`p`), each side written.
    fn edges(&self, edges: &Edges, which: &str) -> TokenStream {
        let mut out = TokenStream::new();
        for (side, value) in [("t", &edges.top), ("b", &edges.bottom), ("l", &edges.start), ("r", &edges.end)] {
            if let Some(value) = value {
                if value.fixed() == Some(&0.0) {
                    continue;
                }
                let method = format_ident!("{which}{side}");
                let value = self.number(value);
                out.extend(quote!(.#method(px(#value as f32))));
            }
        }
        out
    }

    fn text_style(&self, style: &TextStyle, weight: Option<&Chosen<Weight>>) -> TokenStream {
        let (size, line, base) = match style {
            TextStyle::Title => (28.0, Some(34.0), Some(Weight::Bold)),
            TextStyle::Headline => (17.0, Some(22.0), Some(Weight::Semibold)),
            TextStyle::Body => (16.0, Some(22.0), None),
            TextStyle::Caption => (12.0, Some(16.0), None),
            TextStyle::Token(name) => match self.theme.text.get(name) {
                Some(token) => (token.size, token.line, token.weight),
                None => (16.0, None, None),
            },
        };
        let (size, line) = (size as f32, line.map(|l| l as f32));
        let mut out = quote!(.text_size(px(#size)));
        if let Some(line) = line {
            out.extend(quote!(.line_height(px(#line))));
        }
        let weight = weight.and_then(|w| w.fixed().cloned()).or(base);
        if let Some(weight) = weight {
            let weight = match weight {
                Weight::Regular => quote!(NORMAL),
                Weight::Medium => quote!(MEDIUM),
                Weight::Semibold => quote!(SEMIBOLD),
                Weight::Bold => quote!(BOLD),
            };
            out.extend(quote!(.font_weight(::ferrotwin::desktop::gpui::FontWeight::#weight)));
        }
        out
    }

    /// A Text's runs, as one String (each run's own look is the platforms' for now).
    fn runs(&self, runs: &[Run]) -> TokenStream {
        let parts = runs.iter().map(|run| self.run(run)).collect::<Vec<_>>();
        quote!({ let mut words = ::std::string::String::new(); #(#parts)* words })
    }

    fn run(&self, run: &Run) -> TokenStream {
        match run {
            Run::Span { source, .. } => {
                let words = self.words(source);
                quote!(words.push_str(&#words);)
            }
            Run::If { test, then, otherwise } => {
                let test = self.test(test);
                let then = then.iter().map(|r| self.run(r)).collect::<Vec<_>>();
                let otherwise = otherwise.iter().map(|r| self.run(r)).collect::<Vec<_>>();
                quote!(if #test { #(#then)* } else { #(#otherwise)* })
            }
            Run::For { field, item, index, runs } => {
                let item = row_local(item);
                let index = index.as_ref().map_or_else(|| format_ident!("_"), row_local);
                let inner = runs.iter().map(|r| self.run(r)).collect::<Vec<_>>();
                quote!(for (#index, #item) in model.#field().into_iter().enumerate() { #(#inner)* })
            }
        }
    }

    /// Words, as a String.
    fn words(&self, source: &TextSource) -> TokenStream {
        match source {
            TextSource::Literal(text) => quote!(::std::string::String::from(#text)),
            TextSource::Translated(key) => quote!(::ferrotwin::i18n::translate(::std::string::String::from(#key))),
            TextSource::Bound(binding) => {
                let value = binding_value(binding);
                quote!(::ferrotwin::__private::ViewText::view_text(&#value))
            }
        }
    }

    fn action(&self, action: &ActionRef) -> TokenStream {
        match action {
            ActionRef::Plain(name) => quote!(model.#name()),
            ActionRef::WithIndex(name, index) => {
                let index = row_local(index);
                quote!(model.#name(#index as u32))
            }
        }
    }

    fn test(&self, test: &Test) -> TokenStream {
        let condition = &test.condition;
        let value = match &test.field {
            Some(field) => {
                let row = row_local(condition);
                quote!(#row.#field)
            }
            None => quote!(model.#condition()),
        };
        if test.negated { quote!(!#value) } else { value }
    }

    /// A number attribute, as an f64 expression.
    fn number(&self, n: &Num) -> TokenStream {
        match n {
            Chosen::Fixed(value) => quote!(#value),
            Chosen::If(test, then, otherwise) => {
                let (test, then, otherwise) = (self.test(test), self.number(then), self.number(otherwise));
                quote!((if #test { #then } else { #otherwise }))
            }
            Chosen::Bound(getter) => quote!((::ferrotwin::__private::ViewNumber::view_number(&model.#getter()))),
        }
    }

    /// A color attribute, as a `(light, dark)` expression.
    fn color(&self, color: &Color) -> TokenStream {
        match color {
            Chosen::Fixed(name) => {
                pair(self.named(name, ACCENT))
            }
            Chosen::If(test, then, otherwise) => {
                let (test, then, otherwise) = (self.test(test), self.color(then), self.color(otherwise));
                quote!((if #test { #then } else { #otherwise }))
            }
            Chosen::Bound(_) => {
                pair(ACCENT)
            }
        }
    }
}

/// A `(light, dark)` color as ARGB hex.
fn pair((light, dark): (u32, u32)) -> TokenStream {
    let hex = |c: u32| syn::LitInt::new(&format!("0x{c:08X}"), proc_macro2::Span::call_site());
    let (light, dark) = (hex(light), hex(dark));
    quote!((#light, #dark))
}

/// A row's local as the lowered tree names it ([`crate::text::local`]: `store` is `store_`), so
/// a row's item and what reads it agree.
fn row_local(name: &syn::Ident) -> syn::Ident {
    format_ident!("{}", crate::text::local(name))
}

/// What a binding reads: the model's method, or the row's item or its field.
fn binding_value(binding: &Binding) -> TokenStream {
    match binding {
        Binding::Field(name, _) | Binding::Getter(name, _) => quote!(model.#name()),
        Binding::Item(item) => {
            let item = row_local(item);
            quote!(#item)
        }
        Binding::ItemField(item, field, _) => {
            let item = row_local(item);
            quote!(#item.#field)
        }
    }
}

/// A fixed number as an f32 literal.
fn num(n: &Num) -> f32 {
    n.fixed().copied().unwrap_or(0.0) as f32
}

fn unsupported(what: &str, label: Option<String>, height: Option<f32>) -> TokenStream {
    let label = match label {
        Some(label) => quote!(Some(::std::string::String::from(#label))),
        None => quote!(None),
    };
    let height = match height {
        Some(h) => quote!(Some(#h as f64)),
        None => quote!(None),
    };
    quote!(div().child(::ferrotwin::desktop::unsupported(#what, #label, #height)))
}

/// An SF Symbol's name as a character the desktop's fonts have, for the symbols apps use most.
fn glyph(name: &str) -> &'static str {
    match name {
        "chevron.right" => "›",
        "chevron.left" => "‹",
        "chevron.down" => "⌄",
        "chevron.up" => "⌃",
        "plus" => "+",
        "xmark" => "✕",
        "checkmark" => "✓",
        "trash" => "🗑",
        "star" | "star.fill" => "★",
        "heart" | "heart.fill" => "♥",
        "magnifyingglass" => "⌕",
        "gearshape" | "gear" => "⚙",
        "phone" | "phone.fill" => "✆",
        "envelope" | "envelope.fill" => "✉",
        "person" | "person.fill" | "person.crop.circle" => "👤",
        "bell" | "bell.fill" => "🔔",
        "clock" | "clock.fill" => "🕒",
        "info.circle" => "ⓘ",
        "exclamationmark.triangle" | "exclamationmark.triangle.fill" => "⚠",
        _ => "•",
    }
}
