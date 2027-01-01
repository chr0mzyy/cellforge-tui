use std::collections::BTreeMap;
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

pub type Id = (u32, u64);
#[derive(Default)]
pub struct Task {
    pub id: Id,
    pub name: String,
    pub cpu: f32,
    pub ram: u64,
}
#[derive(Default)]
pub struct Sample {
    pub cpu: Option<f32>,
    pub model: String,
    pub mhz: u64,
    pub cores: Vec<f32>,
    pub used: u64,
    pub free: u64,
    pub total: u64,
    pub swap: u64,
    pub swap_total: u64,
    pub tasks: Vec<Task>,
    pub disks: Vec<(String, u64, u64)>,
    pub nets: BTreeMap<String, [u64; 2]>,
    pub system: Vec<String>,
    pub gpu: Option<String>,
}
pub struct Live {
    sys: System,
    disks: Option<Disks>,
    nets: Option<Networks>,
    warm: bool,
    #[cfg(feature = "gpu")]
    nvml: Option<nvml_wrapper::Nvml>,
}
impl Live {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            sys: System::new()?,
            disks: Disks::new().ok(),
            nets: Networks::new().ok(),
            warm: false,
            #[cfg(feature = "gpu")]
            nvml: nvml_wrapper::Nvml::init().ok(),
        })
    }
    fn gpu(&self) -> Option<String> {
        #[cfg(feature = "gpu")]
        {
            use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
            let d = self.nvml.as_ref()?.device_by_index(0).ok()?;
            let mem = d.memory_info().ok()?;
            Some(format!(
                "{}%  VRAM {}/{} MiB  {} C",
                d.utilization_rates().ok()?.gpu,
                mem.used >> 20,
                mem.total >> 20,
                d.temperature(TemperatureSensor::Gpu).ok()?
            ))
        }
        #[cfg(not(feature = "gpu"))]
        None
    }
    pub fn sample(&mut self) -> Sample {
        let s = &mut self.sys;
        s.refresh_cpu_all();
        s.refresh_memory();
        s.refresh_processes(ProcessesToUpdate::All, true);
        let first = s.cpus().first();
        let mut data = Sample {
            cpu: (self.warm && first.is_some()).then(|| s.global_cpu_usage()),
            model: first.map(|c| c.brand().to_owned()).unwrap_or_default(),
            mhz: first.map_or(0, |c| c.frequency()),
            cores: s.cpus().iter().map(|c| c.usage()).collect(),
            used: s.used_memory(),
            free: s.available_memory(),
            total: s.total_memory(),
            swap: s.used_swap(),
            swap_total: s.total_swap(),
            tasks: s
                .processes()
                .iter()
                .map(|(id, p)| Task {
                    id: (id.as_u32(), p.start_time()),
                    name: p.name().to_string_lossy().into_owned(),
                    cpu: p.cpu_usage(),
                    ram: p.memory(),
                })
                .collect(),
            system: vec![
                System::long_os_version().unwrap_or_default(),
                System::kernel_version().unwrap_or_default(),
                System::host_name().unwrap_or_default(),
                System::uptime()
                    .map(|u| format!("{}d {:02}h {:02}m", u / 86400, u / 3600 % 24, u / 60 % 60))
                    .unwrap_or_default(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| {
                        let s = d.as_secs();
                        format!("{:02}:{:02}:{:02} UTC", s / 3600 % 24, s / 60 % 60, s % 60)
                    })
                    .unwrap_or_default(),
            ],
            ..Default::default()
        };
        if let Some(disks) = &mut self.disks {
            disks.refresh(true);
            for disk in disks.iter() {
                data.disks.push((
                    disk.mount_point().display().to_string(),
                    disk.total_space(),
                    disk.available_space(),
                ))
            }
        }
        if let Some(nets) = &mut self.nets {
            nets.refresh(true);
            for (name, n) in nets.iter() {
                data.nets.insert(
                    name.to_string_lossy().into_owned(),
                    [n.total_received(), n.total_transmitted()],
                );
            }
        }
        data.gpu = self.gpu();
        self.warm = true;
        data
    }
}
