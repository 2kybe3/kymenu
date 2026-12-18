use std::time::{Duration, Instant};

#[derive(Debug, Default)]
pub struct Repeat {
    state: Option<RepeatState>,
    config: Option<RepeatConfig>,
}

impl Repeat {
    pub fn get_repeat(&mut self) -> Option<xkeysym::KeyCode> {
        let remaining = self.until_next_repeat()?;

        if !remaining.is_zero() {
            return None;
        }

        let state = self.state.as_mut()?;
        state.last_repeat = Instant::now();

        Some(state.key)
    }

    pub fn until_next_repeat(&self) -> Option<Duration> {
        let (Some(config), Some(state)) = (&self.config, &self.state) else {
            return None;
        };

        let now = Instant::now();

        let delay = Duration::from_millis(config.delay as u64);
        let interval = Duration::from_secs_f64(1.0 / config.rate as f64);

        let initial_deadline = state.started_at + delay;
        let next_deadline = state.last_repeat + interval;

        let deadline = initial_deadline.max(next_deadline);

        Some(deadline.saturating_duration_since(now))
    }

    pub fn reset_state(&mut self) {
        self.state = None;
    }

    pub fn set_state(&mut self, key: xkeysym::KeyCode) {
        self.state = Some(RepeatState::new(key));
    }

    pub fn is_pressed(&self) -> bool {
        self.state.is_some()
    }

    pub fn set_config(&mut self, rate: u32, delay: u32) {
        self.config = Some(RepeatConfig::new(rate, delay));
    }
}

#[derive(Debug)]
pub struct RepeatState {
    key: xkeysym::KeyCode,
    started_at: Instant,
    last_repeat: Instant,
}

impl RepeatState {
    pub fn new(key: xkeysym::KeyCode) -> Self {
        Self {
            key,
            started_at: Instant::now(),
            last_repeat: Instant::now(),
        }
    }
}

#[derive(Debug)]
pub struct RepeatConfig {
    pub rate: u32,
    pub delay: u32,
}

impl RepeatConfig {
    pub fn new(rate: u32, delay: u32) -> Self {
        Self { rate, delay }
    }
}
