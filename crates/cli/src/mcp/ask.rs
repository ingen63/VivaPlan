//! #212: Before `plan_save` replaces a file, the server asks the user through the program of the AI (rule 2 of
//! section 7) and writes only when the answer accepts. Up to 2025-11-25 the server sends the question itself
//! (`elicitation/create`); #427: in 2026-07-28 it answers `input_required` and the client calls again with the answer
//! (`inputResponses`) and the state of the question (`requestState`).

use serde_json::{json, Value};

use super::modern::Era;
use super::*;

/// Key of the question in `inputRequests` and `inputResponses`.
const QUESTION: &str = "replace";

/// At most this many questions wait for a call with the answer; older ones are forgotten.
const WAITING: usize = 16;

/// A file to replace, waiting for the call with the answer (2026-07-28): state of the question, arguments of the call,
/// what to write.
pub(crate) struct Waiting {
    state: String,
    args: Value,
    pending: edit::Pending,
}

/// The form of the question: one yes or no.
fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            QUESTION: {
                "type": "boolean",
                "title": "Replace the file",
                "description": "Yes: the file is replaced, a backup .bak is kept.",
            },
        },
        "required": [QUESTION],
    })
}

/// Writes after an answer `accept` with `replace: true`, otherwise reports that nothing was written.
fn decided(session: &mut Session, pending: edit::Pending, answer: &Value) -> tools::Outcome {
    if answer["action"] == "accept" && answer["content"][QUESTION] == true {
        return edit::write(session, pending);
    }
    Ok(tools::Answer::data(json!({
        "plan": pending.plan,
        "saved": null,
        "message": "The user did not agree to replace the file; nothing was written. Save without path and \
                    overwrite for a new file next to the plan.",
    })))
}

impl Server {
    /// `plan_save`: the answer, or the question to the user before a file is replaced (rule 2).
    pub(crate) fn save(&mut self, id: Value, params: &Value, era: Era) -> String {
        let can_ask = match era {
            Era::Legacy => self.can_ask,
            Era::Modern { can_ask } => can_ask,
        };
        if era != Era::Legacy && params.get("requestState").is_some() {
            return self.resume(id, params, era);
        }
        let mut session = lock(&self.session);
        let args = params.get("arguments").cloned().unwrap_or(Value::Null);
        let args = match tools::checked("plan_save", &args).expect("a listed tool") {
            Ok(a) => a,
            Err(e) => return response(id, era.complete(tool_result(&session, Err(e)))),
        };
        let pending = match edit::save(&mut session, &args, can_ask) {
            edit::Save::Done(outcome) => return response(id, era.complete(tool_result(&session, outcome))),
            edit::Save::Ask(pending) => pending,
        };
        drop(session);
        self.questions += 1;
        let question = format!("vivaplan-save-{}", self.questions);
        let message = pending.message.clone();
        if era == Era::Legacy {
            let request = json!({
                "jsonrpc": "2.0",
                "id": question,
                "method": "elicitation/create",
                "params": { "message": message, "requestedSchema": schema() },
            });
            self.asked.push((json!(question), id, pending));
            return request.to_string();
        }
        if self.waiting.len() >= WAITING {
            self.waiting.remove(0);
        }
        self.waiting.push(Waiting {
            state: question.clone(),
            args,
            pending,
        });
        let ask = json!({ "method": "elicitation/create", "params": { "mode": "form", "message": message, "requestedSchema": schema() } });
        response(
            id,
            json!({ "resultType": "input_required", "inputRequests": { QUESTION: ask }, "requestState": question }),
        )
    }

    /// #427: The call of `plan_save` with the answer to its question (2026-07-28): writes only on accept.
    fn resume(&mut self, id: Value, params: &Value, era: Era) -> String {
        let state = params["requestState"].as_str().unwrap_or_default();
        let Some(at) = self.waiting.iter().position(|w| w.state == state) else {
            return error(
                id,
                INVALID_PARAMS,
                "Unknown requestState: the question was answered already or is too old; call plan_save again without it",
            );
        };
        let args = params.get("arguments").cloned().unwrap_or(Value::Null);
        let asked = tools::checked("plan_save", &args).and_then(Result::ok);
        if asked.as_ref() != Some(&self.waiting[at].args) {
            return error(
                id,
                INVALID_PARAMS,
                "The arguments differ from the call that asked the user; call plan_save again without requestState",
            );
        }
        let waiting = self.waiting.remove(at);
        let mut session = lock(&self.session);
        let answer = params["inputResponses"].get(QUESTION).cloned().unwrap_or(Value::Null);
        let outcome = decided(&mut session, waiting.pending, &answer);
        response(id, era.complete(tool_result(&session, outcome)))
    }

    /// #212: The answer of the user to a question of `plan_save` (up to 2025-11-25): writes only on accept with
    /// `replace: true`.
    pub(crate) fn answered(&mut self, question: &Value, msg: &Value) -> Option<String> {
        let at = self.asked.iter().position(|(q, _, _)| q == question)?;
        let (_, request, pending) = self.asked.remove(at);
        let mut session = lock(&self.session);
        let outcome = if msg.get("error").is_some() {
            Err(
                "The program of your AI could not ask the user; nothing was written. Save without path and overwrite: \
                 a new file next to the plan (rule 1)"
                    .to_string(),
            )
        } else {
            decided(&mut session, pending, &msg["result"])
        };
        Some(response(request, tool_result(&session, outcome)))
    }
}
