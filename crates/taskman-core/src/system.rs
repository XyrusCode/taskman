use crate::model::{ProcessEntry, ProcessGroup, ProcessSnapshot, SystemStats, CPU_HISTORY_LEN};
use std::time::{SystemTime, UNIX_EPOCH};

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Cpu,
    Mem,
    Name,
}

pub struct SystemMonitor {
    sys: sysinfo::System,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut sys = sysinfo::System::new_all();
        sys.refresh_all();
        Self { sys }
    }

    pub fn core_count(&self) -> usize {
        self.sys.cpus().len()
    }

    pub fn refresh_stats(&mut self, stats: &mut SystemStats) {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();

        stats.cpu_percent = self.sys.global_cpu_usage();
        stats.cpu_per_core = self.sys.cpus().iter().map(|c| c.cpu_usage()).collect();
        stats.mem_used = self.sys.used_memory();
        stats.mem_total = self.sys.total_memory();
        stats.swap_used = self.sys.used_swap();
        stats.swap_total = self.sys.total_swap();
        let load = sysinfo::System::load_average();
        stats.load_1m = load.one;
        stats.load_5m = load.five;
        stats.load_15m = load.fifteen;
        stats.process_count = self.sys.processes().len();
        stats.uptime_secs = sysinfo::System::uptime();

        stats.cpu_history.push_back(stats.cpu_percent);
        if stats.cpu_history.len() > CPU_HISTORY_LEN {
            stats.cpu_history.pop_front();
        }

        // Keep per-core history aligned with current core count.
        if stats.per_core_history.len() != stats.cpu_per_core.len() {
            stats.per_core_history =
                vec![std::collections::VecDeque::new(); stats.cpu_per_core.len()];
        }
        for (i, core) in self.sys.cpus().iter().enumerate() {
            if i < stats.per_core_history.len() {
                stats.per_core_history[i].push_back(core.cpu_usage());
                if stats.per_core_history[i].len() > CPU_HISTORY_LEN {
                    stats.per_core_history[i].pop_front();
                }
            }
        }
    }

    pub fn refresh_processes(&mut self, sort_by: SortBy) -> Vec<ProcessEntry> {
        self.sys
            .refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let entries: Vec<ProcessEntry> = self
            .sys
            .processes()
            .iter()
            .map(|(pid, proc)| {
                let cmdline = Self::cmdline_str(proc);
                let exe = Self::exe_str(proc);
                let group =
                    Self::classify_group(proc.name().to_string_lossy().as_ref(), &cmdline, &exe);
                ProcessEntry {
                    pid: pid.as_u32(),
                    name: proc.name().to_string_lossy().to_string(),
                    cmdline,
                    exe,
                    cpu_percent: proc.cpu_usage(),
                    mem_bytes: proc.memory(),
                    status: format!("{:?}", proc.status()),
                    group,
                }
            })
            .collect();

        let mut apps: Vec<ProcessEntry> = Vec::new();
        let mut background: Vec<ProcessEntry> = Vec::new();
        for e in entries {
            match e.group {
                ProcessGroup::Application => apps.push(e),
                ProcessGroup::Background => background.push(e),
            }
        }
        let sort = |v: &mut Vec<ProcessEntry>| match sort_by {
            SortBy::Cpu => v.sort_by(|a, b| {
                b.cpu_percent
                    .partial_cmp(&a.cpu_percent)
                    .unwrap_or(std::cmp::Ordering::Equal)
            }),
            SortBy::Mem => v.sort_by_key(|a| std::cmp::Reverse(a.mem_bytes)),
            SortBy::Name => v.sort_by(|a, b| a.name.cmp(&b.name)),
        };
        sort(&mut apps);
        sort(&mut background);
        apps.append(&mut background);
        apps
    }

    pub fn snapshot(processes: &[ProcessEntry]) -> ProcessSnapshot {
        ProcessSnapshot {
            timestamp: now_secs(),
            processes: processes.to_vec(),
        }
    }

    pub fn kill(&mut self, pid: u32) -> bool {
        match self.sys.process(sysinfo::Pid::from_u32(pid)) {
            Some(p) => p.kill(),
            None => false,
        }
    }

    fn classify_group(name: &str, cmdline: &str, exe: &str) -> ProcessGroup {
        let lower = name.to_lowercase();
        let cmd_lower = cmdline.to_lowercase();
        let exe_lower = exe.to_lowercase();

        let background_markers = [
            "kthreadd",
            "ksoftirqd",
            "migration",
            "rcu",
            "watchdog",
            "systemd",
            "dbus",
            "udisks",
            "accounts",
            "polkit",
            "chrony",
            "irqbalance",
            "vmstat",
            "snapd",
        ];
        if background_markers
            .iter()
            .any(|m| lower.contains(m) || cmd_lower.contains(m))
        {
            return ProcessGroup::Background;
        }

        let app_markers = [
            "code",
            "opencode",
            "ai.opencode",
            "vim",
            "nvim",
            "emacs",
            "nano",
            "firefox",
            "chrome",
            "chromium",
            "gnome-terminal",
            "konsole",
            "kitty",
            "alacritty",
            "wezterm",
            "tilix",
            "nautilus",
            "dolphin",
            "thunderbird",
            "spotify",
            "discord",
            "telegram",
        ];
        if app_markers
            .iter()
            .any(|m| lower.contains(m) || cmd_lower.contains(m) || exe_lower.contains(m))
        {
            return ProcessGroup::Application;
        }

        if !cmdline.is_empty() && !lower.starts_with('[') {
            return ProcessGroup::Application;
        }

        ProcessGroup::Background
    }

    fn cmdline_str(proc: &sysinfo::Process) -> String {
        proc.cmd()
            .iter()
            .map(|a| a.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn exe_str(proc: &sysinfo::Process) -> String {
        proc.exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    }
}

impl Default for SystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}
