//! An elapsed-time animation that stops scheduling ticks while paused.
use cellforge_core::{Color, Frame, Rect, Style};
use cellforge_terminal::{App, AppState, Event, Input, Render, RuntimeConfig, Update, input, run};
use std::time::{Duration, Instant};

struct Stopwatch {
    accumulated: Duration,
    running_since: Option<Instant>,
}

impl Stopwatch {
    fn new(now: Instant) -> Self {
        Self {
            accumulated: Duration::ZERO,
            running_since: Some(now),
        }
    }

    fn elapsed_at(&self, now: Instant) -> Duration {
        self.accumulated
            + self
                .running_since
                .map_or(Duration::ZERO, |start| now.saturating_duration_since(start))
    }

    fn update_at(&mut self, event: Event, now: Instant) -> Update {
        match event {
            Event::Quit => Update::Quit,
            // A tick requests a redraw, not another interval of elapsed time.
            // Its payload includes all time since the runtime started.
            Event::Tick(_) if self.animating() => Update::Draw,
            Event::Input(Input::Key(key)) if key.kind == input::KeyEventKind::Press => {
                match key.code {
                    input::KeyCode::Char(' ') => {
                        if let Some(start) = self.running_since.take() {
                            self.accumulated += now.saturating_duration_since(start);
                        } else {
                            self.running_since = Some(now);
                        }
                        Update::Draw
                    }
                    input::KeyCode::Char('r' | 'R') => {
                        self.accumulated = Duration::ZERO;
                        if self.animating() {
                            self.running_since = Some(now);
                        }
                        Update::Draw
                    }
                    input::KeyCode::Char('q' | 'Q') => Update::Quit,
                    _ => Update::Idle,
                }
            }
            _ => Update::Idle,
        }
    }

    fn render_at(&self, frame: &mut Frame, now: Instant) {
        let elapsed = self.elapsed_at(now);
        let time = format!(
            "{:02}:{:02}.{:02}",
            elapsed.as_secs() / 60,
            elapsed.as_secs() % 60,
            elapsed.subsec_millis() / 10
        );
        let status = if self.animating() {
            "Running"
        } else {
            "Paused"
        };
        let style = Style::new(Color(120, 230, 220), Color(15, 20, 25));
        let area = frame.area();
        frame.fill(area, style);
        for (row, text) in [
            time.as_str(),
            status,
            "Space pause/resume | r reset | q quit",
        ]
        .into_iter()
        .take(usize::from(area.3))
        .enumerate()
        {
            frame.write(Rect(0, row as u16, area.2, 1), text, style);
        }
    }
}

impl App for Stopwatch {
    fn update(&mut self, event: Event) -> Update {
        self.update_at(event, Instant::now())
    }

    fn animating(&self) -> bool {
        self.running_since.is_some()
    }
}

impl Render for Stopwatch {
    fn render(&self, frame: &mut Frame, _: &AppState) {
        self.render_at(frame, Instant::now());
    }
}

