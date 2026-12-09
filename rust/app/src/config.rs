//! Configuration: config.json keys, defaults and coercion rules.

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

pub const MAX_SIZE_INDEX: i64 = 3;
pub const MAX_COLOR_INDEX: i64 = 8;
pub const LANGUAGES: [&str; 3] = ["ru", "uk", "en"];
pub const AI_MODES: [&str; 2] = ["cloud", "local"];
pub const ACCESSORIES: [&str; 3] = ["none", "hat", "bow"];

pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

pub fn user_config_dir() -> PathBuf {
    if cfg!(windows)
        && let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("Clawd");
        }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(xdg).join("clawd");
    }
    if let Some(home) = home_dir()
        && home.is_absolute() {
            return home.join(".config").join("clawd");
        }
    app_dir()
}

fn cli_config_path() -> String {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    for (i, arg) in argv.iter().enumerate() {
        if arg == "--config" && i + 1 < argv.len() {
            return argv[i + 1].clone();
        }
        if let Some(rest) = arg.strip_prefix("--config=") {
            return rest.to_string();
        }
    }
    String::new()
}

fn resolve_config_path() -> PathBuf {
    let explicit = {
        let cli = cli_config_path();
        if !cli.is_empty() {
            cli
        } else {
            let a = std::env::var("CLAWD_CONFIG").unwrap_or_default();
            if a.trim().is_empty() {
                std::env::var("CLAWD_CONFIG_FILE").unwrap_or_default()
            } else {
                a
            }
        }
    };
    let explicit = explicit.trim().to_string();
    if !explicit.is_empty() {
        let p = PathBuf::from(&explicit);
        if p.is_absolute() {
            return p;
        }
        return app_dir().join(p);
    }
    let legacy = app_dir().join("config.json");
    if legacy.exists() {
        return legacy;
    }
    user_config_dir().join("config.json")
}

fn resolve_error_log_path(config_path: &Path) -> PathBuf {
    let base = config_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(app_dir);
    base.join("clawd-error.log")
}

pub fn get_config_path() -> PathBuf {
    resolve_config_path()
}

pub fn get_error_log_path(config_path: &Path) -> PathBuf {
    resolve_error_log_path(config_path)
}

pub fn defaults() -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("ai_enabled".into(), json!(true));
    m.insert("ai_mode".into(), json!("cloud"));
    m.insert("ai_base_url".into(), json!(""));
    m.insert("ai_key".into(), json!(""));
    m.insert("ai_model".into(), json!(""));
    m.insert("ai_local_base_url".into(), json!("http://127.0.0.1:11434/v1"));
    m.insert("ai_local_key".into(), json!("ollama"));
    m.insert("ai_local_model".into(), json!("gemma4-e2b-local"));
    m.insert("ai_persona".into(), json!(""));
    m.insert("ai_timeout".into(), json!(120));
    m.insert("ai_max_tokens".into(), json!(220));
    m.insert("ai_temperature".into(), json!(0.9));
    m.insert("ai_thought_interval".into(), json!(40));
    m.insert("ai_persona_override".into(), json!(""));
    m.insert("ai_history".into(), json!([]));
    m.insert("ai_thoughts".into(), json!(true));
    m.insert("size".into(), json!(1));
    m.insert("color".into(), json!(0));
    m.insert("accessory".into(), json!("none"));
    m.insert("affection".into(), json!(50));
    m.insert("opacity".into(), json!(1.0));
    m.insert("click_through".into(), json!(false));
    m.insert("autostart".into(), json!(false));
    m.insert("mute".into(), json!(false));
    m.insert("update_check".into(), json!(false));
    m.insert("gravity".into(), json!(false));
    m.insert("wander".into(), json!(true));
    m.insert("phrases".into(), json!(true));
    m.insert("playful".into(), json!(true));
    m.insert("hop".into(), json!(true));
    m.insert("lang".into(), json!("ru"));
    m.insert("sleep_seconds".into(), json!(180));
    m.insert("pos_x".into(), Value::Null);
    m.insert("pos_y".into(), Value::Null);
    m
}

fn env_keys() -> [(&'static str, &'static str); 3] {
    [
        ("ai_base_url", "CLAWD_AI_BASE_URL"),
        ("ai_key", "CLAWD_AI_KEY"),
        ("ai_model", "CLAWD_AI_MODEL"),
    ]
}

/// Runtime config that remembers which values came from the environment.
#[derive(Debug, Clone, Default)]
pub struct Config {
    pub values: Map<String, Value>,
    pub env_overrides: HashSet<String>,
    pub file_values: Map<String, Value>,
}

