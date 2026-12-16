//! What the capabilities' `ios-entitlements` put in the app's `.entitlements`: a list of keys, each
//! `<true/>`, or a table of key → value. A value is `true`, a string, a list of strings,
//! `{ setting = "key" }` (from the capability's ferrotwin.toml section), or `{ debug = …,
//! release = … }` when a Debug build and a distribution archive need different ones
//! (`aps-environment`).

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::ios_ship::{Export, Signing};
use crate::plist::{Dict, Sources, Value};
use crate::project::{Capability, Project};

/// `ios-entitlements` in a capability's metadata, as written.
pub enum IosEntitlements {
    /// Each `<true/>`.
    Keys(Vec<String>),
    /// Key → value.
    Table(BTreeMap<String, toml::Value>),
}

impl<'de> Deserialize<'de> for IosEntitlements {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let shape = || serde::de::Error::custom("ios-entitlements is a list of keys, or a table of key → value");
        match toml::Value::deserialize(deserializer).map_err(|_| shape())? {
            toml::Value::Array(keys) => keys.iter().map(|k| k.as_str().map(str::to_owned)).collect::<Option<_>>().map(IosEntitlements::Keys).ok_or_else(shape),
            toml::Value::Table(table) => Ok(IosEntitlements::Table(table.into_iter().collect())),
            _ => Err(shape()),
        }
    }
}

impl Default for IosEntitlements {
    fn default() -> Self {
        IosEntitlements::Keys(Vec::new())
    }
}

/// The app's entitlements: Debug's, and the Release configuration's (an archive, and `build ios
/// --release`), which are the `release` values only when a distribution profile signs the
/// archive.
#[derive(Debug, Default, PartialEq)]
pub struct Entitlements {
    pub debug: Dict,
    pub release: Dict,
}

impl Entitlements {
    /// Every capability's, merged.
    pub fn of(project: &Project, signing: &Signing) -> Result<Entitlements, String> {
        let distribution = distribution(signing);
        let each = project.capabilities.iter().map(|capability| {
            let values = values(capability, distribution, &mut |key| setting(project, capability, key))?;
            Ok((capability.package.clone(), values))
        });
        merged(each.collect::<Result<Vec<_>, String>>()?)
    }

    pub fn is_empty(&self) -> bool {
        self.debug.is_empty() && self.release.is_empty()
    }
}

/// Whether a distribution profile signs the archive, which then takes the `release` values: a
/// profile named in `[ios] profile` and an export that isn't development. Automatic signing
/// archives with the team's development profile (exporting for distribution re-signs it, and
/// sets the profile's values), and a development export keeps it.
fn distribution(signing: &Signing) -> bool {
    signing.profile.is_some() && signing.export != Export::Development
}

/// Each capability's (Debug, Release) values, by package, merged: one key with two values is
/// an error naming both, and which configuration.
fn merged(each: Vec<(String, (Dict, Dict))>) -> Result<Entitlements, String> {
    let mut entitlements = Entitlements::default();
    let (mut debug_sources, mut release_sources) = (Sources::default(), Sources::default());
    for (package, (debug, release)) in each {
        crate::plist::merge(&mut entitlements.debug, debug, &package, &mut debug_sources).map_err(|e| entitlement_error(e, "Debug"))?;
        crate::plist::merge(&mut entitlements.release, release, &package, &mut release_sources).map_err(|e| entitlement_error(e, "Release, the archive"))?;
    }
    Ok(entitlements)
}

fn entitlement_error(error: String, configuration: &str) -> String {
    error.replacen("Info.plist ", &format!("entitlement ({configuration}) "), 1)
}

/// A capability's ferrotwin.toml setting, as an entitlement's value.
fn setting(project: &Project, capability: &Capability, key: &str) -> Result<Value, String> {
    let section = &capability.meta.name;
    let value = project.config.sections.get(section).and_then(|s| s.get(key)).ok_or_else(|| {
        format!("{} needs `{key}` under [{section}] in ferrotwin.toml: its ios-entitlements take a value from it", capability.package)
    })?;
    plain(value).map_err(|e| format!("ferrotwin.toml [{section}] {key}: {e}"))
}