fn main() -> std::io::Result<()> {
    run(
        &mut Stopwatch::new(Instant::now()),
        RuntimeConfig::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use cellforge_core::{Buffer, Size};

    fn key(code: char, kind: input::KeyEventKind) -> Event {
        Event::Input(Input::Key(input::KeyEvent::new_with_kind(
            input::KeyCode::Char(code),
            input::KeyModifiers::NONE,
            kind,
        )))
    }

    fn press(code: char) -> Event {
        key(code, input::KeyEventKind::Press)
    }

    #[test]
    fn pause_resume_excludes_idle_time_and_samples_key_events() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut app = Stopwatch::new(start);
        assert!(app.animating());
        assert!(app.update_at(Event::Tick(Duration::from_secs(600)), at(500)) == Update::Draw);
        assert_eq!(app.elapsed_at(at(500)), Duration::from_millis(500));

        // Pause between ticks: include the final 250 ms before the key press.
        assert!(app.update_at(press(' '), at(750)) == Update::Draw);
        assert!(!app.animating());
        assert!(app.update_at(Event::Tick(Duration::from_secs(601)), at(10_000)) == Update::Idle);
        assert_eq!(app.elapsed_at(at(10_000)), Duration::from_millis(750));

        assert!(app.update_at(press(' '), at(11_000)) == Update::Draw);
        assert!(app.animating());
        assert!(app.update_at(Event::Tick(Duration::from_secs(999)), at(11_125)) == Update::Draw);
        assert_eq!(app.elapsed_at(at(11_125)), Duration::from_millis(875));
        assert!(app.update_at(press(' '), at(12_500)) == Update::Draw);
        assert!(!app.animating());
        assert_eq!(app.elapsed_at(at(19_000)), Duration::from_millis(2250));

        assert!(app.update_at(press(' '), at(20_000)) == Update::Draw);
        assert_eq!(app.elapsed_at(at(20_500)), Duration::from_millis(2750));
    }

    #[test]
    fn reset_keeps_running_or_paused_state_and_quit_exits() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut app = Stopwatch::new(start);
        assert!(app.update_at(press('r'), at(1250)) == Update::Draw);
        assert!(app.animating());
        assert_eq!(app.elapsed_at(at(1500)), Duration::from_millis(250));

        assert!(app.update_at(press(' '), at(1600)) == Update::Draw);
        assert_eq!(app.elapsed_at(at(2000)), Duration::from_millis(350));
        assert!(app.update_at(press('r'), at(2000)) == Update::Draw);
        assert!(!app.animating());
        assert_eq!(app.elapsed_at(at(5000)), Duration::ZERO);

        assert!(app.update_at(press(' '), at(5000)) == Update::Draw);
        assert_eq!(app.elapsed_at(at(6000)), Duration::from_secs(1));
        assert!(app.update_at(press('q'), at(6000)) == Update::Quit);
        assert!(app.update_at(Event::Quit, at(6000)) == Update::Quit);
    }

    #[test]
    fn repeated_or_released_keys_do_not_change_state() {
        let start = Instant::now();
        let now = start + Duration::from_secs(1);
        let mut app = Stopwatch::new(start);
        for kind in [input::KeyEventKind::Repeat, input::KeyEventKind::Release] {
            for code in [' ', 'r', 'q'] {
                assert!(app.update_at(key(code, kind), now) == Update::Idle);
            }
        }
        assert!(app.animating());
        assert_eq!(app.elapsed_at(now), Duration::from_secs(1));
    }

    #[test]
    fn display_shows_elapsed_time_status_controls_and_fits_tiny_buffers() {
        let start = Instant::now();
        let now = start + Duration::from_millis(65_432);
        let mut app = Stopwatch::new(start);
        let mut frame = Buffer::new(Size(40, 3));
        app.render_at(&mut frame, now);
        let snapshot = frame.snapshot();
        let lines: Vec<_> = snapshot.lines().map(str::trim_end).collect();
        assert_eq!(
            lines,
            [
                "01:05.43",
                "Running",
                "Space pause/resume | r reset | q quit"
            ]
        );

        assert!(app.update_at(press(' '), now) == Update::Draw);
        app.render_at(&mut frame, now + Duration::from_secs(100));
        let snapshot = frame.snapshot();
        let lines: Vec<_> = snapshot.lines().map(str::trim_end).collect();
        assert_eq!(
            lines,
            [
                "01:05.43",
                "Paused",
                "Space pause/resume | r reset | q quit"
            ]
        );

        for size in [Size(0, 0), Size(0, 1), Size(1, 0), Size(1, 1), Size(8, 2)] {
            let mut buffer = Buffer::new(size);
            app.render_at(&mut buffer, now);
            for line in buffer.snapshot().lines() {
                assert!(line.len() <= usize::from(size.0));
            }
        }
    }
}
