use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rune::tok::{self, radius, space, type_};
use rune::{
    col, el, row, text, text_input, App, AppSpec, Color, Cx, El, Key, KeyEvent, TextEdit, Titlebar,
    Tx, Waker,
};
use taskman_core::model::{AppData, ProcessEntry, ProcessGroup, SystemStats, Task};
use taskman_core::storage;
use taskman_core::system::{SortBy, SystemMonitor};

const REFRESH_EVERY: Duration = Duration::from_secs(1);
const MAX_VISIBLE_PROCESSES: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Summary,
    Cpu,
    Processes,
}

impl View {
    fn label(self) -> &'static str {
        match self {
            View::Summary => "Summary",
            View::Cpu => "CPU",
            View::Processes => "Processes",
        }
    }
}

const VIEWS: [View; 3] = [View::Summary, View::Cpu, View::Processes];

pub struct AppState {
    monitor: SystemMonitor,
    data: AppData,
    stats: SystemStats,
    processes: Vec<ProcessEntry>,
    view: View,
    sort_by: SortBy,
    task_selected: usize,
    proc_selected: usize,
    task_input: TextEdit,
    adding_task: bool,
    status: String,
    last_refresh: Instant,
    waker: Arc<Mutex<Option<Waker>>>,
}

impl AppState {
    fn new(waker: Arc<Mutex<Option<Waker>>>) -> Self {
        let data = storage::load().unwrap_or_default();
        let mut monitor = SystemMonitor::new();
        let mut stats = SystemStats::new(monitor.core_count());
        monitor.refresh_stats(&mut stats);
        let processes = monitor.refresh_processes(SortBy::Cpu);

        Self {
            monitor,
            data,
            stats,
            processes,
            view: View::Summary,
            sort_by: SortBy::Cpu,
            task_selected: 0,
            proc_selected: 0,
            task_input: TextEdit::new(""),
            adding_task: false,
            status: String::from("Ready"),
            last_refresh: Instant::now(),
            waker,
        }
    }

    fn set_status(&mut self, msg: impl Into<String>) {
        self.status = msg.into();
    }

    fn refresh_stats(&mut self) {
        self.monitor.refresh_stats(&mut self.stats);
    }

    fn refresh_processes(&mut self) {
        self.processes = self.monitor.refresh_processes(self.sort_by);
        let snapshot = SystemMonitor::snapshot(&self.processes);
        self.data.snapshots.push(snapshot);
        if self.data.snapshots.len() > 60 {
            let drop = self.data.snapshots.len() - 60;
            self.data.snapshots.drain(0..drop);
        }
        if let Err(e) = storage::save(&self.data) {
            self.set_status(format!("Save failed: {e}"));
        }
    }

    fn refresh_all(&mut self) {
        self.refresh_stats();
        if self.view == View::Processes {
            self.refresh_processes();
        }
        self.last_refresh = Instant::now();
    }

    fn tick(&mut self) {
        if self.last_refresh.elapsed() >= REFRESH_EVERY {
            self.refresh_all();
        }
    }

    fn selected_task(&self) -> Option<&Task> {
        self.data.tasks.get(self.task_selected)
    }

    fn add_task(&mut self) {
        let title = self.task_input.text.trim().to_string();
        if title.is_empty() {
            self.set_status("Task title cannot be empty");
            return;
        }
        self.data.add_task(title);
        self.task_input = TextEdit::new("");
        self.adding_task = false;
        self.task_selected = self.data.tasks.len().saturating_sub(1);
        match storage::save(&self.data) {
            Ok(_) => self.set_status("Task added"),
            Err(e) => self.set_status(format!("Save failed: {e}")),
        }
    }

    fn toggle_task(&mut self) {
        if let Some(id) = self.selected_task().map(|t| t.id) {
            self.data.toggle_complete(id);
            match storage::save(&self.data) {
                Ok(_) => self.set_status("Task toggled"),
                Err(e) => self.set_status(format!("Save failed: {e}")),
            }
        }
    }

