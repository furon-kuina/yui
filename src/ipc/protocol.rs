use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcEvent {
    #[serde(default)]
    pub agent: Option<String>,
    pub event: String,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
}

impl IpcEvent {
    pub fn state_change(agent: &str, state: &str, message: Option<String>) -> Self {
        Self {
            agent: Some(agent.into()),
            event: "state_change".into(),
            state: Some(state.into()),
            message,
            level: None,
        }
    }

    pub fn agent_start(agent: &str) -> Self {
        Self {
            agent: Some(agent.into()),
            event: "agent_start".into(),
            state: None,
            message: None,
            level: None,
        }
    }

    pub fn agent_stop(agent: &str) -> Self {
        Self {
            agent: Some(agent.into()),
            event: "agent_stop".into(),
            state: None,
            message: None,
            level: None,
        }
    }

    pub fn notification(message: &str, level: &str) -> Self {
        Self {
            agent: None,
            event: "notification".into(),
            state: None,
            message: Some(message.into()),
            level: Some(level.into()),
        }
    }
}
