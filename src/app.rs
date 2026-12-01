use crate::model::{AppData, ProcessEntry, SystemStats, Task};
use crate::storage::{load, save};
use crossterm::event::{KeyCode, KeyEvent};
use taskman_core::system::SystemMonitor;

pub use taskman_core::system::SortBy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Summary,
    Cpu,
    Processes,
}

pub struct App {
    pub data: AppData,
    pub stats: SystemStats,
    pub view: View,
    pub task_selected: usize,
    pub proc_selected: usize,
    pub sort_by: SortBy,
    pub processes: Vec<ProcessEntry>,
    pub status: String,
    pub input: String,
    pub input_mode: bool,
    monitor: SystemMonitor,
}

impl App {
    pub fn new() -> std::io::Result<Self> {
        let data = load()?;
        let mut monitor = SystemMonitor::new();
        let mut stats = SystemStats::new(monitor.core_count());
        monitor.refresh_stats(&mut stats);

        Ok(App {
            data,
            stats,
            view: View::Summary,
            task_selected: 0,
            proc_selected: 0,
            sort_by: SortBy::Cpu,
            processes: Vec::new(),
            status: String::new(),
            input: String::new(),
            input_mode: false,
            monitor,
        })
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status = msg.into();
    }

    // ---- Tasks ----

    pub fn selected_task(&self) -> Option<&Task> {
        self.data.tasks.get(self.task_selected)
    }

    pub fn begin_add_task(&mut self) {
        self.input_mode = true;
        self.input.clear();
    }

    pub fn add_task(&mut self) {
        if self.input.trim().is_empty() {
            self.set_status("Task title cannot be empty");
            return;
        }
        self.data.add_task(self.input.trim().to_string());
        self.input.clear();
        self.input_mode = false;
        self.task_selected = self.data.tasks.len().saturating_sub(1);
        if let Err(e) = save(&self.data) {
            self.set_status(format!("Save failed: {}", e));
        } else {
            self.set_status("Task added");
        }
    }

    pub fn cancel_add_task(&mut self) {
        self.input.clear();
        self.input_mode = false;
    }

    pub fn toggle_complete(&mut self) {
        if let Some(id) = self.selected_task().map(|t| t.id) {
            self.data.toggle_complete(id);
            if let Err(e) = save(&self.data) {
                self.set_status(format!("Save failed: {}", e));
            } else {
                self.set_status("Task toggled");
            }
        }
    }

    pub fn delete_selected_task(&mut self) {
        if let Some(id) = self.selected_task().map(|t| t.id) {
            self.data.delete_task(id);
            if self.task_selected >= self.data.tasks.len() && !self.data.tasks.is_empty() {
                self.task_selected = self.data.tasks.len() - 1;
            }
            if let Err(e) = save(&self.data) {
                self.set_status(format!("Save failed: {}", e));
            } else {
                self.set_status("Task deleted");
            }
        }
    }

    pub fn refresh_all(&mut self) -> std::io::Result<()> {
        self.monitor.refresh_stats(&mut self.stats);
        self.processes = self.monitor.refresh_processes(self.sort_by);

        let snapshot = SystemMonitor::snapshot(&self.processes);
        self.data.snapshots.push(snapshot);
        if self.data.snapshots.len() > 60 {
            let drop = self.data.snapshots.len() - 60;
            self.data.snapshots.drain(0..drop);
        }

        if let Err(e) = save(&self.data) {
            self.set_status(format!("Save failed: {}", e));
        }
        Ok(())
    }

    pub fn selected_process(&self) -> Option<&ProcessEntry> {
        self.processes.get(self.proc_selected)
    }

    pub fn kill_selected(&mut self) {
        if let Some(proc) = self.selected_process() {
            let pid = proc.pid;
            let killed = self.monitor.kill(pid);
            if killed {
                self.set_status(format!("Killed PID {}", pid));
            } else {
                self.set_status(format!("Failed to kill PID {}", pid));
            }
            let _ = self.refresh_all();
        }
    }

    pub fn cycle_sort(&mut self) {
        self.sort_by = match self.sort_by {
            SortBy::Cpu => SortBy::Mem,
            SortBy::Mem => SortBy::Name,
            SortBy::Name => SortBy::Cpu,
        };
        let _ = self.refresh_all();
    }

    pub fn cycle_view(&mut self) {
        self.view = match self.view {
            View::Summary => View::Cpu,
            View::Cpu => View::Processes,
            View::Processes => View::Summary,
        };
    }

    // ---- Input ----

    pub fn handle_key(&mut self, key: KeyEvent) -> std::io::Result<bool> {
        // Returns true when the app should quit.

        if self.input_mode {
            match key.code {
                KeyCode::Enter => {
                    self.add_task();
                }
                KeyCode::Esc => {
                    self.cancel_add_task();
                }
                KeyCode::Backspace => {
                    self.input.pop();
                }
                KeyCode::Char(c) => {
                    self.input.push(c);
                }
                _ => {}
            }
            return Ok(false);
        }

        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Char('1') => self.view = View::Summary,
            KeyCode::Char('2') => self.view = View::Cpu,
            KeyCode::Char('3') => self.view = View::Processes,
            KeyCode::Tab => self.cycle_view(),
            KeyCode::Char('j') | KeyCode::Down => {
                if self.view == View::Processes && !self.processes.is_empty() {
                    self.proc_selected = (self.proc_selected + 1).min(self.processes.len() - 1);
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.task_selected = self.task_selected.saturating_sub(1);
                self.proc_selected = self.proc_selected.saturating_sub(1);
            }
            KeyCode::Char('a') => {
                self.begin_add_task();
            }
            KeyCode::Char('c') | KeyCode::Enter => {
                if self.view == View::Summary {
                    self.toggle_complete();
                }
            }
            KeyCode::Char('d') | KeyCode::Char('x') => match self.view {
                View::Summary => self.delete_selected_task(),
                View::Processes => self.kill_selected(),
                View::Cpu => {}
            },
            KeyCode::Char('s') => {
                if self.view == View::Processes {
                    self.cycle_sort();
                }
            }
            KeyCode::Char('r') => {
                self.refresh_all()?;
            }
            _ => {}
        }
        Ok(false)
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new().expect("failed to initialise app")
    }
}
