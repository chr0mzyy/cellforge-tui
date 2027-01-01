use super::*;
use cellforge_terminal::{App, Event, Input, Update, input::KeyCode::*};
use unicode_segmentation::UnicodeSegmentation;
impl App for Monitor {
    fn animating(&self) -> bool {
        !self.paused
    }
    fn update(&mut self, event: Event) -> Update {
        let key = match event {
            Event::Quit => return Update::Quit,
            Event::Tick(now) => {
                if self.paused {
                    return Update::Idle;
                }
                let dt = now.saturating_sub(self.last);
                if dt >= Duration::from_secs(1) {
                    self.refresh(dt.as_secs_f64());
                    self.last = now;
                    self.phase = if self.config.reduced
                        || self.help
                        || self.details.is_some()
                        || self.data.cpu.is_none_or(|v| v as f64 == self.from)
                    {
                        1.
                    } else {
                        0.
                    };
                } else if self.phase < 1. {
                    self.phase =
                        cellforge_fx::Motion::at(dt, Duration::from_millis(220), false).smooth();
                } else {
                    return Update::Idle;
                }
                return Update::Draw;
            }
            Event::Input(Input::Key(k)) => k.code,
            _ => return Update::Idle,
        };
        if self.editing {
            match key {
                Esc => {
                    self.query.clear();
                    self.editing = false
                }
                Enter => self.editing = false,
                Backspace => {
                    if let Some((pos, _)) = self.query.grapheme_indices(true).next_back() {
                        self.query.truncate(pos)
                    }
                }
                Char(c) if !c.is_control() && self.query.len() < 128 => self.query.push(c),
                _ => return Update::Idle,
            }
            self.offset[2] = 0;
            self.reorder();
        } else if key == Char('q') {
            return Update::Quit;
        } else if self.help {
            self.help = false
        } else {
            match key {
                Char('?') => self.help = true,
                Char(' ') => self.paused = !self.paused,
                Char('t') => self.theme = (self.theme + 1) % self.themes.len(),
                Tab | BackTab | Char('1'..='6') => {
                    self.details = None;
                    self.panel = match key {
                        Tab => (self.panel + 1) % 6,
                        BackTab => (self.panel + 5) % 6,
                        Char(c) => c as usize - '1' as usize,
                        _ => unreachable!(),
                    }
                }
                Char('/') => {
                    self.details = None;
                    self.panel = 2;
                    self.editing = true
                }
                Esc => {
                    if self.details.take().is_none() {
                        self.query.clear();
                        self.reorder()
                    }
                }
                Char('s' | 'r') => {
                    self.panel = 2;
                    self.details = None;
                    if key == Char('s') {
                        self.sort = (self.sort + 1) % 4
                    } else {
                        self.reverse = !self.reverse
                    }
                    self.reorder()
                }
                Enter if self.panel == 2 => {
                    self.details = self
                        .rows
                        .get(self.offset[2])
                        .map(|&i| self.data.tasks[i].id)
                }
                Down | Up | Char('j' | 'k') if self.details.is_none() => {
                    let down = matches!(key, Down | Char('j'));
                    if self.panel == 4 {
                        let names: Vec<_> = self.data.nets.keys().collect();
                        if let Some(i) = names.iter().position(|k| **k == self.interface) {
                            let n = names.len();
                            if n < 2 {
                                return Update::Idle;
                            }
                            self.interface = names[(i + if down { 1 } else { n - 1 }) % n].clone();
                            self.history.traffic = Default::default();
                            self.history.rate = None;
                        }
                    } else {
                        let count = match self.panel {
                            0 => self.data.cores.len(),
                            3 => self.data.disks.len(),
                            _ => {
                                self.panel = 2;
                                self.rows.len()
                            }
                        };
                        let i = &mut self.offset[self.panel];
                        *i = if down {
                            (*i + 1).min(count.saturating_sub(1))
                        } else {
                            i.saturating_sub(1)
                        };
                    }
                }
                _ => return Update::Idle,
            }
        }
        Update::Draw
    }
}