impl Config {
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.values.get(key)
    }
    pub fn get_str(&self, key: &str) -> String {
        match self.values.get(key) {
            Some(Value::String(s)) => s.clone(),
            Some(v) if !v.is_null() => v.to_string(),
            _ => String::new(),
        }
    }
    pub fn get_i64(&self, key: &str) -> i64 {
        match self.values.get(key) {
            Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
            Some(Value::String(s)) => s.trim().parse().unwrap_or(0),
            _ => 0,
        }
    }
    pub fn get_f64(&self, key: &str) -> f64 {
        match self.values.get(key) {
            Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
            Some(Value::String(s)) => s.trim().parse().unwrap_or(0.0),
            _ => 0.0,
        }
    }
    pub fn get_bool(&self, key: &str) -> bool {
        as_bool(self.values.get(key), false)
    }
    pub fn set(&mut self, key: &str, value: Value) {
        self.values.insert(key.to_string(), value);
    }
    pub fn set_user_value(&mut self, key: &str, value: Value) {
        self.values.insert(key.to_string(), value);
        self.env_overrides.remove(key);
        self.file_values.remove(key);
    }
}

pub fn as_bool(value: Option<&Value>, default: bool) -> bool {
    match value {
        None | Some(Value::Null) => default,
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => {
            let t = s.trim().to_lowercase();
            match t.as_str() {
                "1" | "true" | "yes" | "on" => true,
                "0" | "false" | "no" | "off" | "" => false,
                _ => default,
            }
        }
        Some(Value::Number(n)) => n.as_f64().map(|f| f != 0.0).unwrap_or(default),
        _ => default,
    }
}

pub fn as_int(value: Option<&Value>, default: i64, low: i64, high: i64) -> i64 {
    let number = match value {
        Some(Value::Bool(_)) => return default,
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => s.trim().parse::<f64>().ok(),
        _ => None,
    };
    let Some(n) = number else { return default };
    if !n.is_finite() {
        return default;
    }
    // Mirror int(float(x)) truncation; the cast saturates, and the
    // clamp below then gives the same value a big-int cast would.
    let mut n = n.trunc() as i64;
    if n < low { n = low; }
    if n > high { n = high; }
    n
}

pub fn as_str(value: Option<&Value>, default: &str, limit: usize) -> String {
    let s = match value {
        None | Some(Value::Null) => return default.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.to_string(),
    };
    let trimmed = s.trim();
    let mut out = String::new();
    for (count, ch) in trimmed.chars().enumerate() {
        if count >= limit {
            break;
        }
        out.push(ch);
    }
    out
}

pub fn as_float(value: Option<&Value>, default: f64, low: f64, high: f64) -> f64 {
    let number = match value {
        Some(Value::Bool(_)) => return default,
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s)) => s.trim().parse::<f64>().ok(),
        _ => None,
    };
    let Some(n) = number else { return default };
    if !n.is_finite() {
        return default;
    }
    n.clamp(low, high)
}

fn as_choice(value: Option<&Value>, choices: &[&str], default: &str) -> String {
    let v = as_str(value, default, 2000);
    if choices.contains(&v.as_str()) { v } else { default.to_string() }
}

fn as_coord(value: Option<&Value>) -> Option<i64> {
    match value {
        None | Some(Value::Null) => None,
        Some(Value::Bool(_)) => None,
        Some(Value::Number(n)) => n.as_f64().filter(|f| f.is_finite()).map(|f| f.round() as i64),
        Some(Value::String(s)) => s.trim().parse::<f64>().ok().filter(|f| f.is_finite()).map(|f| f.round() as i64),
        _ => None,
    }
}

fn as_history(value: Option<&Value>) -> Value {
    let Some(Value::Array(items)) = value else {
        return json!([]);
    };
    let start = items.len().saturating_sub(12);
    let mut out = Vec::new();
    for item in &items[start..] {
        let Value::Object(obj) = item else { continue };
        let role = obj.get("role").and_then(Value::as_str).unwrap_or("");
        let content = obj.get("content").and_then(Value::as_str).unwrap_or("");
        if (role == "user" || role == "assistant") && !content.trim().is_empty() {
            let mut m = Map::new();
            m.insert("role".into(), json!(role));
            m.insert("content".into(), json!(content.chars().take(1000).collect::<String>()));
            out.push(Value::Object(m));
        }
    }
    Value::Array(out)
}

