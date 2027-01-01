use crate::metrics::Sample;
#[derive(Default)]
pub struct History {
    pub cpu: Vec<u64>,
    pub ram: Vec<u64>,
    pub traffic: [Vec<u64>; 2],
    pub rate: Option<[u64; 2]>,
}
fn push(v: &mut Vec<u64>, n: u64) {
    if v.len() == 160 {
        v.remove(0);
    }
    v.push(n)
}
impl History {
    pub fn record(&mut self, old: &Sample, new: &Sample, interface: &str, seconds: f64) {
        if let Some(cpu) = new.cpu {
            push(&mut self.cpu, cpu as u64)
        }
        if new.total > 0 {
            push(&mut self.ram, new.used)
        }
        self.rate = old
            .nets
            .get(interface)
            .zip(new.nets.get(interface))
            .and_then(|(a, b)| {
                (seconds > 0. && a[0] <= b[0] && a[1] <= b[1])
                    .then(|| [0, 1].map(|i| ((b[i] - a[i]) as f64 / seconds) as u64))
            });
        if let Some(pair) = self.rate {
            for (v, n) in self.traffic.iter_mut().zip(pair) {
                push(v, n)
            }
        } else {
            self.traffic = Default::default()
        }
    }
}
