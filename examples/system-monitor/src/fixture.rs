// Fixed identities and counters keep recordings independent of the host.
use crate::metrics::*;
pub fn sample(n: u64) -> Sample {
    let wave =
        |i: u64| 44. + 26. * ((n + i) as f32 * 0.41).sin() + 12. * ((n * 3 + i) as f32).sin();
    let used = (12 << 30) + ((wave(2) as u64) << 26);
    Sample {
        cpu: Some(wave(0)),
        model: "Atlas / 8 logical cores".into(),
        mhz: 3600,
        cores: (0..8).map(|i| wave(i * 4)).collect(),
        used,
        free: (32 << 30) - used,
        total: 32 << 30,
        swap: 256 << 20,
        swap_total: 4 << 30,
        tasks: [
            "rust-analyzer",
            "cargo",
            "forge-agent",
            "terminal",
            "indexer",
            "postgres",
            "shell",
            "compositor",
            "worker",
            "editor",
            "browser",
            "build-cache",
            "sync",
            "scheduler",
            "audio",
            "logger",
            "renderer",
            "notebook",
        ]
        .iter()
        .enumerate()
        .map(|(i, name)| Task {
            id: (1200 + i as u32 * 37, 0),
            name: name.to_string(),
            cpu: wave(i as u64) / (i + 1) as f32,
            ram: (4096 << 20) / (i + 1) as u64,
        })
        .collect(),
        disks: vec![
            ("/".into(), 512 << 30, 180 << 30),
            ("/data".into(), 1024 << 30, 735 << 30),
        ],
        nets: ["eth0", "wlan0"]
            .into_iter()
            .enumerate()
            .map(|(i, name)| {
                (
                    name.into(),
                    [
                        (n * 12 + wave(1) as u64 / 3) << (20 - i),
                        (n * 10 + wave(3) as u64 / 4) << (20 - i),
                    ],
                )
            })
            .collect(),
        system: vec![
            "Demo Linux".into(),
            "6.12".into(),
            "workbench".into(),
            "2d 09h 17m".into(),
            format!("14:{:02}:{:02}", n / 60 % 60, n % 60),
        ],
        gpu: None,
    }
}
