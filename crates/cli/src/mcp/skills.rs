//! #427: The skill `vivaplan` over MCP (extension `io.modelcontextprotocol/skills`, beta, protocol 2026-07-28): the
//! methods `skills/list` and `skills/get`, the file through `resources/list` and `resources/read`. The skill is built
//! into the program: the server reads no file for it and opens no connection.

use serde_json::{json, Map, Value};

use super::{sha256, INVALID_PARAMS};

/// Id of the extension in the capabilities of `server/discover`.
pub(crate) const EXTENSION: &str = "io.modelcontextprotocol/skills";

/// Text of the skill (source `skills/vivaplan/SKILL.md`; the last part of the folder is the name of the skill).
pub(crate) const TEXT: &str = include_str!("skills/vivaplan/SKILL.md");

/// URI of `SKILL.md`, the only file of the skill.
pub(crate) const URI: &str = "skill://vivaplan/SKILL.md";

const MIME: &str = "text/markdown";

/// An error of the protocol: code, message and data.
pub(crate) type Refusal = (i64, String, Option<Value>);

/// The fields of the frontmatter of `text` (between the lines `---`) as strings, in their order.
pub(crate) fn frontmatter(text: &str) -> Result<Map<String, Value>, String> {
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return Err("SKILL.md must begin with the line ---".into());
    }
    let mut fields = Map::new();
    for line in lines {
        if line == "---" {
            return Ok(fields);
        }
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| format!("Frontmatter line without key: {line}"))?;
        fields.insert(key.trim().into(), json!(value.trim()));
    }
    Err("The frontmatter of SKILL.md does not end with the line ---".into())
}

/// `sha256:` and the SHA-256 of `bytes` in lowercase hexadecimal.
pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256::hex(bytes))
}

/// The entry of the skill in `skills/list` and `skills/get`: URI, frontmatter and every file with digest and size.
pub(crate) fn entry() -> Value {
    json!({
        "uri": URI,
        "frontmatter": frontmatter(TEXT).expect("the frontmatter of the built-in skill is checked by a test"),
        "resources": [{ "uri": URI, "digest": digest(TEXT.as_bytes()), "size": TEXT.len() }],
    })
}

fn unknown(what: &str, uri: &Value) -> Refusal {
    (
        INVALID_PARAMS,
        format!("{what} not found: {uri}; the server offers only {URI}"),
        Some(json!({ "uri": uri })),
    )
}

/// Answers a method of the skill or of its file; `None` for another method.
pub(crate) fn answer(method: &str, params: &Value) -> Option<Result<Value, Refusal>> {
    let uri = params.get("uri").cloned().unwrap_or(Value::Null);
    Some(match method {
        "skills/list" => Ok(json!({ "skills": [entry()] })),
        "skills/get" if uri == URI => Ok(json!({ "skill": entry() })),
        "skills/get" => Err(unknown("Skill", &uri)),
        "resources/list" => {
            let fields = frontmatter(TEXT).unwrap_or_default();
            Ok(json!({ "resources": [{
                "uri": URI,
                "name": fields.get("name").cloned().unwrap_or(Value::Null),
                "title": "VivaPlan",
                "description": fields.get("description").cloned().unwrap_or(Value::Null),
                "mimeType": MIME,
                "size": TEXT.len(),
            }] }))
        }
        "resources/templates/list" => Ok(json!({ "resourceTemplates": [] })),
        "resources/read" if uri == URI => Ok(json!({ "contents": [{ "uri": URI, "mimeType": MIME, "text": TEXT }] })),
        "resources/read" => Err(unknown("Resource", &uri)),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
