pub fn is_sensitive(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    ["password", "token", "secret", "auth login"]
        .iter()
        .any(|word| lower.contains(word))
}
pub struct History {
    entries: Vec<String>,
}
impl History {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
    pub fn add(&mut self, line: &str) {
        if !line.trim().is_empty() && !is_sensitive(line) {
            self.entries.push(line.into());
        }
    }
    pub fn entries(&self) -> &[String] {
        &self.entries
    }
}
impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}
