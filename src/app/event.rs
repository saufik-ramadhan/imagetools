//! Event handling for user input and application events

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;
use tokio::sync::mpsc;

/// Application events triggered by user input
#[derive(Debug, Clone)]
pub enum AppEvent {
    Tick,
    Key(KeyEvent),
    Resize(u16, u16),
    Quit,
}

/// Event sender for async event broadcasting
pub type EventSender = mpsc::UnboundedSender<AppEvent>;

/// Event receiver for async event handling
pub type EventReceiver = mpsc::UnboundedReceiver<AppEvent>;

/// Create an event channel
pub fn create_event_channel() -> (EventSender, EventReceiver) {
    mpsc::unbounded_channel()
}

/// Start the event listener task
///
/// Spawns a tokio task that listens for terminal events and sends them to the channel.
pub fn spawn_event_listener(tx: EventSender) -> tokio::task::JoinHandle<anyhow::Result<()>> {
    tokio::spawn(async move {
        use crossterm::event::{self, Event};

        let tick_rate = Duration::from_millis(250);
        let mut last_tick = std::time::Instant::now();

        loop {
            let timeout = tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or_else(|| Duration::from_secs(0));

            if crossterm::event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) => {
                        if tx.send(AppEvent::Key(key)).is_err() {
                            break;
                        }
                    }
                    Event::Resize(width, height) => {
                        if tx.send(AppEvent::Resize(width, height)).is_err() {
                            break;
                        }
                    }
                    _ => {}
                }
            }

            if last_tick.elapsed() >= tick_rate {
                if tx.send(AppEvent::Tick).is_err() {
                    break;
                }
                last_tick = std::time::Instant::now();
            }
        }

        Ok(())
    })
}

/// Check if a key is the quit key (Esc or Ctrl+C)
pub fn is_quit_key(key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Esc => true,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => true,
        _ => false,
    }
}

/// Check if a key is the exit/back key
pub fn is_back_key(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Esc | KeyCode::Backspace)
}

/// Check if a key is navigation up
pub fn is_up_key(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Up | KeyCode::Char('k') if key.modifiers.is_empty())
}

/// Check if a key is navigation down
pub fn is_down_key(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Down | KeyCode::Char('j') if key.modifiers.is_empty())
}

/// Check if a key is navigation left
pub fn is_left_key(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Left | KeyCode::Char('h') if key.modifiers.is_empty())
}

/// Check if a key is navigation right
pub fn is_right_key(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Right | KeyCode::Char('l') if key.modifiers.is_empty())
}

/// Check if a key is confirm/enter
pub fn is_confirm_key(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Enter | KeyCode::Char(' ') if key.modifiers.is_empty())
}
