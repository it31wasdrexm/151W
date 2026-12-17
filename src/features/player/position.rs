//! Где сейчас трек: Soloist присылает отметку, остальное считаем сами.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::soloist::protocol::Position;

pub fn current(position: Position, duration_ms: u64) -> u64 {
    at(position, duration_ms, now_ms())
}

/// Ползунок отпустили: показываем новое место, не дожидаясь ответа.
pub fn moved_to(position_ms: u64, previous: Position) -> Position {
    Position {
        position_ms: position_ms as i64,
        timestamp_ms: now_ms(),
        speed: previous.speed,
    }
}

/// Часы сервера могут чуть спешить, поэтому отрицательное время не учитываем.
fn at(position: Position, duration_ms: u64, now_ms: i64) -> u64 {
    let elapsed = now_ms.saturating_sub(position.timestamp_ms).max(0) as f64;
    let current = position.position_ms as f64 + elapsed * position.speed;
    (current.max(0.0) as u64).min(duration_ms)
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_moves_only_while_playing() {
        let playing = Position {
            position_ms: 1000,
            timestamp_ms: 500,
            speed: 1.0,
        };
        let paused = Position {
            speed: 0.0,
            ..playing
        };
        assert_eq!(at(playing, 10_000, 2500), 3000);
        assert_eq!(at(paused, 10_000, 2500), 1000);
        assert_eq!(at(playing, 2000, 60_000), 2000);
        assert_eq!(at(playing, 10_000, 0), 1000);
    }
}
