use chrono::Utc;
use uuid::Uuid;

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now() -> String {
    Utc::now().to_rfc3339()
}

pub fn opt_str(v: Option<String>) -> Option<String> {
    v.filter(|s| !s.trim().is_empty())
}
