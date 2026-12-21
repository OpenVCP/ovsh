use serde::Serialize;
#[derive(Serialize)]
pub struct AuditEvent<'a> {
    pub command: &'a str,
    pub exit_code: i32,
}
pub fn encode(event: &AuditEvent<'_>) -> String {
    serde_json::to_string(event).unwrap_or_else(|_| "{\"error\":\"audit encoding failed\"}".into())
}