/// One capability's entitlements for Debug and for Release, `setting` giving a ferrotwin.toml
/// value. Release takes the `release` values only for a `distribution` archive, and otherwise
/// doesn't read them.
fn values(capability: &Capability, distribution: bool, setting: &mut impl FnMut(&str) -> Result<Value, String>) -> Result<(Dict, Dict), String> {
    let (mut debug, mut release) = (Dict::new(), Dict::new());
    match &capability.meta.ios_entitlements {
        IosEntitlements::Keys(keys) => {
            for key in keys {
                debug.push((key.clone(), Value::Bool(true)));
                release.push((key.clone(), Value::Bool(true)));
            }
        }
        IosEntitlements::Table(table) => {
            for (key, value) in table {
                let at = |e: String| format!("{} ios-entitlements.{key}: {e}", capability.package);
                let (d, r) = match value.as_table() {
                    Some(t) if t.contains_key("debug") || t.contains_key("release") => {
                        let unknown: Vec<&String> = t.keys().filter(|k| *k != "debug" && *k != "release").collect();
                        let (Some(d), Some(r), []) = (t.get("debug"), t.get("release"), &unknown[..]) else {
                            return Err(at("`{ debug = …, release = … }` gives both, and nothing else".into()));
                        };
                        let d = one(d, setting).map_err(at)?;
                        let r = if distribution { one(r, setting).map_err(at)? } else { d.clone() };
                        (d, r)
                    }
                    _ => {
                        let v = one(value, setting).map_err(at)?;
                        (v.clone(), v)
                    }
                };
                debug.push((key.clone(), d));
                release.push((key.clone(), r));
            }
        }
    }
    Ok((debug, release))
}

/// One value: plain, or `{ setting = "key" }`.
fn one(value: &toml::Value, setting: &mut impl FnMut(&str) -> Result<Value, String>) -> Result<Value, String> {
    match value.as_table() {
        Some(t) => match (t.get("setting").and_then(toml::Value::as_str), t.len()) {
            (Some(key), 1) => setting(key),
            _ => Err("a table is `{ setting = \"key\" }` or `{ debug = …, release = … }`".into()),
        },
        None => plain(value),
    }
}

/// `true`, a string, or a list of strings: what an entitlement holds.
fn plain(value: &toml::Value) -> Result<Value, String> {
    match value {
        toml::Value::Boolean(b) => Ok(Value::Bool(*b)),
        toml::Value::String(s) => Ok(Value::String(s.clone())),
        toml::Value::Array(items) => items
            .iter()
            .map(|i| i.as_str().map(|s| Value::String(s.to_owned())))
            .collect::<Option<Vec<_>>>()
            .map(Value::Array)
            .ok_or_else(|| "a list holds strings".into()),
        _ => Err("an entitlement is `true`, a string or a list of strings".into()),
    }
}

/// What a provisioning profile's Entitlements (its `<dict>`'s keys and values, as XML) lack of
/// `wanted`: a key it doesn't have, or a value it doesn't grant. A profile's value ending in `*`
/// grants any string it starts (`*` alone, as Apple writes associated domains; `TEAM.*` for
/// keychain groups). A wanted value with an Xcode build setting in it (`$(AppIdentifierPrefix)…`)
/// is checked by its key only: Xcode expands it when signing.
pub fn lacking(profile: &str, wanted: &Dict) -> Vec<String> {
    if wanted.is_empty() {
        return Vec::new();
    }
    let Ok(granted) = crate::plist::parse(&format!("<plist><dict>{profile}</dict></plist>")) else {
        return vec!["its entitlements can't be read".into()];
    };
    let mut lacking = Vec::new();
    for (key, value) in wanted {
        match granted.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
            None => lacking.push(key.clone()),
            Some(has) if !grants(has, value) => lacking.push(format!("{key} = {}", shown(value))),
            Some(_) => {}
        }
    }
    lacking
}

