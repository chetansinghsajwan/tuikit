//! Readings of the machine: CPU, memory, disks, network, sensors and processes, refreshed on demand,
//! and the history of the few values the monitor graphs. The only module that talks to `sysinfo`.

use crate::procs::Proc;
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use sysinfo::{
    Components, Disks, Networks, Pid, ProcessRefreshKind, ProcessesToUpdate, Signal, System,
    UpdateKind, Users,
};

/// The battery, which `sysinfo` does not read.
pub mod battery;

/// One process in full.
pub mod details;

/// The graphics card, read in the background.
pub mod gpu;

/// The health of the disks, read once in the background.
pub mod health;

pub use battery::Battery;
pub use details::Details;
pub use gpu::Gpu;
pub use health::Health;

/// How many readings of each graphed value are kept.
const HISTORY_SIZE: usize = 300;

/// How often the battery is added to its history: it moves slowly, so a graph of it covers hours.
const BATTERY_EVERY: Duration = Duration::from_secs(60);

/// The last readings of one value, oldest first.
#[derive(Debug, Clone, Default)]
pub struct Ring {
    values: VecDeque<f32>,
}

impl Ring {
    /// Adds a reading, dropping the oldest when the ring is full.
    pub fn push(&mut self, value: f32) {
        if self.values.len() == HISTORY_SIZE {
            self.values.pop_front();
        }
        self.values.push_back(value);
    }

    /// The readings as 0 to 1 for a graph whose top stands for `peak`.
    pub fn scaled_to(&self, peak: f32) -> Vec<f32> {
        self.values.iter().map(|v| v / peak).collect()
    }

    /// The newest reading, 0 when there is none yet.
    pub fn last(&self) -> f32 {
        self.values.back().copied().unwrap_or(0.0)
    }

    /// The readings as they are.
    pub fn values(&self) -> Vec<f32> {
        self.values.iter().copied().collect()
    }

    /// The largest of the last `count` readings (what a graph `count` columns wide shows), never
    /// less than `floor`.
    pub fn peak_of_last(&self, count: usize, floor: f32) -> f32 {
        self.values.iter().rev().take(count).copied().fold(floor, f32::max)
    }
}

/// One mounted disk.
#[derive(Debug, Clone, PartialEq)]
pub struct DiskInfo {
    pub mount: String,
    pub total: u64,
    pub used: u64,

    /// Bytes per second read from and written to it.
    pub read: u64,
    pub written: u64,

    /// What its drive says about itself, when that can be read.
    pub health: Option<Health>,
}

/// One temperature sensor.
#[derive(Debug, Clone, PartialEq)]
pub struct Temp {
    pub label: String,

    /// Degrees Celsius.
    pub celsius: f32,

    /// The temperature the sensor calls critical, when it says.
    pub critical: Option<f32>,
}

/// One network interface.
#[derive(Debug, Clone, PartialEq)]
pub struct Interface {
    pub name: String,

    /// Bytes per second received and sent over it.
    pub down: u64,
    pub up: u64,

    /// Bytes received and sent since the machine started.
    pub total_down: u64,
    pub total_up: u64,
}

/// The machine at one moment.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub cpu_brand: String,

    /// Total CPU use, 0 to 100.
    pub cpu: f32,

    /// Use of each core, 0 to 100.
    pub cores: Vec<f32>,

    /// The average clock of the cores, in megahertz; 0 when the machine does not say.
    pub cpu_mhz: u64,
    pub load: (f64, f64, f64),
    pub uptime: u64,
    pub memory_used: u64,
    pub memory_total: u64,

    /// What a program can still get without swapping: free memory and what the system can give back.
    pub memory_available: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    pub disks: Vec<DiskInfo>,
    pub temps: Vec<Temp>,
    pub battery: Option<Battery>,
    pub gpu: Option<Gpu>,

    /// Bytes per second received and sent over all interfaces.
    pub download: u64,
    pub upload: u64,

    /// Every interface, by name.
    pub interfaces: Vec<Interface>,
    pub procs: Vec<Proc>,
}

/// Reads the machine and keeps the history of what the monitor graphs.
pub struct Sampler {
    system: System,
    disks: Disks,
    networks: Networks,

    /// The temperature sensors; `None` when the platform has none to read.
    components: Option<Components>,
    health: health::Watch,
    gpu: gpu::Watch,
    users: Users,
    last: Instant,
    last_battery: Option<Instant>,
    pub snapshot: Snapshot,
    pub cpu_history: Ring,

    /// The load of each core over time, in the order of `Snapshot::cores`.
    pub core_history: Vec<Ring>,
    pub memory_history: Ring,

    /// The battery's percent over hours: one reading a minute.
    pub battery_history: Ring,
    pub download_history: Ring,
    pub upload_history: Ring,
}

impl Sampler {
    /// Opens the readers and takes the first reading. Fails with the reason when the platform
    /// cannot be read.
    pub fn new() -> Result<Sampler, String> {
        let system = System::new_all().map_err(|e| e.to_string())?;
        let disks = Disks::new_with_refreshed_list().map_err(|e| e.to_string())?;
        let networks = Networks::new_with_refreshed_list().map_err(|e| e.to_string())?;

        // A machine without readable sensors still runs the monitor; the sensors pane says so.
        let components = Components::new_with_refreshed_list().ok();
        let mut drives: Vec<String> =
            disks.iter().map(|d| health::whole_disk(&d.name().to_string_lossy())).collect();
        drives.sort();
        drives.dedup();

        let mut sampler = Sampler {
            system,
            disks,
            networks,
            components,
            health: health::Watch::spawn(drives),
            gpu: gpu::Watch::spawn(),
            users: Users::new_with_refreshed_list().map_err(|e| e.to_string())?,
            last: Instant::now(),
            last_battery: None,
            snapshot: Snapshot::default(),
            cpu_history: Ring::default(),
            core_history: Vec::new(),
            memory_history: Ring::default(),
            battery_history: Ring::default(),
            download_history: Ring::default(),
            upload_history: Ring::default(),
        };

        sampler.refresh();
        Ok(sampler)
    }

