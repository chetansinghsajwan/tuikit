//! Logs that name their parts: a JSON object per line, or `key=value` pairs (logfmt). The time, the
//! level, the subject and the message are picked from the keys loggers commonly use.

use super::{Record, stamp};
use crate::level::Level;
use serde_json::Value;

/// The keys of the time, tried in order.
const TIME: &[&str] = &["time", "ts", "timestamp", "@timestamp", "t"];

/// The keys of the subject (the module or component that logged).
const SUBJECT: &[&str] = &["logger", "target", "module", "component", "name", "subject"];

/// The keys of the message.
const MESSAGE: &[&str] = &["msg", "message"];

/// The record of a JSON line; `None` when `text` is not a JSON object.
pub fn json(text: &str) -> Option<Record> {
    let Value::Object(map) = serde_json::from_str(text.trim()).ok()? else { return None };
    let get = |keys: &[&str]| keys.iter().find_map(|key| map.get(*key));
    let word = |keys: &[&str]| get(keys).and_then(Value::as_str).map(str::to_string);

    let time = get(TIME).and_then(|value| match value {
        Value::String(text) => stamp::parse(text),
        Value::Number(number) => number.as_f64().and_then(stamp::from_epoch),
        _ => None,
    });
    Some(Record {
        time,
        level: Level::Unknown,
        subject: word(SUBJECT).unwrap_or_default(),
        message: word(MESSAGE).unwrap_or_else(|| text.to_string()),
    })
}

/// The record of a `key=value key="a value"` line; `None` when the line does not look like one.
pub fn logfmt(text: &str) -> Option<Record> {
    let pairs = pairs(text)?;
    let get = |keys: &[&str]| keys.iter().find_map(|key| pairs.iter().find(|(k, _)| k == key));
    let message = get(MESSAGE)?.1.clone();
    Some(Record {
        time: get(TIME).and_then(|(_, value)| stamp::parse(value)),
        level: Level::Unknown,
        subject: get(SUBJECT).map(|(_, value)| value.clone()).unwrap_or_default(),
        message,
    })
}

/// The pairs of a logfmt line; `None` when something in it is not a pair.
fn pairs(text: &str) -> Option<Vec<(String, String)>> {
    let mut pairs = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let (key, after) = rest.split_once('=')?;
        if key.is_empty() || !key.chars().all(|c| c.is_alphanumeric() || "_.-@".contains(c)) {
            return None;
        }
        let (value, after) = match after.strip_prefix('"') {
            Some(quoted) => {
                let end = quoted.find('"')?;
                (quoted[..end].to_string(), &quoted[end + 1..])
            }
            None => {
                let end = after.find(' ').unwrap_or(after.len());
                (after[..end].to_string(), &after[end..])
            }
        };
        pairs.push((key.to_string(), value));
        rest = after.trim_start();
    }
    Some(pairs)
}
