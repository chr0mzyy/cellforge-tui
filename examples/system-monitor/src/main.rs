//! Read-only system dashboard using the CellForge runtime.
#![forbid(unsafe_code)]
mod fixture;
mod history;
mod input;
mod layout;
mod metrics;
#[cfg(test)]
mod tests;
mod view;
use cellforge_terminal::{RuntimeConfig, run};
use cellforge_themes::{BUILTINS, Theme, parse};
use history::History;
use metrics::*;
use std::time::Duration;
#[derive(Default)]
struct Config {
    ascii: bool,
    reduced: bool,
    demo: bool,
}
#[derive(Default)]
struct Monitor {
    config: Config,
    live: Option<Live>,
    data: Sample,
    history: History,
    themes: Vec<(&'static str, Theme)>,
    theme: usize,
    panel: usize,
    offset: [usize; 6],
    interface: String,
    paused: bool,
    help: bool,
    query: String,
    editing: bool,
    details: Option<Id>,
    sort: usize,
    reverse: bool,
    rows: Vec<usize>,
    last: Duration,
    n: u64,
    from: f64,
    phase: f64,
}
impl Monitor {
    fn new(config: Config) -> Result<Self, Box<dyn std::error::Error>> {
        let mut app = Self {
            config,
            ..Default::default()
        };
        for (name, src) in BUILTINS {
            app.themes.push((name, parse(src)?))
        }
        if app.config.demo {
            for _ in 0..96 {
                app.refresh(1.)
            }
        } else {
            app.live = Some(Live::new()?);
            app.refresh(1.)
        }
        app.phase = 1.;
        Ok(app)
    }
    fn refresh(&mut self, secs: f64) {
        let next = match &mut self.live {
            Some(live) => live.sample(),
            None => fixture::sample(self.n),
        };
        self.n += 1;
        if !next.nets.contains_key(&self.interface) {
            self.interface = next
                .nets
                .iter()
                .max_by_key(|(_, p)| p[0].saturating_add(p[1]))
                .map(|(k, _)| k.clone())
                .unwrap_or_default();
            self.history.traffic = Default::default();
        }
        self.history
            .record(&self.data, &next, &self.interface, secs);
        self.from = self.data.cpu.or(next.cpu).unwrap_or_default() as f64;
        // Preserve the highlighted process across CPU reordering and PID reuse.
        let selected = self
            .rows
            .get(self.offset[2])
            .map(|&i| self.data.tasks[i].id);
        self.data = next;
        self.reorder();
        if self.panel == 2
            && let Some(id) = selected
            && let Some(pos) = self.rows.iter().position(|&i| self.data.tasks[i].id == id)
        {
            self.offset[2] = pos;
        }
        self.offset[0] = self.offset[0].min(self.data.cores.len().saturating_sub(1));
        self.offset[3] = self.offset[3].min(self.data.disks.len().saturating_sub(1));
    }
    fn reorder(&mut self) {
        let q = self.query.to_lowercase();
        let tasks = &self.data.tasks;
        self.rows = (0..tasks.len())
            .filter(|&i| {
                q.is_empty()
                    || tasks[i].name.to_lowercase().contains(&q)
                    || tasks[i].id.0.to_string().contains(&q)
            })
            .collect();
        let exact_pid = q.parse::<u32>().ok();
        self.rows.sort_unstable_by(|&i, &j| {
            let (a, b) = (&tasks[i], &tasks[j]);
            let ord = match self.sort {
                0 => b.cpu.total_cmp(&a.cpu),
                1 => b.ram.cmp(&a.ram),
                2 => a.name.cmp(&b.name),
                _ => a.id.cmp(&b.id),
            }
            .then(a.id.cmp(&b.id));
            let order = if self.reverse { ord.reverse() } else { ord };
            (Some(b.id.0) == exact_pid)
                .cmp(&(Some(a.id.0) == exact_pid))
                .then(order)
        });
        self.offset[2] = self.offset[2].min(self.rows.len().saturating_sub(1));
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::default();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--ascii" => config.ascii = true,
            "--demo" => config.demo = true,
            "--reduced-motion" => config.reduced = true,
            "-h" | "--help" => {
                println!("cellforge-monitor [--demo] [--ascii] [--reduced-motion]");
                return Ok(());
            }
            _ => return Err(format!("Unknown option {arg}").into()),
        }
    }
    run(
        &mut Monitor::new(config)?,
        RuntimeConfig {
            fps: 30,
            ..Default::default()
        },
    )?;
    Ok(())
}
