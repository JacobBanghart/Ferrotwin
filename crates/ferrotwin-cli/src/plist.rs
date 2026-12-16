//! A capability's Info.plist fragment (its `ios/Info.plist`), merged into the partial Info.plist
//! the CLI writes for the app, the way Gradle merges a library's AndroidManifest.xml: keys the
//! capabilities and the app both give are merged (arrays gain the entries they lack, once each;
//! dictionaries merge key by key), and one key with two different values is an error naming both.
//! A string's `$(ferrotwin:<key>)` takes the value from the capability's ferrotwin.toml section;
//! an array's string with `$(ferrotwin-each:<key>)` is one entry per item of a list there.

use std::collections::HashMap;

use crate::util::xml;

/// A plist value. Numbers, dates and data keep their text: they're compared and written back as
/// given.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    String(String),
    Bool(bool),
    Integer(String),
    Real(String),
    Date(String),
    Data(String),
    Array(Vec<Value>),
    Dict(Dict),
}

/// A dictionary, in the order its keys came.
pub type Dict = Vec<(String, Value)>;

/// The top-level dictionary of a plist document.
pub fn parse(text: &str) -> Result<Dict, String> {
    // Apple's plist DOCTYPE heads every Info.plist Xcode writes.
    let options = roxmltree::ParsingOptions { allow_dtd: true, ..roxmltree::ParsingOptions::default() };
    let document = roxmltree::Document::parse_with_options(text, options).map_err(|e| e.to_string())?;
    let root = document.root_element();
    if root.tag_name().name() != "plist" {
        return Err(format!("the root element is <{}>, not <plist>", root.tag_name().name()));
    }
    let mut elements = root.children().filter(roxmltree::Node::is_element);
    match (elements.next(), elements.next()) {
        (Some(top), None) => match value(top)? {
            Value::Dict(dict) => Ok(dict),
            _ => Err("<plist> holds something other than a <dict>".into()),
        },
        _ => Err("<plist> holds one <dict>".into()),
    }
}

fn value(node: roxmltree::Node) -> Result<Value, String> {
    let name = node.tag_name().name();
    // A value's text, all of it (comments between are dropped); an element inside is an error.
    let text = || -> Result<String, String> {
        if let Some(child) = node.children().find(roxmltree::Node::is_element) {
            return Err(format!("<{}> inside <{name}>", child.tag_name().name()));
        }
        Ok(node.children().filter(roxmltree::Node::is_text).filter_map(|t| t.text()).collect())
    };
    // An array, a dictionary or a boolean holds elements only.
    let elements = || -> Result<Vec<roxmltree::Node>, String> {
        if let Some(stray) = node.children().filter(roxmltree::Node::is_text).find(|t| !t.text().unwrap_or_default().trim().is_empty()) {
            return Err(format!("text `{}` inside <{name}>", stray.text().unwrap_or_default().trim()));
        }
        Ok(node.children().filter(roxmltree::Node::is_element).collect())
    };
    Ok(match name {
        "string" => Value::String(text()?),
        "true" | "false" => {
            if let Some(child) = elements()?.first() {
                return Err(format!("<{}> inside <{name}>", child.tag_name().name()));
            }
            Value::Bool(name == "true")
        }
        "integer" => Value::Integer(text()?.trim().to_string()),
        "real" => Value::Real(text()?.trim().to_string()),
        "date" => Value::Date(text()?.trim().to_string()),
        "data" => Value::Data(text()?.split_whitespace().collect()),
        "array" => Value::Array(elements()?.into_iter().map(value).collect::<Result<_, _>>()?),
        "dict" => {
            let mut dict = Dict::new();
            let mut children = elements()?.into_iter();
            while let Some(key) = children.next() {
                if key.tag_name().name() != "key" {
                    return Err(format!("<{}> in a <dict> where a <key> goes", key.tag_name().name()));
                }
                let name = key.text().unwrap_or_default().to_string();
                let item = children.next().ok_or_else(|| format!("<key>{name}</key> has no value"))?;
                if dict.iter().any(|(k, _)| *k == name) {
                    return Err(format!("<key>{name}</key> twice in one <dict>"));
                }
                dict.push((name, value(item)?));
            }
            Value::Dict(dict)
        }
        other => return Err(format!("<{other}> isn't a plist value")),
    })
}

const ONE: &str = "$(ferrotwin:";
const EACH: &str = "$(ferrotwin-each:";