    /// Reads everything again and adds to the history.
    pub fn refresh(&mut self) {
        let elapsed = self.last.elapsed().as_secs_f64().max(0.001);
        self.last = Instant::now();

        self.system.refresh_cpu_all();
        self.system.refresh_memory();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_memory()
                .with_cpu()
                .with_disk_usage()
                .with_exe(UpdateKind::OnlyIfNotSet)
                .with_user(UpdateKind::OnlyIfNotSet)
                .with_tasks(),
        );
        self.disks.refresh(true);
        self.networks.refresh(true);
        if let Some(c) = self.components.as_mut() {
            c.refresh(true);
        }

        let (received, sent) = self
            .networks
            .values()
            .fold((0, 0), |(r, s), n| (r + n.received(), s + n.transmitted()));

        let s = &mut self.snapshot;
        s.cpu_brand = self.system.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default();
        s.cpu = self.system.global_cpu_usage();
        s.cores = self.system.cpus().iter().map(|c| c.usage()).collect();
        let cpus = self.system.cpus();
        s.cpu_mhz = cpus.iter().map(|c| c.frequency()).sum::<u64>() / cpus.len().max(1) as u64;
        s.load = System::load_average().map(|l| (l.one, l.five, l.fifteen)).unwrap_or_default();
        s.uptime = System::uptime().unwrap_or_default();
        s.memory_used = self.system.used_memory();
        s.memory_total = self.system.total_memory();
        s.memory_available = self.system.available_memory();
        s.swap_used = self.system.used_swap();
        s.swap_total = self.system.total_swap();

        s.download = (received as f64 / elapsed) as u64;
        s.upload = (sent as f64 / elapsed) as u64;
        let per_second = |bytes: u64| (bytes as f64 / elapsed) as u64;
        s.interfaces = self
            .networks
            .iter()
            .map(|(name, n)| Interface {
                name: name.to_string_lossy().into_owned(),
                down: per_second(n.received()),
                up: per_second(n.transmitted()),
                total_down: n.total_received(),
                total_up: n.total_transmitted(),
            })
            .collect();
        s.interfaces.sort_by(|a, b| a.name.cmp(&b.name));

        s.disks = self
            .disks
            .iter()
            .filter(|d| d.total_space() > 0)
            .map(|d| DiskInfo {
                mount: d.mount_point().to_string_lossy().into_owned(),
                total: d.total_space(),
                used: d.total_space() - d.available_space(),
                read: (d.usage().read_bytes as f64 / elapsed) as u64,
                written: (d.usage().written_bytes as f64 / elapsed) as u64,
                health: self.health.get(&health::whole_disk(&d.name().to_string_lossy())),
            })
            .collect();

        s.temps = self
            .components
            .iter()
            .flat_map(|cs| cs.iter())
            .filter_map(|c| {
                Some(Temp {
                    label: c.label().to_string(),
                    celsius: c.temperature()?,
                    critical: c.critical(),
                })
            })
            .collect();

        s.battery = battery::read();
        s.gpu = self.gpu.get();

        s.procs = self
            .system
            .processes()
            .values()
            // Linux lists every thread as a process; the monitor shows processes only.
            .filter(|p| p.thread_kind().is_none())
            .map(|p| Proc {
                pid: p.pid().as_u32(),
                parent: p.parent().map(|p| p.as_u32()),
                name: p.name().to_string_lossy().into_owned(),
                cpu: p.cpu_usage(),
                memory: p.memory(),
                status: p.status().to_string(),
                user: p
                    .user_id()
                    .map_or_else(|| "-".to_string(), |uid| user_name(&self.users, uid)),
                threads: p.tasks().map(|t| t.len()),
                read: (p.disk_usage().read_bytes as f64 / elapsed) as u64,
                written: (p.disk_usage().written_bytes as f64 / elapsed) as u64,
                run_time: p.run_time(),
            })
            .collect();

        if let Some(b) = s.battery
            && self.last_battery.is_none_or(|at| at.elapsed() >= BATTERY_EVERY)
        {
            self.last_battery = Some(Instant::now());
            self.battery_history.push(b.percent / 100.0);
        }
        self.cpu_history.push(s.cpu / 100.0);
        self.core_history.resize_with(s.cores.len(), Ring::default);
        for (ring, load) in self.core_history.iter_mut().zip(&s.cores) {
            ring.push(load / 100.0);
        }
        self.memory_history.push(ratio(s.memory_used, s.memory_total));
        self.download_history.push(s.download as f32);
        self.upload_history.push(s.upload as f32);
    }

    /// Sends `signal` to the process `pid`. Returns whether the process exists and took it.
    pub fn signal(&self, pid: u32, signal: Signal) -> bool {
        self.system.process(Pid::from_u32(pid)).and_then(|p| p.kill_with(signal)).unwrap_or(false)
    }
}

/// The name of the user `uid`, or its number when the machine does not know it.
fn user_name(users: &Users, uid: &sysinfo::Uid) -> String {
    users.get_user_by_id(uid).map_or_else(|| uid.to_string(), |u| u.name().to_string())
}

/// `used` over `total` as 0 to 1; 0 when there is no total (no swap).
pub fn ratio(used: u64, total: u64) -> f32 {
    if total == 0 { 0.0 } else { (used as f64 / total as f64) as f32 }
}

/// Tests for the history and the ratio.
#[cfg(test)]
mod tests;