    fn delete_task(&mut self) {
        if let Some(id) = self.selected_task().map(|t| t.id) {
            self.data.delete_task(id);
            if self.task_selected >= self.data.tasks.len() && !self.data.tasks.is_empty() {
                self.task_selected = self.data.tasks.len() - 1;
            }
            match storage::save(&self.data) {
                Ok(_) => self.set_status("Task deleted"),
                Err(e) => self.set_status(format!("Save failed: {e}")),
            }
        }
    }

    fn kill_selected_process(&mut self) {
        if let Some(proc) = self.processes.get(self.proc_selected) {
            let pid = proc.pid;
            let killed = self.monitor.kill(pid);
            if killed {
                self.set_status(format!("Killed PID {pid}"));
            } else {
                self.set_status(format!("Failed to kill PID {pid}"));
            }
            self.refresh_processes();
        }
    }

    fn cycle_sort(&mut self) {
        self.sort_by = match self.sort_by {
            SortBy::Cpu => SortBy::Mem,
            SortBy::Mem => SortBy::Name,
            SortBy::Name => SortBy::Cpu,
        };
        self.refresh_processes();
        self.set_status(format!("Sort: {:?}", self.sort_by));
    }
}

fn on_key(s: &mut AppState, key: &KeyEvent, _tx: &mut Tx) -> bool {
    if s.adding_task {
        match &key.key {
            Key::Escape => {
                s.adding_task = false;
                s.task_input = TextEdit::new("");
                s.set_status("Add task cancelled");
                return true;
            }
            Key::Enter => {
                s.add_task();
                return true;
            }
            _ => return false,
        }
    }

    match &key.key {
        Key::Text(c) if c.as_str() == "q" => std::process::exit(0),
        Key::Text(c) if c.as_str() == "1" => {
            s.view = View::Summary;
            return true;
        }
        Key::Text(c) if c.as_str() == "2" => {
            s.view = View::Cpu;
            s.refresh_stats();
            return true;
        }
        Key::Text(c) if c.as_str() == "3" => {
            s.view = View::Processes;
            s.refresh_processes();
            return true;
        }
        Key::Tab => {
            s.view = match s.view {
                View::Summary => View::Cpu,
                View::Cpu => View::Processes,
                View::Processes => View::Summary,
            };
            if s.view == View::Processes {
                s.refresh_processes();
            }
            return true;
        }
        Key::Text(c) if c.as_str() == "j" => {
            move_down(s);
            return true;
        }
        Key::Down => {
            move_down(s);
            return true;
        }
        Key::Text(c) if c.as_str() == "k" => {
            move_up(s);
            return true;
        }
        Key::Up => {
            move_up(s);
            return true;
        }
        Key::Text(c) if c.as_str() == "a" => {
            if s.view == View::Summary {
                s.adding_task = true;
                s.task_input = TextEdit::new("");
                s.set_status("Type task title, Enter to add, Esc to cancel");
                return true;
            }
        }
        Key::Text(c) if c.as_str() == "c" => {
            if s.view == View::Summary {
                s.toggle_task();
                return true;
            }
        }
        Key::Enter => {
            if s.view == View::Summary {
                s.toggle_task();
                return true;
            }
        }
        Key::Text(c) if c.as_str() == "d" || c.as_str() == "x" => match s.view {
            View::Summary => {
                s.delete_task();
                return true;
            }
            View::Processes => {
                s.kill_selected_process();
                return true;
            }
            View::Cpu => {}
        },
        Key::Text(c) if c.as_str() == "s" => {
            if s.view == View::Processes {
                s.cycle_sort();
                return true;
            }
        }
        Key::Text(c) if c.as_str() == "r" => {
            s.refresh_all();
            s.set_status("Refreshed");
            return true;
        }
        _ => {}
    }
    false
}