pub fn coerce(raw: &Value) -> Map<String, Value> {
    let d = defaults();
    let mut data = d.clone();
    if let Value::Object(obj) = raw {
        for (k, v) in obj {
            data.insert(k.clone(), v.clone());
        }
    }
    let mut out = Map::new();
    let mut put = |k: &str, v: Value| out.insert(k.to_string(), v);
    let get = |k: &str| data.get(k);
    put("ai_enabled", json!(as_bool(get("ai_enabled"), true)));
    put("ai_mode", json!(as_choice(get("ai_mode"), &AI_MODES, "cloud")));
    put("ai_base_url", json!(as_str(get("ai_base_url"), "", 500)));
    put("ai_key", json!(as_str(get("ai_key"), "", 500)));
    put("ai_model", json!(as_str(get("ai_model"), "", 200)));
    put("ai_local_base_url", json!(as_str(get("ai_local_base_url"), "http://127.0.0.1:11434/v1", 500)));
    put("ai_local_key", json!(as_str(get("ai_local_key"), "ollama", 500)));
    put("ai_local_model", json!(as_str(get("ai_local_model"), "gemma4-e2b-local", 200)));
    put("ai_persona", json!(as_str(get("ai_persona"), "", 4000)));
    put("ai_timeout", json!(as_int(get("ai_timeout"), 120, 10, 600)));
    put("ai_max_tokens", json!(as_int(get("ai_max_tokens"), 220, 16, 4096)));
    put("ai_temperature", json!(as_float(get("ai_temperature"), 0.9, 0.0, 2.0)));
    put("ai_thought_interval", json!(as_int(get("ai_thought_interval"), 40, 5, 720)));
    put("ai_persona_override", json!(as_str(get("ai_persona_override"), "", 4000)));
    put("ai_history", as_history(get("ai_history")));
    put("ai_thoughts", json!(as_bool(get("ai_thoughts"), true)));
    put("size", json!(as_int(get("size"), 1, 0, MAX_SIZE_INDEX)));
    put("color", json!(as_int(get("color"), 0, 0, MAX_COLOR_INDEX)));
    put("accessory", json!(as_choice(get("accessory"), &ACCESSORIES, "none")));
    put("affection", json!(as_int(get("affection"), 50, 0, 100)));
    put("opacity", json!(as_float(get("opacity"), 1.0, 0.2, 1.0)));
    put("click_through", json!(as_bool(get("click_through"), false)));
    put("autostart", json!(as_bool(get("autostart"), false)));
    put("mute", json!(as_bool(get("mute"), false)));
    put("update_check", json!(as_bool(get("update_check"), false)));
    put("gravity", json!(as_bool(get("gravity"), false)));
    put("wander", json!(as_bool(get("wander"), true)));
    put("phrases", json!(as_bool(get("phrases"), true)));
    put("playful", json!(as_bool(get("playful"), true)));
    put("hop", json!(as_bool(get("hop"), true)));
    put("lang", json!(as_choice(get("lang"), &LANGUAGES, "ru")));
    put("sleep_seconds", json!(as_int(get("sleep_seconds"), 180, 0, 86400)));
    put("pos_x", as_coord(get("pos_x")).map(|v| json!(v)).unwrap_or(Value::Null));
    put("pos_y", as_coord(get("pos_y")).map(|v| json!(v)).unwrap_or(Value::Null));
    out
}

pub fn parse_env_value(raw: &str) -> String {
    let value = raw.trim();
    let chars: Vec<char> = value.chars().collect();
    if chars.len() >= 2 && chars[0] == chars[chars.len() - 1] && (chars[0] == '\'' || chars[0] == '"') {
        return chars[1..chars.len() - 1].iter().collect();
    }
    let mut value = value.to_string();
    if let Some(pos) = value.find(" #") {
        value = value[..pos].trim().to_string();
    }
    value
}

fn load_env(config_path: &Path) -> Map<String, Value> {
    let mut values = Map::new();
    let mut candidates: Vec<PathBuf> = Vec::new();
    for dir in [config_path.parent().map(Path::to_path_buf), Some(user_config_dir()), Some(app_dir())].into_iter().flatten() {
        let p = dir.join(".env");
        if !candidates.contains(&p) {
            candidates.push(p);
        }
    }
    for path in candidates {
        let Ok(content) = fs::read_to_string(&path) else { continue };
        for raw in content.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') || !line.contains('=') {
                continue;
            }
            let (mut key, value) = line.split_once('=').unwrap();
            key = key.trim();
            let key = key.strip_prefix("export ").map(str::trim).unwrap_or(key);
            values.insert(key.to_string(), json!(parse_env_value(value)));
        }
    }
    for (key, value) in std::env::vars() {
        if key.starts_with("CLAWD_") {
            values.insert(key, json!(value));
        }
    }
    values
}

pub fn load_config(config_path: &Path) -> Config {
    let mut file_values = Map::new();
    if let Ok(content) = fs::read_to_string(config_path)
        && let Ok(Value::Object(obj)) = serde_json::from_str::<Value>(&content) {
            file_values = obj;
        }
    let d = defaults();
    let mut data = d.clone();
    for (k, v) in &file_values {
        if d.contains_key(k) {
            data.insert(k.clone(), v.clone());
        }
    }
    let mut env_overrides = HashSet::new();
    let env = load_env(config_path);
    for (config_key, env_key) in env_keys() {
        let value = as_str(env.get(env_key), "", 500);
        if !value.is_empty() {
            data.insert(config_key.to_string(), json!(value));
            env_overrides.insert(config_key.to_string());
        }
    }
    let raw = Value::Object(data);
    Config { values: coerce(&raw), env_overrides, file_values }
}