/// Where substituted values come from: a setting's text, or (`$(ferrotwin-each:…)`) its items.
pub trait Settings {
    fn one(&mut self, key: &str) -> Result<String, String>;
    fn each(&mut self, key: &str) -> Result<Vec<String>, String>;
}

/// Replaces each `$(ferrotwin:<key>)` in the values' strings with the setting, and expands each
/// string of an array with `$(ferrotwin-each:<key>)` into one string per item of the setting.
/// Keys aren't substituted. Xcode's own `$(…)` build settings are left for Xcode.
pub fn substitute(dict: &mut Dict, settings: &mut impl Settings) -> Result<(), String> {
    dict.iter_mut().try_for_each(|(_, value)| substitute_value(value, settings))
}

fn substitute_value(value: &mut Value, settings: &mut impl Settings) -> Result<(), String> {
    match value {
        Value::String(s) => *s = substitute_str(s, settings)?,
        Value::Dict(dict) => substitute(dict, settings)?,
        Value::Array(items) => {
            let mut expanded = Vec::new();
            for mut item in std::mem::take(items) {
                match &item {
                    Value::String(s) if s.contains(EACH) => {
                        let start = s.find(EACH).unwrap();
                        let after = &s[start + EACH.len()..];
                        let end = after.find(')').ok_or_else(|| format!("`{s}`: `{EACH}` without its `)`"))?;
                        let (before, key, rest) = (&s[..start], &after[..end], &after[end + 1..]);
                        if rest.contains(EACH) {
                            return Err(format!("`{s}`: one `{EACH}…)` in a string"));
                        }
                        // Around the items, not in them: an item is text, as a `$(ferrotwin:…)` value is.
                        let (before, rest) = (substitute_str(before, settings)?, substitute_str(rest, settings)?);
                        for each in settings.each(key)? {
                            expanded.push(Value::String(format!("{before}{each}{rest}")));
                        }
                    }
                    _ => {
                        substitute_value(&mut item, settings)?;
                        expanded.push(item);
                    }
                }
            }
            *items = expanded;
        }
        _ => {}
    }
    Ok(())
}