fn grants(has: &Value, wanted: &Value) -> bool {
    let strings = |v: &Value| -> Vec<String> {
        match v {
            Value::String(s) => vec![s.clone()],
            Value::Array(items) => items.iter().filter_map(|i| if let Value::String(s) = i { Some(s.clone()) } else { None }).collect(),
            _ => Vec::new(),
        }
    };
    match wanted {
        // A key the profile has at all: today's check for a `<true/>` capability.
        Value::Bool(true) => !matches!(has, Value::Bool(false)),
        Value::String(_) | Value::Array(_) => {
            let granted = strings(has);
            let grants_one = |w: &String| {
                w.contains("$(") || granted.iter().any(|g| g == w || g.strip_suffix('*').is_some_and(|prefix| w.starts_with(prefix)))
            };
            strings(wanted).iter().all(grants_one)
        }
        other => has == other,
    }
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(s) => format!("\"{s}\""),
        Value::Bool(b) => b.to_string(),
        Value::Array(items) => format!("[{}]", items.iter().map(shown).collect::<Vec<_>>().join(", ")),
        _ => "…".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ios-entitlements` as Cargo.toml's metadata has it (TOML), as cargo hands it over (JSON).
    fn meta(toml_text: &str) -> serde_json::Value {
        let table: toml::Table = toml::from_str(toml_text).unwrap();
        serde_json::to_value(&table["ios-entitlements"]).unwrap()
    }

    fn capability(entitlements: serde_json::Value) -> Result<Capability, String> {
        let meta = serde_json::from_value(serde_json::json!({ "name": "push", "ios-entitlements": entitlements })).map_err(|e| e.to_string())?;
        Ok(Capability { package: "ferrotwin-push".into(), crate_name: "ferrotwin_push".into(), dir: Default::default(), meta, features: Default::default() })
    }

    fn resolve(entitlements: serde_json::Value) -> Result<(Dict, Dict), String> {
        resolve_for(entitlements, true)
    }

    fn resolve_for(entitlements: serde_json::Value, distribution: bool) -> Result<(Dict, Dict), String> {
        values(&capability(entitlements)?, distribution, &mut |key| match key {
            "domains" => Ok(Value::Array(vec![Value::String("applinks:example.com".into())])),
            other => Err(format!("no {other}")),
        })
    }

    #[test]
    fn keys_are_true_and_a_table_takes_values_settings_and_one_per_configuration() {
        let (debug, release) = resolve(meta("ios-entitlements = [\"com.apple.developer.usernotifications.time-sensitive\"]")).unwrap();
        assert_eq!(debug, [("com.apple.developer.usernotifications.time-sensitive".to_string(), Value::Bool(true))]);
        assert_eq!(debug, release);

        let table = meta(
            "[ios-entitlements]\n\"aps-environment\" = { debug = \"development\", release = \"production\" }\n\
             \"com.apple.developer.applesignin\" = [\"Default\"]\n\"com.apple.developer.associated-domains\" = { setting = \"domains\" }\n",
        );
        let (debug, release) = resolve(table).unwrap();
        assert_eq!(debug[0], ("aps-environment".to_string(), Value::String("development".into())));
        assert_eq!(release[0], ("aps-environment".to_string(), Value::String("production".into())));
        assert_eq!(debug[1].1, Value::Array(vec![Value::String("Default".into())]));
        assert_eq!(release[2].1, Value::Array(vec![Value::String("applinks:example.com".into())]));
    }

    #[test]
    fn a_wrong_value_says_what_goes_there() {
        let error = resolve(meta("[ios-entitlements]\n\"aps-environment\" = { debug = \"development\" }\n")).unwrap_err();
        assert!(error.contains("ferrotwin-push ios-entitlements.aps-environment: `{ debug = …, release = … }` gives both"), "{error}");
        let error = resolve(meta("[ios-entitlements]\nk = 3\n")).unwrap_err();
        assert!(error.contains("an entitlement is `true`, a string or a list of strings"), "{error}");
        let error = resolve(meta("[ios-entitlements]\nk = { setting = \"gone\" }\n")).unwrap_err();
        assert!(error.contains("no gone"), "{error}");
    }

    #[test]
    fn a_profile_grants_keys_values_and_wildcards() {
        let profile = "<key>aps-environment</key><string>development</string>\
                       <key>com.apple.developer.associated-domains</key><string>*</string>\
                       <key>com.apple.developer.applesignin</key><array><string>Default</string></array>\
                       <key>com.apple.developer.usernotifications.time-sensitive</key><true/>";
        let wanted = |pairs: &[(&str, Value)]| pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<Dict>();
        let ok = wanted(&[
            ("aps-environment", Value::String("development".into())),
            ("com.apple.developer.associated-domains", Value::Array(vec![Value::String("applinks:example.com".into())])),
            ("com.apple.developer.applesignin", Value::Array(vec![Value::String("Default".into())])),
            ("com.apple.developer.usernotifications.time-sensitive", Value::Bool(true)),
        ]);
        assert!(lacking(profile, &ok).is_empty(), "{:?}", lacking(profile, &ok));
        let not = wanted(&[("aps-environment", Value::String("production".into())), ("com.apple.developer.healthkit", Value::Bool(true))]);
        assert_eq!(lacking(profile, &not), ["aps-environment = \"production\"", "com.apple.developer.healthkit"]);
    }

    /// Only a named profile exporting for distribution signs the archive with `release` values;
    /// otherwise Release is Debug's, and its `release` values aren't even read.
    #[test]
    fn release_values_only_for_a_distribution_profile() {
        let signing = |profile: Option<&str>, export| Signing { profile: profile.map(str::to_owned), export, ..Signing::default() };
        assert!(distribution(&signing(Some("Dist"), Export::AppStore)));
        assert!(!distribution(&signing(None, Export::AppStore)), "automatic signing archives with the development profile");
        assert!(!distribution(&signing(Some("Dev"), Export::Development)));
        let aps = meta("[ios-entitlements]\n\"aps-environment\" = { debug = \"development\", release = { setting = \"gone\" } }\n");
        let (debug, release) = resolve_for(aps, false).unwrap();
        assert_eq!(debug, release);
        assert_eq!(release[0].1, Value::String("development".into()));
    }

    #[test]
    fn capabilities_merge_and_a_conflict_names_both_and_the_configuration() {
        let one = |key: &str, debug: &str, release: &str| (vec![(key.to_string(), Value::String(debug.into()))], vec![(key.to_string(), Value::String(release.into()))]);
        let error = merged(vec![("ferrotwin-a".into(), one("k", "x", "y")), ("ferrotwin-b".into(), one("k", "x", "z"))]).unwrap_err();
        assert_eq!(error, "entitlement (Release, the archive) k: ferrotwin-a gives \"y\", ferrotwin-b gives \"z\"; one key has one value");
        let list = |items: &[&str]| Value::Array(items.iter().map(|i| Value::String(i.to_string())).collect());
        let domains = |items: &[&str]| (vec![("d".to_string(), list(items))], vec![("d".to_string(), list(items))]);
        let both = merged(vec![("a".into(), domains(&["applinks:a.com"])), ("b".into(), domains(&["applinks:b.com", "applinks:a.com"]))]).unwrap();
        assert_eq!(both.debug, [("d".to_string(), list(&["applinks:a.com", "applinks:b.com"]))]);
    }

    #[test]
    fn a_malformed_ios_entitlements_says_its_shapes() {
        let error = capability(serde_json::json!("aps-environment")).err().unwrap();
        assert!(error.contains("ios-entitlements is a list of keys, or a table of key → value"), "{error}");
    }

    #[test]
    fn prefix_wildcards_and_build_settings_are_granted() {
        let profile = "\t\t<key>keychain-access-groups</key>\n\t\t<array>\n\t\t\t<string>Q1W2E3R4T5.*</string>\n\t\t</array>\n\
                       \t\t<key>com.apple.developer.ubiquity-kvstore-identifier</key>\n\t\t<string>Q1W2E3R4T5.*</string>\n";
        let wanted = vec![
            ("keychain-access-groups".to_string(), Value::Array(vec![Value::String("$(AppIdentifierPrefix)com.example.app".into()), Value::String("Q1W2E3R4T5.shared".into())])),
            ("com.apple.developer.ubiquity-kvstore-identifier".to_string(), Value::String("Q1W2E3R4T5.com.example.app".into())),
        ];
        assert!(lacking(profile, &wanted).is_empty(), "{:?}", lacking(profile, &wanted));
        let other_team = vec![("com.apple.developer.ubiquity-kvstore-identifier".to_string(), Value::String("ABCDE12345.x".into()))];
        assert_eq!(lacking(profile, &other_team).len(), 1);
        assert!(lacking("<unreadable", &Vec::new()).is_empty(), "nothing wanted, nothing read");
    }
}
