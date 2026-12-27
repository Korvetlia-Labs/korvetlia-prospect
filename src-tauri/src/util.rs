use chrono::Utc;
use uuid::Uuid;

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now() -> String {
    Utc::now().to_rfc3339()
}

pub fn opt_str(v: Option<String>) -> Option<String> {
    v.map(|s| if s.trim().is_empty() { None } else { Some(s) }).flatten()
}
