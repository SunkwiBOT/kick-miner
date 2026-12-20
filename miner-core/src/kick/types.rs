use std::borrow::Cow;

use jiff::Timestamp;
use serde_json::Value;

// ! Kick wraps most answers in `{"data": …}` but a few (channel, global
// settings) are bare: callers that may see either shape read through this
// first, the ones that know their endpoint is always bare skip it.
pub fn unwrap_data(body: &Value) -> &Value {
    match body.get("data") {
        Some(data) if !data.is_null() => data,
        _ => body,
    }
}

pub fn text(value: &Value) -> Option<String> {
    value.as_str().filter(|v| !v.is_empty()).map(str::to_owned)
}

pub fn values(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

pub fn parse_time(value: &Value) -> Option<Timestamp> {
    text(value)?.parse().ok()
}

pub fn saturated(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: Option<String>,
    pub art_url: Option<String>,
}

pub fn parse_category(value: &Value) -> Option<Category> {
    let id = value["id"].as_u64().map(|id| id.to_string())?;
    let name = text(&value["name"])?;

    Some(Category {
        id,
        name: decode_html_entities(&name).into_owned(),
        slug: text(&value["slug"]),
        art_url: text(&value["banner"]["src"]),
    })
}

// ! Kick's channel and campaign names come through with raw HTML entities
// (`&amp;`, `&#39;`…) left in the JSON string.
pub fn decode_html_entities(input: &str) -> Cow<'_, str> {
    if !input.contains('&') {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);

        let Some(end) = rest[start..].find(';').map(|at| start + at) else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let entity = &rest[start + 1..end];

        match decode_entity(entity) {
            Some(decoded) => out.push(decoded),
            None => out.push_str(&rest[start..=end]),
        }

        rest = &rest[end + 1..];
    }

    out.push_str(rest);
    Cow::Owned(out)
}

fn decode_entity(entity: &str) -> Option<char> {
    match entity {
        "amp" => return Some('&'),
        "lt" => return Some('<'),
        "gt" => return Some('>'),
        "quot" => return Some('"'),
        "apos" | "#39" | "#039" => return Some('\''),
        _ => {}
    }

    let code = if let Some(hex) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        entity.strip_prefix('#')?.parse().ok()?
    };

    char::from_u32(code)
}