fn log_save_error(config_path: &Path, exc: &str) {
    let path = resolve_error_log_path(config_path);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "config save failed: {exc}");
    }
}

fn write_atomic(payload: &Value, target: &Path) -> std::io::Result<()> {
    let directory = target.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    let _ = fs::create_dir_all(&directory);
    let tmp = directory.join(format!(".config-{}.tmp", std::process::id()));
    let text = serde_json::to_string_pretty(payload).unwrap_or_default();
    fs::write(&tmp, text)?;
    fs::rename(&tmp, target)?;
    Ok(())
}

pub fn save_config(config: &Config, config_path: &mut PathBuf) {
    let mut payload = config.values.clone();
    for key in &config.env_overrides {
        match config.file_values.get(key) {
            None => { payload.remove(key); }
            Some(file_value) => {
                let a = as_str(Some(file_value), "", usize::MAX).trim().to_string();
                let b = as_str(config.values.get(key), "", usize::MAX).trim().to_string();
                if a == b {
                    payload.remove(key);
                } else {
                    payload.insert(key.clone(), file_value.clone());
                }
            }
        }
    }
    let coerced = coerce(&Value::Object(payload.clone()));
    let mut final_payload = coerced;
    let mut unknown = Map::new();
    for (k, v) in &config.file_values {
        if !defaults().contains_key(k) {
            unknown.insert(k.clone(), v.clone());
        }
    }
    for (k, v) in &payload {
        if !defaults().contains_key(k) {
            unknown.insert(k.clone(), v.clone());
        }
    }
    for (k, v) in unknown {
        final_payload.insert(k, v);
    }
    let value = Value::Object(final_payload);
    if let Err(exc) = write_atomic(&value, config_path) {
        if exc.kind() == std::io::ErrorKind::PermissionDenied {
            let fallback_dir = user_config_dir();
            let current_dir = config_path.parent().map(Path::to_path_buf).unwrap_or_default();
            if fallback_dir != current_dir {
                let fallback_path = fallback_dir.join("config.json");
                let _ = write_atomic(&value, &fallback_path);
                *config_path = fallback_path;
                return;
            }
        }
        log_save_error(config_path, &exc.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coerce_bool_int_choice() {
        let c = coerce(&json!({"size": 99, "color": -3, "lang": "xx", "ai_timeout": "abc", "gravity": "yes", "wander": 0}));
        assert_eq!(c["size"], json!(3));
        assert_eq!(c["color"], json!(0));
        assert_eq!(c["lang"], json!("ru"));
        assert_eq!(c["ai_timeout"], json!(120));
        assert_eq!(c["gravity"], json!(true));
        assert_eq!(c["wander"], json!(false));
    }

    #[test]
    fn coerce_history_and_coord() {
        let c = coerce(&json!({
            "ai_history": [{"role": "user", "content": "hi"}, {"role": "x", "content": "bad"}, {"role": "assistant", "content": ""}],
            "pos_x": "12.6",
            "pos_y": f64::INFINITY,
        }));
        assert_eq!(c["ai_history"], json!([{"role": "user", "content": "hi"}]));
        assert_eq!(c["pos_x"], json!(13));
        assert_eq!(c["pos_y"], Value::Null);
    }

    #[test]
    fn parse_env_value_cases() {
        assert_eq!(parse_env_value("value # comment"), "value");
        assert_eq!(parse_env_value("\"quoted # not comment\""), "quoted # not comment");
        assert_eq!(parse_env_value("'single'"), "single");
        assert_eq!(parse_env_value("\"\"double\"\""), "\"double\"");
    }

    #[test]
    fn hop_defaults_true() {
        assert_eq!(defaults().get("hop"), Some(&json!(true)));
        let c = coerce(&json!({"hop": 0}));
        assert_eq!(c["hop"], json!(false));
    }

    #[test]
    fn playful_defaults_true() {
        assert_eq!(defaults().get("playful"), Some(&json!(true)));
        let c = coerce(&json!({"playful": 0}));
        assert_eq!(c["playful"], json!(false));
    }

    #[test]
    fn new_fields() {
        let c = coerce(&json!({"ai_temperature": 5, "ai_thought_interval": 3, "opacity": 2, "accessory": "bow", "affection": 150}));
        assert_eq!(c["ai_temperature"], json!(2.0));
        assert_eq!(c["ai_thought_interval"], json!(5));
        assert_eq!(c["opacity"], json!(1.0));
        assert_eq!(c["accessory"], json!("bow"));
        assert_eq!(c["affection"], json!(100));
    }
}
