use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentState {
    Idle,
    Thinking,
    Working,
    Waiting,
    Completed,
}

impl AgentState {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "idle" => Some(Self::Idle),
            "thinking" => Some(Self::Thinking),
            "working" => Some(Self::Working),
            "waiting" => Some(Self::Waiting),
            "completed" => Some(Self::Completed),
            _ => None,
        }
    }

    pub fn should_walk(&self) -> bool {
        matches!(self, Self::Idle)
    }

    pub fn label(&self) -> &str {
        match self {
            Self::Idle => "idle",
            Self::Thinking => "thinking...",
            Self::Working => "working!",
            Self::Waiting => "waiting",
            Self::Completed => "done!",
        }
    }

    pub fn color(&self) -> [f32; 3] {
        match self {
            Self::Idle => [0.4, 0.7, 1.0],
            Self::Thinking => [1.0, 0.85, 0.3],
            Self::Working => [0.3, 1.0, 0.5],
            Self::Waiting => [1.0, 0.6, 0.3],
            Self::Completed => [0.5, 1.0, 0.8],
        }
    }
}

pub struct StateManager {
    current_state: AgentState,
    active_agents: HashSet<String>,
}

impl StateManager {
    pub fn new() -> Self {
        Self {
            current_state: AgentState::Idle,
            active_agents: HashSet::new(),
        }
    }

    pub fn state(&self) -> AgentState {
        self.current_state
    }

    pub fn set_state(&mut self, state: AgentState) {
        self.current_state = state;
    }

    pub fn add_agent(&mut self, name: String) {
        self.active_agents.insert(name);
    }

    pub fn remove_agent(&mut self, name: &str) {
        self.active_agents.remove(name);
    }

    pub fn has_active_agents(&self) -> bool {
        !self.active_agents.is_empty()
    }
}