fn substitute_str(text: &str, settings: &mut impl Settings) -> Result<String, String> {
    if text.contains(EACH) {
        return Err(format!("`{text}`: `{EACH}…)` goes in a <string> of an <array>, one entry per item"));
    }
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(ONE) {
        out.push_str(&rest[..start]);
        let after = &rest[start + ONE.len()..];
        let end = after.find(')').ok_or_else(|| format!("`{text}`: `{ONE}` without its `)`"))?;
        out.push_str(&settings.one(&after[..end])?);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Who gave what so far: the source that first set each key, by its path from the top. A merge
/// records the keys it adds, and a conflict names the source of the nearest key above.
#[derive(Default)]
pub struct Sources(HashMap<Vec<String>, String>);

impl Sources {
    /// Every key in `dict`, at any depth, as given by `source`.
    pub fn record(&mut self, dict: &Dict, source: &str) {
        for (key, value) in dict {
            self.record_at(&mut vec![key.clone()], value, source);
        }
    }

    /// The key at `path`, and every key inside its value, as given by `source`.
    fn record_at(&mut self, path: &mut Vec<String>, value: &Value, source: &str) {
        self.0.entry(path.clone()).or_insert_with(|| source.to_string());
        if let Value::Dict(dict) = value {
            for (key, value) in dict {
                path.push(key.clone());
                self.record_at(path, value, source);
                path.pop();
            }
        }
    }

    fn of(&self, path: &[String]) -> &str {
        (1..=path.len()).rev().find_map(|n| self.0.get(&path[..n])).map_or("?", String::as_str)
    }
}

/// Merges `from`, given by `source`, into `into`; `sources` says who gave what in `into`.
pub fn merge(into: &mut Dict, from: Dict, source: &str, sources: &mut Sources) -> Result<(), String> {
    merge_at(into, from, &mut Vec::new(), source, sources)
}

fn merge_at(into: &mut Dict, from: Dict, path: &mut Vec<String>, source: &str, sources: &mut Sources) -> Result<(), String> {
    for (key, value) in from {
        path.push(key.clone());
        match into.iter_mut().find(|(k, _)| *k == key) {
            None => {
                let value = deduped(value);
                sources.record_at(path, &value, source);
                into.push((key, value));
            }
            Some((_, existing)) => match (existing, value) {
                (Value::Dict(dict), Value::Dict(more)) => merge_at(dict, more, path, source, sources)?,
                (Value::Array(items), Value::Array(more)) => {
                    for item in more.into_iter().map(deduped) {
                        if !items.contains(&item) {
                            items.push(item);
                        }
                    }
                }
                (existing, value) if *existing == value => {}
                (existing, value) => {
                    return Err(format!(
                        "Info.plist {}: {} gives {}, {source} gives {}; one key has one value",
                        path.join("."),
                        sources.of(path),
                        brief(existing),
                        brief(&value)
                    ));
                }
            },
        }
        path.pop();
    }
    Ok(())
}

/// A new value with each array's repeats left out, as a merge would.
fn deduped(value: Value) -> Value {
    match value {
        Value::Array(items) => {
            let mut once = Vec::new();
            for item in items.into_iter().map(deduped) {
                if !once.contains(&item) {
                    once.push(item);
                }
            }
            Value::Array(once)
        }
        Value::Dict(dict) => Value::Dict(dict.into_iter().map(|(k, v)| (k, deduped(v))).collect()),
        other => other,
    }
}

/// A value as an error names it.
fn brief(value: &Value) -> String {
    match value {
        Value::String(s) => format!("\"{s}\""),
        Value::Bool(b) => b.to_string(),
        Value::Integer(s) | Value::Real(s) | Value::Date(s) => s.clone(),
        Value::Data(_) => "data".into(),
        Value::Array(_) => "an array".into(),
        Value::Dict(_) => "a dictionary".into(),
    }
}

/// The dictionary's keys and values as plist XML, to go inside the document's `<dict>`.
pub fn write(dict: &Dict) -> String {
    let mut out = String::new();
    write_dict(dict, 1, &mut out);
    out
}

fn write_dict(dict: &Dict, depth: usize, out: &mut String) {
    for (key, value) in dict {
        out.push_str(&format!("{}<key>{}</key>\n", "    ".repeat(depth), xml(key)));
        write_value(value, depth, out);
    }
}

fn write_value(value: &Value, depth: usize, out: &mut String) {
    let indent = "    ".repeat(depth);
    match value {
        Value::String(s) => out.push_str(&format!("{indent}<string>{}</string>\n", xml(s))),
        Value::Bool(b) => out.push_str(&format!("{indent}<{b}/>\n")),
        Value::Integer(s) => out.push_str(&format!("{indent}<integer>{}</integer>\n", xml(s))),
        Value::Real(s) => out.push_str(&format!("{indent}<real>{}</real>\n", xml(s))),
        Value::Date(s) => out.push_str(&format!("{indent}<date>{}</date>\n", xml(s))),
        Value::Data(s) => out.push_str(&format!("{indent}<data>{}</data>\n", xml(s))),
        Value::Array(items) if items.is_empty() => out.push_str(&format!("{indent}<array/>\n")),
        Value::Array(items) => {
            out.push_str(&format!("{indent}<array>\n"));
            items.iter().for_each(|item| write_value(item, depth + 1, out));
            out.push_str(&format!("{indent}</array>\n"));
        }
        Value::Dict(dict) if dict.is_empty() => out.push_str(&format!("{indent}<dict/>\n")),
        Value::Dict(dict) => {
            out.push_str(&format!("{indent}<dict>\n"));
            write_dict(dict, depth + 1, out);
            out.push_str(&format!("{indent}</dict>\n"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(keys: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
             <plist version=\"1.0\">\n<dict>\n{keys}</dict>\n</plist>\n"
        )
    }

    #[test]
    fn strings_arrays_and_dictionaries_round_trip() {
        let keys = "    <key>UIBackgroundModes</key>\n    <array>\n        <string>fetch</string>\n        <string>processing</string>\n    </array>\n    \
                    <key>NSLocationTemporaryUsageDescriptionDictionary</key>\n    <dict>\n        <key>Run</key>\n        <string>A &amp; B</string>\n    </dict>\n    \
                    <key>Count</key>\n    <integer>3</integer>\n    <key>On</key>\n    <true/>\n    <key>None</key>\n    <array/>\n";
        let dict = parse(&doc(keys)).unwrap();
        assert_eq!(dict[1].1, Value::Dict(vec![("Run".into(), Value::String("A & B".into()))]));
        assert_eq!(write(&dict), keys);
    }

    fn merged(dicts: &[(&str, &str)]) -> Result<Dict, String> {
        let (mut into, mut sources) = (Dict::new(), Sources::default());
        for (source, keys) in dicts {
            merge(&mut into, parse(&doc(keys)).unwrap(), source, &mut sources)?;
        }
        Ok(into)
    }

    #[test]
    fn arrays_gain_what_they_lack_once_and_dictionaries_merge() {
        let app = merged(&[
            ("ferrotwin-work", "<key>UIBackgroundModes</key><array><string>fetch</string><string>fetch</string></array><key>D</key><dict><key>a</key><string>1</string></dict>"),
            ("ferrotwin-push", "<key>UIBackgroundModes</key><array><string>remote-notification</string><string>fetch</string></array><key>D</key><dict><key>b</key><string>2</string></dict>"),
        ])
        .unwrap();
        assert_eq!(app[0].1, Value::Array(vec![Value::String("fetch".into()), Value::String("remote-notification".into())]), "once each, from the start");
        assert_eq!(app[1].1, Value::Dict(vec![("a".into(), Value::String("1".into())), ("b".into(), Value::String("2".into()))]));
    }

    #[test]
    fn one_key_with_two_values_names_who_gave_each() {
        let error = merged(&[
            ("ferrotwin-a", "<key>D</key><dict><key>x</key><string>1</string></dict>"),
            ("ferrotwin-b", "<key>D</key><dict><key>y</key><string>2</string></dict>"),
            ("ferrotwin-c", "<key>D</key><dict><key>y</key><string>3</string></dict>"),
        ])
        .unwrap_err();
        assert_eq!(error, "Info.plist D.y: ferrotwin-b gives \"2\", ferrotwin-c gives \"3\"; one key has one value");
        let error = merged(&[("a", "<key>K</key><string>x</string>"), ("b", "<key>K</key><array/>")]).unwrap_err();
        assert!(error.contains("a gives \"x\", b gives an array"), "{error}");
    }

    struct Toml(Vec<(&'static str, &'static str)>);

    impl Settings for Toml {
        fn one(&mut self, key: &str) -> Result<String, String> {
            self.0.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string()).ok_or(format!("no {key}"))
        }
        fn each(&mut self, key: &str) -> Result<Vec<String>, String> {
            Ok(self.one(key)?.split_whitespace().map(str::to_owned).collect())
        }
    }

    #[test]
    fn ferrotwin_settings_are_substituted_and_xcode_settings_left() {
        let mut settings = Toml(vec![("task-id", "refresh"), ("jobs", "sync cleanup")]);
        let mut dict = parse(&doc("<key>Ids</key><array><string>$(PRODUCT_BUNDLE_IDENTIFIER).$(ferrotwin-each:jobs)</string>\
                                   <string>$(ferrotwin:task-id)</string></array><key>$(ferrotwin:task-id)</key><string>x</string>")).unwrap();
        substitute(&mut dict, &mut settings).unwrap();
        let strings = |items: &[&str]| Value::Array(items.iter().map(|s| Value::String(s.to_string())).collect());
        assert_eq!(dict[0].1, strings(&["$(PRODUCT_BUNDLE_IDENTIFIER).sync", "$(PRODUCT_BUNDLE_IDENTIFIER).cleanup", "refresh"]));
        assert_eq!(dict[1].0, "$(ferrotwin:task-id)", "keys aren't substituted");

        let mut missing = parse(&doc("<key>K</key><string>$(ferrotwin:gone)</string>")).unwrap();
        assert_eq!(substitute(&mut missing, &mut settings).unwrap_err(), "no gone");
        let mut outside = parse(&doc("<key>K</key><string>$(ferrotwin-each:jobs)</string>")).unwrap();
        assert!(substitute(&mut outside, &mut settings).unwrap_err().contains("goes in a <string> of an <array>"));
    }

    #[test]
    fn malformed_fragments_say_what_is_wrong() {
        assert!(parse("<dict/>").unwrap_err().contains("not <plist>"));
        assert!(parse(&doc("<key>K</key>")).unwrap_err().contains("has no value"));
        assert!(parse(&doc("<key>K</key><string/><key>K</key><string/>")).unwrap_err().contains("twice"));
        assert!(parse(&doc("<string/>")).unwrap_err().contains("where a <key> goes"));
        assert!(parse(&doc("<key>K</key><string>a<b/>c</string>")).unwrap_err().contains("<b> inside <string>"));
        assert!(parse(&doc("<key>K</key><array>stray<string/></array>")).unwrap_err().contains("text `stray` inside <array>"));
        assert!(parse(&doc("<key>K</key><true><x/></true>")).unwrap_err().contains("<x> inside <true>"));
        assert_eq!(parse(&doc("<key>K</key><string>a<!-- note -->b</string>")).unwrap()[0].1, Value::String("ab".into()));
    }
}