fn move_down(s: &mut AppState) {
    match s.view {
        View::Summary => {
            if !s.data.tasks.is_empty() {
                s.task_selected = (s.task_selected + 1).min(s.data.tasks.len() - 1);
            }
        }
        View::Processes => {
            if !s.processes.is_empty() {
                s.proc_selected = (s.proc_selected + 1).min(s.processes.len() - 1);
            }
        }
        View::Cpu => {}
    }
}

fn move_up(s: &mut AppState) {
    match s.view {
        View::Summary => s.task_selected = s.task_selected.saturating_sub(1),
        View::Processes => s.proc_selected = s.proc_selected.saturating_sub(1),
        View::Cpu => {}
    }
}

fn accent() -> Color {
    tok::accent(0, true)
}

fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let dark = cx.system_dark();
    let t = tok::theme(dark);

    let mut root = col().key("window").w_full().h_full().fill(t.bg);

    root = root.child(
        row()
            .key("titlebar")
            .h(44.0)
            .w_full()
            .px(16.0)
            .center_y()
            .justify_between()
            .fill(t.card)
            .child(
                row()
                    .gap(space::S2)
                    .center_y()
                    .child(text("taskman").font(type_::TITLE).color(t.text))
                    .child(
                        text("lightweight system monitor")
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    ),
            )
            .child(
                text(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .font(type_::LABEL)
                    .color(t.text_secondary),
            ),
    );

    let mut body = row().key("body").grow(1.0).min_h(0.0);

    let mut rail = col()
        .key("rail")
        .w(170.0)
        .h_full()
        .py(space::S3)
        .px(space::S2)
        .gap(space::S1)
        .fill(t.card);
    for v in VIEWS {
        let active = s.view == v;
        rail = rail.child(
            el().key(format!("nav-{v:?}"))
                .role("button")
                .label(v.label())
                .h(36.0)
                .px(space::S3)
                .center_y()
                .radius(radius::MD)
                .fill(if active { t.indicator } else { t.card })
                .hover(t.hover)
                .on_press(move |s: &mut AppState| {
                    s.view = v;
                    if v == View::Processes {
                        s.refresh_processes();
                    }
                    if v == View::Cpu {
                        s.refresh_stats();
                    }
                })
                .child(text(v.label()).font(type_::LABEL).color(if active {
                    t.text
                } else {
                    t.text_secondary
                })),
        );
    }
    rail = rail.child(el().grow(1.0));
    rail = rail.child(
        text("1/2/3 views • j/k move • r refresh • q quit")
            .font(type_::LABEL)
            .color(t.text_secondary)
            .px(space::S2),
    );

    body = body.child(rail);

    let content = match s.view {
        View::Summary => summary_view(s, t),
        View::Cpu => cpu_view(s, t),
        View::Processes => processes_view(s, t),
    };

    body = body.child(
        col()
            .key("content")
            .grow(1.0)
            .min_h(0.0)
            .px(20.0)
            .py(16.0)
            .gap(space::S3)
            .child(content),
    );

    root = root.child(body);
    root = root.child(status_bar(s, t));
    root
}

