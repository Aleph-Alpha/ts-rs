#![allow(dead_code)]

use ts_rs::{Config, TS};

#[test]
fn camel_case_unicode_field() {
    #[derive(TS)]
    #[ts(rename_all = "camelCase")]
    struct Weather {
        état_actuel: String,
    }

    assert_eq!(
        Weather::inline(&Config::from_env()),
        "{ étatActuel: string, }"
    );
}

#[derive(TS)]
#[cfg_attr(feature = "serde-compat", derive(serde::Serialize, serde::Deserialize))]
struct Rename {
    #[cfg_attr(
        feature = "serde-compat",
        serde(rename = "c", skip_serializing_if = "String::is_empty")
    )]
    a: String,
    #[ts(rename = "bb")]
    b: i32,
}

#[test]
fn test() {
    let cfg = Config::from_env();
    if (cfg!(feature = "serde-compat")) {
        assert_eq!(Rename::inline(&cfg), "{ c: string, bb: number, }")
    } else {
        assert_eq!(Rename::inline(&cfg), "{ a: string, bb: number, }")
    }
}

#[test]
#[cfg(feature = "serde-compat")]
fn empty_field_name() {
    #[derive(TS, serde::Serialize)]
    struct EmptyKey {
        #[serde(rename = "")]
        value: i32,
    }

    assert_eq!(
        serde_json::to_string(&EmptyKey { value: 42 }).unwrap(),
        r#"{"":42}"#
    );
    assert_eq!(
        EmptyKey::decl(&Config::from_env()),
        r#"type EmptyKey = { "": number, };"#
    );
}
