// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 ecoPrimals Project

//! Interned JSON pack.
//!
//! A packed document is `{ "pack": 1, "dict": [strings...], ... }`.
//! Each string value in the body is the negative integer `-(index + 1)`.
//! Zero and positive numbers, booleans, and null stay as themselves.
//! [`expand_pack`] writes the strings back. The Detroit record stores its
//! graph this way: the same short note was repeated on tens of thousands of edges.

use serde_json::{Map, Value};

/// Restore strings in a pack-1 document.
///
/// A value that is not a pack is returned unchanged. An index past the
/// dictionary is left as the negative number, so a bad pack stays visible.
#[must_use]
pub fn expand_pack(value: Value) -> Value {
    let pack = value.get("pack").and_then(Value::as_u64);
    let Some(dict) = value.get("dict").and_then(Value::as_array).cloned() else {
        return value;
    };
    if pack != Some(1) {
        return value;
    }
    let Some(map) = value.as_object() else {
        return value;
    };
    let mut out = Map::new();
    for (key, child) in map {
        if key == "pack" || key == "dict" {
            continue;
        }
        out.insert(key.clone(), expand_with(&dict, child));
    }
    Value::Object(out)
}

fn expand_with(dict: &[Value], value: &Value) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(restored) = restore_string(dict, number) {
                return restored;
            }
            value.clone()
        }
        Value::Array(items) => Value::Array(items.iter().map(|item| expand_with(dict, item)).collect()),
        Value::Object(map) => {
            let mut out = Map::new();
            for (key, child) in map {
                out.insert(key.clone(), expand_with(dict, child));
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}

fn restore_string(dict: &[Value], number: &serde_json::Number) -> Option<Value> {
    let index = number.as_i64()?;
    if index >= 0 {
        return None;
    }
    let positive = index.checked_neg()?;
    let slot = positive.checked_sub(1)?;
    let slot = usize::try_from(slot).ok()?;
    dict.get(slot).cloned()
}

#[cfg(test)]
mod tests {
    use super::expand_pack;
    use serde_json::json;

    #[test]
    fn a_repeated_note_is_one_dictionary_entry() {
        let packed = json!({
            "pack": 1,
            "dict": ["alpha", "beta", "structural_proximity", "same note"],
            "nodes": [{ "id": -1, "label": -2, "tier": 2 }],
            "edges": [
                { "source": -1, "target": -2, "type": -3, "note": -4, "weight": 1.5 },
                { "source": -2, "target": -1, "type": -3, "note": -4, "weight": 1.5 }
            ]
        });
        let expanded = expand_pack(packed);
        assert!(expanded.get("pack").is_none());
        assert!(expanded.get("dict").is_none());
        assert_eq!(expanded["nodes"][0]["id"], "alpha");
        assert_eq!(expanded["nodes"][0]["label"], "beta");
        assert_eq!(expanded["nodes"][0]["tier"], 2);
        let edges = expanded["edges"].as_array().expect("edges");
        assert_eq!(edges[0]["note"], "same note");
        assert_eq!(edges[1]["note"], edges[0]["note"]);
        assert_eq!(edges[0]["type"], "structural_proximity");
        assert_eq!(edges[0]["weight"], 1.5);
    }

    #[test]
    fn a_plain_document_is_left_alone() {
        let plain = json!({"nodes": [{"id": "alpha"}], "edges": []});
        let expanded = expand_pack(plain.clone());
        assert_eq!(expanded, plain);
    }

    #[test]
    fn an_index_past_the_dictionary_stays_a_number() {
        let packed = json!({"pack": 1, "dict": ["only"], "label": -9});
        let expanded = expand_pack(packed);
        assert_eq!(expanded["label"], -9);
    }
}
