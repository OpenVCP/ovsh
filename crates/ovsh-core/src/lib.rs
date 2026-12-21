use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Null,
    Bool(bool),
    Integer(i64),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}

impl Value {
    pub fn as_string(&self) -> String {
        match self {
            Self::Null => "null".into(),
            Self::Bool(v) => v.to_string(),
            Self::Integer(v) => v.to_string(),
            Self::String(v) => v.clone(),
            Self::Array(v) => format!("{:?}", v),
            Self::Object(v) => format!("{:?}", v),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    Operational,
    Configuration,
    Maintenance,
    Recovery,
    Debug,
    Automation,
    Tenant,
}

#[derive(Clone, Debug, Default)]
pub struct ShellContext {
    pub profile: String,
    pub appliance: String,
    pub mode: ModeState,
    pub variables: BTreeMap<String, Value>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModeState {
    #[default]
    Operational,
    Configuration,
    Maintenance,
    Recovery,
    Debug,
    Automation,
    Tenant,
}

impl ModeState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Operational => "OPERATIONAL",
            Self::Configuration => "CONFIGURATION",
            Self::Maintenance => "MAINTENANCE",
            Self::Recovery => "RECOVERY",
            Self::Debug => "DEBUG",
            Self::Automation => "AUTOMATION",
            Self::Tenant => "TENANT",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandResult {
    pub output: String,
    pub exit_code: i32,
    pub should_exit: bool,
}
impl CommandResult {
    pub fn ok(output: impl Into<String>) -> Self {
        Self {
            output: output.into(),
            exit_code: 0,
            should_exit: false,
        }
    }
    pub fn exit() -> Self {
        Self {
            output: String::new(),
            exit_code: 0,
            should_exit: true,
        }
    }
    pub fn error(output: impl Into<String>) -> Self {
        Self {
            output: output.into(),
            exit_code: 1,
            should_exit: false,
        }
    }
}
