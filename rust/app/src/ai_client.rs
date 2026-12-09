//! Port of ai_client.py without Qt: settings resolution, response extraction
//! and a background HTTP worker (ureq instead of requests).

use std::sync::mpsc::Sender;

use regex::Regex;
use serde_json::{Value, json};

use crate::config::Config;
use crate::i18n::ui;

const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

fn url_host(base_url: &str) -> String {
    let Some((_scheme, rest)) = base_url.split_once("://") else {
        return String::new();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if let Some(stripped) = authority.strip_prefix('[') {
        // IPv6 literal: [::1]:8080
        return stripped.split(']').next().unwrap_or("").to_lowercase();
    }
    authority.split(':').next().unwrap_or("").to_lowercase()
}

pub fn is_loopback(base_url: &str) -> bool {
    let host = url_host(base_url);
    LOOPBACK_HOSTS.contains(&host.as_str()) || host.starts_with("127.")
}

pub fn active_settings(cfg: &Config) -> (String, String, String, bool) {
    if cfg.get_str("ai_mode").to_lowercase() == "local" {
        (
            cfg.get_str("ai_local_base_url").trim().trim_end_matches('/').to_string(),
            cfg.get_str("ai_local_key").trim().to_string(),
            cfg.get_str("ai_local_model").trim().to_string(),
            true,
        )
    } else {
        (
            cfg.get_str("ai_base_url").trim().trim_end_matches('/').to_string(),
            cfg.get_str("ai_key").trim().to_string(),
            cfg.get_str("ai_model").trim().to_string(),
            false,
        )
    }
}

pub fn ready(cfg: &Config) -> bool {
    let (base, key, model, _) = active_settings(cfg);
    cfg.get_bool("ai_enabled") && !base.is_empty() && !model.is_empty() && (!key.is_empty() || is_loopback(&base))
}

fn cloud_settings(cfg: &Config) -> Option<(String, String, String)> {
    let base = cfg.get_str("ai_base_url").trim().trim_end_matches('/').to_string();
    let key = cfg.get_str("ai_key").trim().to_string();
    let model = cfg.get_str("ai_model").trim().to_string();
    if !base.is_empty() && !key.is_empty() && !model.is_empty() {
        Some((base, key, model))
    } else {
        None
    }
}

pub struct AiReply {
    pub reply: String,
    pub error: String,
}

pub fn ask(cfg: Config, messages: Vec<Value>, max_tokens: i64, tx: Sender<AiReply>) {
    std::thread::spawn(move || {
        let reply = worker(&cfg, &messages, max_tokens);
        let _ = tx.send(reply);
    });
}

fn worker(cfg: &Config, messages: &[Value], max_tokens: i64) -> AiReply {
    let t = ui(&cfg.get_str("lang"));
    let local = cfg.get_str("ai_mode").to_lowercase() == "local";
    let (base, key, model, _) = active_settings(cfg);
    let mut result = attempt(cfg, &base, &key, &model, local, messages, max_tokens, t);
    if local && result.conn_failed && result.reply.is_empty()
        && let Some((cbase, ckey, cmodel)) = cloud_settings(cfg) {
            let cloud = attempt(cfg, &cbase, &ckey, &cmodel, false, messages, max_tokens, t);
            result.reply = cloud.reply;
            result.error = cloud.error;
        }
    AiReply { reply: result.reply, error: result.error }
}

struct Attempt {
    reply: String,
    error: String,
    conn_failed: bool,
}

#[allow(clippy::too_many_arguments)] // mirrors _attempt() in Python ai_client.py
fn attempt(cfg: &Config, base: &str, key: &str, model: &str, local: bool, messages: &[Value], max_tokens: i64, t: &crate::i18n::Lang) -> Attempt {
    let mut out = Attempt { reply: String::new(), error: String::new(), conn_failed: false };
    let url = format!("{base}/chat/completions");
    let temp = cfg.get_f64("ai_temperature");
    let temp = if temp.is_finite() { temp } else { 0.9 };
    let mut payload = json!({
        "model": model,
        "messages": messages,
        "max_tokens": max_tokens,
        "temperature": temp.clamp(0.0, 2.0),
    });
    if local {
        payload["reasoning_effort"] = json!("none");
    }
    let timeout_raw = cfg.get_i64("ai_timeout");
    let timeout = if timeout_raw > 0 { timeout_raw.clamp(5, 600) } else { 120 } as u64;
    let request = ureq::post(&url)
        .header("Content-Type", "application/json")
        .header("Authorization", &format!("Bearer {key}"))
        .header("X-API-Key", key);
    let result = request
        .config()
        .timeout_global(Some(std::time::Duration::from_secs(timeout)))
        .build()
        .send_json(&payload);
    match result {
        Ok(mut response) => {
            if response.status().as_u16() == 200 {
                match response.body_mut().read_json::<Value>() {
                    Ok(data) => {
                        out.reply = extract(&data).unwrap_or_default();
                        if out.reply.is_empty() {
                            out.error = t.get("ai_empty").to_string();
                        }
                    }
                    Err(_) => out.error = "JSON decode error".to_string(),
                }
            } else {
                out.error = format!("HTTP {}", response.status().as_u16());
            }
        }
        Err(ureq::Error::StatusCode(code)) => {
            out.error = match code {
                401 | 403 => format!("HTTP {code}: invalid key"),
                404 => format!("HTTP {code}: model not found"),
                429 => format!("HTTP {code}: rate limited"),
                _ => format!("HTTP {code}"),
            };
        }
        Err(ureq::Error::Timeout(_)) => {
            out.conn_failed = true;
            out.error = if local {
                t.get("ai_local_down").replace("{base}", if base.is_empty() { "?" } else { base })
            } else {
                "Timeout: request timed out".to_string()
            };
        }
        Err(ureq::Error::ConnectionFailed) => {
            out.conn_failed = true;
            out.error = if local {
                t.get("ai_local_down").replace("{base}", if base.is_empty() { "?" } else { base })
            } else {
                "ConnectionFailed: could not reach the server".to_string()
            };
        }
        Err(other) => {
            out.error = format!("Error: {other}");
        }
    }
    out
}

pub fn extract(data: &Value) -> Option<String> {
    let obj = data.as_object()?;
    let choices = obj.get("choices").and_then(Value::as_array)?;
    let choice = choices.first()?.as_object()?;
    let message = choice.get("message").and_then(Value::as_object);
    let message = match message {
        Some(m) => m.clone(),
        None => serde_json::Map::new(),
    };
    let mut content: Option<String> = match message.get("content") {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Object(o)) => o
            .get("text")
            .and_then(Value::as_str)
            .or_else(|| o.get("content").and_then(Value::as_str))
            .map(str::to_string)
            .or(Some(String::new())),
        Some(Value::Array(parts)) => {
            let mut s = String::new();
            for part in parts {
                match part {
                    Value::Object(p) => {
                        if let Some(text) = p.get("text").filter(|t| !t.is_null()) {
                            s.push_str(text.to_string().trim_matches('"'));
                        }
                    }
                    Value::String(p) => s.push_str(p),
                    _ => {}
                }
            }
            Some(s)
        }
        _ => None,
    };
    if content.as_deref().map(str::is_empty).unwrap_or(true) {
        content = message
            .get("reasoning_content")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| choice.get("text").and_then(Value::as_str).map(str::to_string));
    }
    let content = content?;
    let mut content = content.trim().to_string();
    let full = Regex::new(r"(?is)<(think|thinking|reasoning)\b[^>]*>.*?</(?:think|thinking|reasoning)\s*>").expect("regex");
    content = full.replace_all(&content, "").trim().to_string();
    let closing = Regex::new(r"(?is)</(?:think|thinking|reasoning)\s*>").expect("regex");
    if let Some(m) = closing.find(&content) {
        content = content[m.end()..].trim().to_string();
    } else {
        let tags = Regex::new(r"(?is)</?(?:think|thinking|reasoning)\b[^>]*>").expect("regex");
        content = tags.replace_all(&content, "").trim().to_string();
    }
    if content.is_empty() { None } else { Some(content) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_standard() {
        assert_eq!(extract(&json!({"choices": [{"message": {"content": "hello"}}]})), Some("hello".into()));
    }

    #[test]
    fn extract_think_strip() {
        assert_eq!(extract(&json!({"choices": [{"message": {"content": " thinkingsecret</think>  visible "}}]})), Some("visible".into()));
    }

    #[test]
    fn extract_closing_tag_leak() {
        assert_eq!(extract(&json!({"choices": [{"message": {"content": "inner</think> answer"}}]})), Some("answer".into()));
    }

    #[test]
    fn extract_list_content() {
        assert_eq!(extract(&json!({"choices": [{"message": {"content": [{"text": "a"}, "b"]}}]})), Some("ab".into()));
    }

    #[test]
    fn extract_dict_content() {
        assert_eq!(extract(&json!({"choices": [{"message": {"content": {"text": "hi"}}}]})), Some("hi".into()));
    }

    #[test]
    fn extract_bad_input() {
        assert_eq!(extract(&json!(null)), None);
        assert_eq!(extract(&json!({})), None);
        assert_eq!(extract(&json!({"choices": []})), None);
    }

    #[test]
    fn loopback_detection() {
        assert!(is_loopback("http://127.0.0.1:11434/v1"));
        assert!(!is_loopback("https://api.example.com/v1"));
        assert!(!is_loopback("http://0.0.0.0:8080"));
    }
}
