use super::*;
use cellforge_core::*;
use cellforge_terminal::{AppState, Render};
use cellforge_ui::{Paint, Panel, ProgressBar, Sparkline, Widget};
const HEAD: [&str; 6] = ["CPU", "Memory", "Processes", "Storage", "Network", "System"];
const HELP: [&str; 8] = [
    "1-6   CPU RAM Tasks Disk Net System",
    "Tab / Shift+Tab   Cycle panels",
    "j/k   Scroll cores, tasks or disks",
    "5 Network   j/k Select interface",
    "/ Filter    Enter Accept / details",
    "s Sort   r Reverse   Esc Clear/back",
    "t Theme     Space Pause / resume",
    "q Quit    Ctrl+C Quit    ? Close",
];
fn bytes(n: u64) -> String {
    let mut v = n as f64;
    for unit in ["B", "K", "M", "G", "T", "P", "E"] {
        if v < 1024. {
            return format!("{v:.1}{unit}");
        }
        v /= 1024.;
    }
    String::from("-")
}
fn ratio(a: u64, b: u64) -> f64 {
    if b == 0 { 0. } else { a as f64 / b as f64 }
}
struct Card<'a> {
    b: &'a mut Frame,
    r: Rect,
    plain: Style,
    hot: Style,
    muted: Style,
    ascii: bool,
}
impl Card<'_> {
    fn row(&self, i: u16) -> Rect {
        Rect(self.r.0, self.r.1.saturating_add(i), self.r.2, 1).intersect(self.r)
    }
    fn line(&mut self, i: u16, text: &str) {
        self.b.write(self.row(i), text, self.plain);
    }
    fn pair(&mut self, i: u16, name: &str, value: &str) {
        let Rect(x, y, w, h) = self.row(i);
        let label = 11.min(w);
        self.b.write(Rect(x, y, label, h), name, self.muted);
        self.b.write(
            Rect(x + label, y, w - label, h),
            if value.is_empty() { "n/a" } else { value },
            self.plain,
        );
    }
    fn chart(&mut self, i: u16, data: &[u64]) {
        Sparkline(data, self.ascii).draw(self.b, self.row(i), Paint(self.hot, self.hot))
    }
    fn bar(&mut self, i: u16, n: f64) {
        let style = |c| Style::new(c, c);
        ProgressBar(n).draw(
            self.b,
            self.row(i),
            Paint(style(self.muted.bg), style(self.hot.fg)),
        );
    }
}
impl Render for Monitor {
    fn render(&self, b: &mut Frame, _: &AppState) {
        let (name, t) = self.themes[self.theme];
        let Rect(_, _, w, h) = b.area();
        let base = Style::new(t.primary_text, t.background);
        let tag = Style::new(t.background, t.accent);
        let hot = Style::new(t.accent, t.surface);
        let plain = Style::new(t.primary_text, t.surface);
        let muted = Style::new(t.secondary_text, t.surface);
        b.fill(b.area(), base);
        let areas = layout::panels(Size(w, h), self.panel, self.help || self.details.is_some());
        if areas.is_empty() {
            b.write(b.area(), "Resize to 40 x 12", base);
            return;
        }
        let mode = if self.config.demo { "DEMO" } else { "LIVE" };
        let state = if self.paused { "PAUSED" } else { name };
        b.write(
            Rect(0, 0, w, 1),
            &format!(" CellForge Monitor   {mode} / {state} "),
            tag,
        );
        if w >= 80 {
            b.write(
                Rect(40, 0, w - 40, 1),
                "1 CPU  2 RAM  3 PID  4 FS  5 NET  6 SYS",
                base,
            );
        }
        for (id, r) in areas {
            let active = self.panel == id;
            let title = if self.help {
                " Shortcuts ".into()
            } else {
                format!(" {}  {} ", id + 1, HEAD[id])
            };
            Panel(&title, self.config.ascii).draw(
                b,
                r,
                Paint(
                    Style::new(if active { t.accent } else { t.borders }, t.surface),
                    if active { tag } else { muted },
                ),
            );
            let mut c = Card {
                b,
                r: r.inset(2, 1),
                plain,
                hot,
                muted: Style::new(
                    t.secondary_text,
                    cellforge_fx::blend(t.surface, t.secondary_text, 0.12),
                ),
                ascii: self.config.ascii,
            };
            if self.help {
                for (i, text) in HELP.iter().enumerate() {
                    c.line(i as u16, text)
                }
            } else {
                self.card(id, &mut c)
            }
        }
        let hint = if self.help {
            "Any key closes help".into()
        } else if self.editing {
            format!(" Find: {}_", self.query)
        } else if self.details.is_some() {
            " Esc Back to processes".into()
        } else {
            let pause = if self.paused {
                "Space Resume"
            } else {
                "Space Pause"
            };
            let keys = match self.panel {
                0 => "j/k Cores",
                2 => "/ Find  s Sort  Enter Info",
                3 => "j/k Disks",
                4 => "j/k Interface",
                _ => "1-6 Panels",
            };
            if w >= 80 {
                format!(" {keys}    Tab Cycle   t Theme   {pause}   ? Help   q Quit")
            } else {
                format!(" {keys}  ?  q")
            }
        };
        b.write(Rect(0, h - 1, w, 1), &hint, base);
    }
}
impl Monitor {
    fn card(&self, id: usize, c: &mut Card) {
        let d = &self.data;
        let pos = self.offset[id];
        match id {
            0 => {
                c.line(0, &d.model);
                let Some(cpu) = d.cpu else {
                    c.line(1, "Waiting for CPU sample");
                    return;
                };
                c.pair(
                    1,
                    "Load",
                    &format!(
                        "{cpu:.1}%   {}",
                        if d.mhz == 0 {
                            "".into()
                        } else {
                            format!("{} MHz", d.mhz)
                        }
                    ),
                );
                c.bar(
                    2,
                    cellforge_fx::lerp(self.from, cpu as f64, self.phase) / 100.,
                );
                c.chart(3, &self.history.cpu);
                let cols = (c.r.2 / 12).max(1);
                for (i, v) in d
                    .cores
                    .iter()
                    .enumerate()
                    .skip(pos)
                    .take(usize::from(c.r.3 - 4) * usize::from(cols))
                {
                    let k = (i - pos) as u16;
                    let mut area = c.row(4 + k / cols);
                    area.0 += k % cols * 12;
                    area.2 = 12;
                    c.b.write(
                        area,
                        &format!("{i:02} {v:5.1}%"),
                        if *v > 70. { c.hot } else { c.plain },
                    );
                }
            }
            1 => {
                if d.total == 0 {
                    c.line(0, "Memory unavailable");
                    return;
                }
                c.pair(0, "RAM", &format!("{} / {}", bytes(d.used), bytes(d.total)));
                c.bar(1, ratio(d.used, d.total));
                c.chart(2, &self.history.ram);
                c.pair(3, "Available", &bytes(d.free));
                c.pair(
                    5,
                    "Swap",
                    &format!("{} / {}", bytes(d.swap), bytes(d.swap_total)),
                );
                c.bar(6, ratio(d.swap, d.swap_total));
            }
            2 => self.tasks(c),
            3 => {
                if d.disks.is_empty() {
                    c.line(0, "No accessible filesystems")
                }
                for (i, (path, total, free)) in d
                    .disks
                    .iter()
                    .skip(pos)
                    .take((c.r.3 / 4) as usize)
                    .enumerate()
                {
                    let y = i as u16 * 4;
                    c.line(y, path);
                    if *total == 0 {
                        c.line(y + 1, "Capacity unavailable");
                        continue;
                    }
                    let used = total.saturating_sub(*free);
                    c.line(
                        y + 1,
                        &format!("{} used   {} free", bytes(used), bytes(*free)),
                    );
                    c.bar(y + 2, ratio(used, *total))
                }
            }
            4 => {
                let Some(pair) = d.nets.get(&self.interface) else {
                    c.line(0, "No visible interfaces");
                    return;
                };
                c.pair(0, "Interface", &self.interface);
                for i in [0, 1] {
                    let y = 1 + i as u16 * 3;
                    let rate = self
                        .history
                        .rate
                        .map(|p| format!("{}/s", bytes(p[i])))
                        .unwrap_or_else(|| "---".into());
                    c.pair(y, ["Download", "Upload"][i], &rate);
                    c.chart(y + 1, &self.history.traffic[i]);
                    c.pair(y + 2, "Total", &bytes(pair[i]))
                }
            }
            _ => {
                for (i, name) in ["OS", "Kernel", "Host", "Uptime", "Clock"]
                    .iter()
                    .enumerate()
                {
                    c.pair(i as u16, name, d.system.get(i).map_or("", String::as_str))
                }
                if let Some(gpu) = &d.gpu {
                    c.line(6, "NVIDIA / GPU 0");
                    c.line(7, gpu)
                } else {
                    c.line(6, "GPU off or unavailable")
                }
            }
        }
    }
    fn tasks(&self, c: &mut Card) {
        let d = &self.data;
        let cpu = |p: &Task| {
            if d.cpu.is_some() {
                format!("{:.1}", p.cpu)
            } else {
                "---".into()
            }
        };
        if let Some(id) = self.details {
            if let Some(p) = d.tasks.iter().find(|p| p.id == id) {
                c.line(0, &p.name);
                c.pair(2, "PID", &id.0.to_string());
                c.pair(3, "CPU %", &cpu(p));
                c.pair(4, "Resident", &bytes(p.ram))
            } else {
                c.line(0, "Process exited or unavailable")
            }
            return;
        }
        let sort = ["CPU", "RAM", "name", "PID"][self.sort];
        c.line(
            0,
            &format!(
                "{}  {}{}  /{}",
                self.rows.len(),
                sort,
                if self.reverse { " rev" } else { "" },
                self.query
            ),
        );
        let row = |c: &mut Card, y, left: &str, n: &str, style| {
            let mut r = c.row(y);
            c.b.fill(r, style);
            c.b.write(Rect(r.0, r.1, 26, r.3), left, style);
            r.0 += 26;
            r.2 -= 26;
            c.b.write(r, n, style);
        };
        row(c, 1, "      PID    CPU%     RAM", "NAME", c.hot);
        if self.rows.is_empty() {
            c.line(2, "No matching processes")
        }
        let cap = usize::from(c.r.3 - 2);
        let selected = self.offset[2];
        let start = selected
            .saturating_sub(cap / 2)
            .min(self.rows.len().saturating_sub(cap));
        for (i, &index) in self.rows.iter().skip(start).take(cap).enumerate() {
            let p = &d.tasks[index];
            row(
                c,
                i as u16 + 2,
                &format!("{:9} {:>7} {:>7}", p.id.0, cpu(p), bytes(p.ram)),
                &p.name,
                if i + start == selected {
                    Style::new(c.hot.fg, c.muted.bg)
                } else {
                    c.plain
                },
            );
        }
    }
}