fn summary_view(s: &AppState, t: tok::Theme) -> El {
    let mut root = col().key("summary").w_full().gap(16.0);

    root = root.child(section_title("Summary", t));

    let stats = &s.stats;
    let cpu_ratio = (stats.cpu_percent / 100.0).clamp(0.0, 1.0);
    let mem_ratio = (stats.mem_percent() / 100.0).clamp(0.0, 1.0);
    let swap_ratio = (stats.swap_percent() / 100.0).clamp(0.0, 1.0);

    root = root.child(
        row()
            .key("gauges")
            .w_full()
            .gap(space::S3)
            .child(gauge_card(
                "CPU",
                format!("{:.1}%", stats.cpu_percent),
                cpu_ratio,
                Color {
                    r: 0.34,
                    g: 0.74,
                    b: 0.45,
                    a: 1.0,
                },
                t,
            ))
            .child(gauge_card(
                "MEM",
                format!(
                    "{:.1}%  ({} / {} MB)",
                    stats.mem_percent(),
                    stats.mem_used / 1_048_576,
                    stats.mem_total / 1_048_576
                ),
                mem_ratio,
                Color {
                    r: 0.36,
                    g: 0.67,
                    b: 0.90,
                    a: 1.0,
                },
                t,
            ))
            .child(gauge_card(
                "SWAP",
                format!(
                    "{:.1}%  ({} / {} MB)",
                    stats.swap_percent(),
                    stats.swap_used / 1_048_576,
                    stats.swap_total / 1_048_576
                ),
                swap_ratio,
                Color {
                    r: 0.93,
                    g: 0.74,
                    b: 0.32,
                    a: 1.0,
                },
                t,
            )),
    );

    root = root.child(
        row()
            .key("stats-row")
            .w_full()
            .gap(space::S3)
            .child(info_card("Load avg", stats.format_load(), t))
            .child(info_card(
                "Processes",
                format!("{}", stats.process_count),
                t,
            ))
            .child(info_card("Uptime", stats.format_uptime(), t))
            .child(info_card(
                "Tasks",
                format!(
                    "{} ({} done)",
                    s.data.tasks.len(),
                    s.data.tasks.iter().filter(|t| t.completed).count()
                ),
                t,
            )),
    );

    root = root.child(tasks_section(s, t));
    root
}

fn tasks_section(s: &AppState, t: tok::Theme) -> El {
    let mut section = col().key("tasks").w_full().gap(space::S2);
    section = section.child(
        row()
            .key("tasks-header")
            .w_full()
            .justify_between()
            .center_y()
            .child(text("Tasks").font(type_::TITLE).color(t.text))
            .child(
                row()
                    .gap(space::S2)
                    .child(action_button(
                        "task-add",
                        "Add (a)",
                        false,
                        t,
                        |s: &mut AppState| {
                            s.adding_task = true;
                            s.task_input = TextEdit::new("");
                            s.set_status("Type task title, Enter to add, Esc to cancel");
                        },
                    ))
                    .child(action_button(
                        "task-toggle",
                        "Complete (c)",
                        false,
                        t,
                        |s: &mut AppState| s.toggle_task(),
                    ))
                    .child(action_button(
                        "task-delete",
                        "Delete (d)",
                        false,
                        t,
                        |s: &mut AppState| s.delete_task(),
                    )),
            ),
    );

    if s.adding_task {
        section = section.child(
            row()
                .key("task-input-row")
                .w_full()
                .gap(space::S2)
                .center_y()
                .child(
                    text_input(&s.task_input, type_::BODY)
                        .key("task-input")
                        .placeholder("New task title…", t.text_secondary)
                        .grow(1.0)
                        .min_w(0.0)
                        .color(t.text)
                        .on_edit(|s: &mut AppState| &mut s.task_input),
                )
                .child(action_button(
                    "task-confirm",
                    "Add",
                    true,
                    t,
                    |s: &mut AppState| s.add_task(),
                ))
                .child(action_button(
                    "task-cancel",
                    "Cancel",
                    false,
                    t,
                    |s: &mut AppState| {
                        s.adding_task = false;
                        s.task_input = TextEdit::new("");
                    },
                )),
        );
    }

    let mut list = col().key("task-list").w_full().gap(2.0);
    if s.data.tasks.is_empty() {
        list = list.child(
            text("No tasks yet. Press 'a' to add one.")
                .font(type_::BODY)
                .color(t.text_secondary)
                .px(space::S2)
                .py(space::S2),
        );
    } else {
        for (i, task) in s.data.tasks.iter().enumerate() {
            let selected = i == s.task_selected;
            let id = task.id;
            list = list.child(task_row(task, selected, id, t));
        }
    }
    section = section.child(list);
    section
}

