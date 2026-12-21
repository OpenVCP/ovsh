use ovsh_core::{ModeState, ShellContext};
pub struct Session {
    pub context: ShellContext,
}
impl Session {
    pub fn new(profile: impl Into<String>, appliance: impl Into<String>) -> Self {
        Self {
            context: ShellContext {
                profile: profile.into(),
                appliance: appliance.into(),
                ..Default::default()
            },
        }
    }
    pub fn set_mode(&mut self, mode: ModeState) {
        self.context.mode = mode;
    }
}