fn task_row(task: &Task, selected: bool, id: u64, t: tok::Theme) -> El {
    let marker = if task.completed { "[x]" } else { "[ ]" };
    let color = if task.completed {
        t.text_secondary
    } else {
        t.text
    };
    let bg = if selected { t.indicator } else { t.card };
    row()
        .key(format!("task-{id}"))
        .w_full()
        .h(34.0)
        .px(space::S3)
        .gap(space::S3)
        .center_y()
        .radius(radius::SM)
        .fill(bg)
        .hover(t.hover)
        .on_press(move |s: &mut AppState| {
            if let Some(pos) = s.data.tasks.iter().position(|t| t.id == id) {
                s.task_selected = pos;
            }
        })
        .child(text(marker).font(type_::BODY).color(color))
        .child(
            text(task.title.clone())
                .font(type_::BODY)
                .color(color)
                .grow(1.0)
                .shrink(),
        )
        .child(
            text(if task.completed { "done" } else { "open" })
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
}

fn cpu_view(s: &AppState, t: tok::Theme) -> El {
    let mut root = col().key("cpu-view").w_full().gap(16.0);
    root = root.child(section_title("CPU", t));

    let overall = &s.stats;
    root = root.child(gauge_card(
        "Overall CPU",
        format!("{:.1}%", overall.cpu_percent),
        (overall.cpu_percent / 100.0).clamp(0.0, 1.0),
        Color {
            r: 0.34,
            g: 0.74,
            b: 0.45,
            a: 1.0,
        },
        t,
    ));

    root = root.child(
        text("Per-core utilization")
            .font(type_::TITLE)
            .color(t.text),
    );

    let mut cores = col().key("cores").w_full().gap(space::S2);
    for (i, usage) in s.stats.cpu_per_core.iter().enumerate() {
        let ratio = (*usage / 100.0).clamp(0.0, 1.0);
        cores = cores.child(core_row(i, *usage, ratio, t));
    }
    if s.stats.cpu_per_core.is_empty() {
        cores = cores.child(
            text("No CPU data yet.")
                .font(type_::BODY)
                .color(t.text_secondary),
        );
    }
    root = root.child(cores);
    root
}

fn core_row(i: usize, usage: f32, ratio: f32, t: tok::Theme) -> El {
    row()
        .key(format!("core-{i}"))
        .w_full()
        .h(28.0)
        .gap(space::S3)
        .center_y()
        .child(
            text(format!("CPU {i:>2}"))
                .font(type_::LABEL)
                .color(t.text_secondary)
                .w(64.0),
        )
        .child(
            bar(
                ratio,
                Color {
                    r: 0.36,
                    g: 0.67,
                    b: 0.90,
                    a: 1.0,
                },
                t,
            )
            .grow(1.0),
        )
        .child(
            text(format!("{usage:>5.1}%"))
                .font(type_::LABEL)
                .color(t.text)
                .w(56.0),
        )
}

fn processes_view(s: &AppState, t: tok::Theme) -> El {
    let mut root = col().key("processes-view").w_full().gap(space::S3);
    root = root.child(
        row()
            .key("proc-header")
            .w_full()
            .justify_between()
            .center_y()
            .child(section_title("Processes", t))
            .child(
                row()
                    .gap(space::S2)
                    .child(
                        text(format!("Sort: {:?}", s.sort_by))
                            .font(type_::LABEL)
                            .color(t.text_secondary),
                    )
                    .child(action_button(
                        "sort",
                        "Sort (s)",
                        false,
                        t,
                        |s: &mut AppState| s.cycle_sort(),
                    ))
                    .child(action_button(
                        "refresh",
                        "Refresh (r)",
                        false,
                        t,
                        |s: &mut AppState| {
                            s.refresh_all();
                            s.set_status("Refreshed");
                        },
                    ))
                    .child(action_button(
                        "kill",
                        "Kill (x)",
                        false,
                        t,
                        |s: &mut AppState| s.kill_selected_process(),
                    )),
            ),
    );

    let app_count = s
        .processes
        .iter()
        .filter(|p| p.group == ProcessGroup::Application)
        .count();
    root = root.child(
        text(format!(
            "{} total processes • {} applications • showing up to {}",
            s.processes.len(),
            app_count,
            MAX_VISIBLE_PROCESSES
        ))
        .font(type_::LABEL)
        .color(t.text_secondary),
    );

    let mut table = col().key("proc-table").w_full().gap(2.0);
    table = table.child(
        row()
            .key("proc-cols")
            .w_full()
            .h(28.0)
            .px(space::S2)
            .gap(space::S2)
            .center_y()
            .child(text(" ").font(type_::LABEL).color(t.text_secondary).w(20.0))
            .child(
                text("PID")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .w(64.0),
            )
            .child(
                text("NAME")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .w(180.0),
            )
            .child(
                text("COMMAND")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .grow(1.0),
            )
            .child(
                text("CPU")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .w(64.0),
            )
            .child(
                text("MEM")
                    .font(type_::LABEL)
                    .color(t.text_secondary)
                    .w(72.0),
            ),
    );

    let mut last_group: Option<ProcessGroup> = None;
    for (i, p) in s.processes.iter().take(MAX_VISIBLE_PROCESSES).enumerate() {
        if last_group != Some(p.group) {
            let label = match p.group {
                ProcessGroup::Application => "Applications",
                ProcessGroup::Background => "Background",
            };
            let count = s.processes.iter().filter(|x| x.group == p.group).count();
            table = table.child(
                text(format!("{label} ({count})"))
                    .key(format!("group-{label}"))
                    .font(type_::LABEL)
                    .color(tok::accent(0, true))
                    .px(space::S2)
                    .py(4.0),
            );
            last_group = Some(p.group);
        }
        table = table.child(process_row(p, i == s.proc_selected, i, t));
    }
    if s.processes.is_empty() {
        table = table.child(
            text("No process data yet.")
                .font(type_::BODY)
                .color(t.text_secondary)
                .px(space::S2),
        );
    }

    root = root.child(table);
    root
}

fn process_row(p: &ProcessEntry, selected: bool, index: usize, t: tok::Theme) -> El {
    let bg = if selected { t.indicator } else { t.card };
    let group_mark = match p.group {
        ProcessGroup::Application => "●",
        ProcessGroup::Background => "○",
    };
    let mem_mb = p.mem_bytes / 1_048_576;
    let cmd = if p.cmdline.len() > 48 {
        format!("{}…", &p.cmdline[..48])
    } else if p.cmdline.is_empty() {
        p.exe.clone()
    } else {
        p.cmdline.clone()
    };
    let pid = p.pid;
    row()
        .key(format!("proc-{pid}-{index}"))
        .w_full()
        .h(30.0)
        .px(space::S2)
        .gap(space::S2)
        .center_y()
        .radius(radius::SM)
        .fill(bg)
        .hover(t.hover)
        .on_press(move |s: &mut AppState| {
            s.proc_selected = index;
        })
        .child(
            text(group_mark)
                .font(type_::LABEL)
                .color(t.text_secondary)
                .w(20.0),
        )
        .child(
            text(format!("{pid}"))
                .font(type_::LABEL)
                .color(t.text_secondary)
                .w(64.0),
        )
        .child(
            text(p.name.clone())
                .font(type_::BODY)
                .color(t.text)
                .w(180.0)
                .shrink(),
        )
        .child(
            text(cmd)
                .font(type_::LABEL)
                .color(t.text_secondary)
                .grow(1.0)
                .shrink(),
        )
        .child(
            text(format!("{:.1}", p.cpu_percent))
                .font(type_::LABEL)
                .color(t.text)
                .w(64.0),
        )
        .child(
            text(format!("{mem_mb} MB"))
                .font(type_::LABEL)
                .color(t.text)
                .w(72.0),
        )
}

fn status_bar(s: &AppState, t: tok::Theme) -> El {
    row()
        .key("status")
        .h(32.0)
        .w_full()
        .px(16.0)
        .center_y()
        .justify_between()
        .fill(t.card)
        .child(
            text(s.status.clone())
                .font(type_::LABEL)
                .color(t.text_secondary)
                .shrink(),
        )
        .child(
            text(format!(
                "CPU {:.1}% • MEM {:.1}% • {} procs",
                s.stats.cpu_percent,
                s.stats.mem_percent(),
                s.stats.process_count
            ))
            .font(type_::LABEL)
            .color(t.text_secondary),
        )
}

fn section_title(title: &str, t: tok::Theme) -> El {
    text(title.to_string()).font(type_::TITLE).color(t.text)
}

fn info_card(label: &str, value: String, t: tok::Theme) -> El {
    col()
        .key(format!("info-{label}"))
        .grow(1.0)
        .min_w(0.0)
        .h(72.0)
        .px(space::S3)
        .py(space::S2)
        .gap(space::S1)
        .radius(radius::MD)
        .fill(t.card)
        .child(
            text(label.to_string())
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
        .child(text(value).font(type_::BODY).color(t.text))
}

fn gauge_card(label: &str, detail: String, ratio: f32, color: Color, t: tok::Theme) -> El {
    col()
        .key(format!("gauge-{label}"))
        .grow(1.0)
        .min_w(0.0)
        .px(space::S3)
        .py(space::S3)
        .gap(space::S2)
        .radius(radius::MD)
        .fill(t.card)
        .child(
            row()
                .w_full()
                .justify_between()
                .child(
                    text(label.to_string())
                        .font(type_::LABEL)
                        .color(t.text_secondary),
                )
                .child(text(detail).font(type_::LABEL).color(t.text)),
        )
        .child(bar(ratio, color, t))
}

fn bar(ratio: f32, color: Color, t: tok::Theme) -> El {
    let ratio = ratio.clamp(0.0, 1.0);
    let filled = ratio.max(0.0001);
    let empty = (1.0 - ratio).max(0.0001);
    row()
        .h(8.0)
        .w_full()
        .radius(4.0)
        .fill(t.control_off)
        .child(el().h(8.0).radius(4.0).fill(color).grow(filled))
        .child(el().h(8.0).grow(empty))
}

fn action_button(
    key: &str,
    label: &str,
    primary: bool,
    t: tok::Theme,
    action: impl Fn(&mut AppState) + 'static,
) -> El {
    el().key(key.to_string())
        .role("button")
        .label(label.to_string())
        .focusable(true)
        .h(30.0)
        .px(space::S3)
        .center()
        .radius(radius::MD)
        .fill(if primary { accent() } else { t.control_off })
        .hover(if primary {
            accent().alpha(0.88)
        } else {
            t.hover
        })
        .press(t.press)
        .on_press(action)
        .child(
            text(label.to_string())
                .font(type_::LABEL)
                .color(if primary { Color::WHITE } else { t.text })
                .a11y_hidden(),
        )
}

pub fn run() {
    let waker: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));
    let timer_waker = waker.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(REFRESH_EVERY);
        if let Some(w) = timer_waker.lock().unwrap().as_ref() {
            w();
        }
    });

    let init_waker = waker.clone();
    let mut spec = AppSpec::<AppState> {
        scenes: &[
            ("summary", |s| {
                s.view = View::Summary;
            }),
            ("cpu", |s| {
                s.view = View::Cpu;
            }),
            ("processes", |s| {
                s.view = View::Processes;
                s.refresh_processes();
            }),
        ],
        ..AppSpec::new("taskman", (1180.0, 760.0), || unreachable!(), view)
    };
    spec.on_key = Some(on_key);
    spec.setup = Some(|s: &mut AppState, wk: Waker| {
        *s.waker.lock().unwrap() = Some(wk);
    });
    spec.poll = Some(|s: &mut AppState, _, _tx: &mut Tx| {
        let before = s.last_refresh;
        s.tick();
        s.last_refresh != before
    });

    App::new(spec)
        .titlebar(Titlebar::new(44.0))
        .init(move || AppState::new(init_waker))
        .run();
}
