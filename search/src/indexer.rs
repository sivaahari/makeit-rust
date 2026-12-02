use directories::UserDirs;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use std::thread;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    App,
    File,
    Dir,
    System,
}

impl EntryKind {
    pub fn badge(self) -> &'static str {
        match self {
            EntryKind::App => "APP",
            EntryKind::File => "FILE",
            EntryKind::Dir => "DIR",
            EntryKind::System => "SYS",
        }
    }
}

#[derive(Debug, Clone)]
pub struct IndexEntry {
    pub name: String,
    pub name_lower: String,
    pub path: PathBuf,
    pub path_display: String,
    pub kind: EntryKind,
    /// Optional built-in command identifier for System entries
    pub sys_cmd: Option<&'static str>,
}

#[derive(Default)]
pub struct IndexState {
    pub entries: Vec<IndexEntry>,
    pub indexing: bool,
}

const SKIP_DIRS: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    ".venv",
    "__pycache__",
    ".cargo",
    ".rustup",
    "$RECYCLE.BIN",
    "System Volume Information",
];

pub fn start_indexing(state: Arc<RwLock<IndexState>>) {
    {
        let mut guard = state.write().unwrap();
        guard.entries.clear();
        guard.indexing = true;
        seed_system_entries(&mut guard.entries);
    }

    thread::spawn(move || {
        let mut seen = HashSet::<PathBuf>::new();
        let mut batch = Vec::with_capacity(256);

        // 1. Start Menu & Applications
        let mut app_roots = Vec::new();
        if let Ok(pd) = std::env::var("ProgramData") {
            app_roots.push(PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs"));
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            app_roots.push(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"));
        }

        for root in app_roots {
            if !root.exists() {
                continue;
            }
            for entry in WalkDir::new(&root)
                .max_depth(4)
                .into_iter()
                .filter_map(Result::ok)
            {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                if !matches!(ext.as_str(), "lnk" | "exe" | "url") {
                    continue;
                }
                if !seen.insert(path.to_path_buf()) {
                    continue;
                }
                let name = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("App")
                    .to_string();
                batch.push(IndexEntry {
                    name_lower: name.to_lowercase(),
                    name,
                    path_display: path.display().to_string(),
                    path: path.to_path_buf(),
                    kind: EntryKind::App,
                    sys_cmd: None,
                });
            }
        }
        flush_batch(&state, &mut batch);

        // 2. User directories & workspace
        let mut file_roots = Vec::new();
        if let Some(user_dirs) = UserDirs::new() {
            if let Some(d) = user_dirs.desktop_dir() {
                file_roots.push(d.to_path_buf());
            }
            if let Some(d) = user_dirs.document_dir() {
                file_roots.push(d.to_path_buf());
            }
            if let Some(d) = user_dirs.download_dir() {
                file_roots.push(d.to_path_buf());
            }
        }
        let work_dir = Path::new(r"D:\work");
        if work_dir.exists() {
            file_roots.push(work_dir.to_path_buf());
        }

        for root in file_roots {
            if !root.exists() {
                continue;
            }
            let walker = WalkDir::new(&root).max_depth(5).into_iter().filter_entry(|e| {
                if e.file_type().is_dir() {
                    let name = e.file_name().to_str().unwrap_or("");
                    return !SKIP_DIRS.iter().any(|s| s.eq_ignore_ascii_case(name));
                }
                true
            });

            for entry in walker.filter_map(Result::ok) {
                let path = entry.path();
                if path == root || !seen.insert(path.to_path_buf()) {
                    continue;
                }
                let is_dir = entry.file_type().is_dir();
                let name = entry.file_name().to_string_lossy().into_owned();
                batch.push(IndexEntry {
                    name_lower: name.to_lowercase(),
                    name,
                    path_display: path.display().to_string(),
                    path: path.to_path_buf(),
                    kind: if is_dir {
                        EntryKind::Dir
                    } else {
                        EntryKind::File
                    },
                    sys_cmd: None,
                });

                if batch.len() >= 256 {
                    flush_batch(&state, &mut batch);
                }
            }
        }

        flush_batch(&state, &mut batch);
        if let Ok(mut guard) = state.write() {
            guard.indexing = false;
        }
    });
}

fn flush_batch(state: &Arc<RwLock<IndexState>>, batch: &mut Vec<IndexEntry>) {
    if batch.is_empty() {
        return;
    }
    if let Ok(mut guard) = state.write() {
        guard.entries.append(batch);
    } else {
        batch.clear();
    }
}

fn seed_system_entries(out: &mut Vec<IndexEntry>) {
    let builtins: &[(&str, &str, &str)] = &[
        ("fastNotepad", "Launch fastNotepad Editor", "sys:fastnotepad"),
        ("Task Manager", "Windows Task Manager (taskmgr.exe)", "sys:taskmgr"),
        ("PowerShell", "Windows PowerShell", "sys:powershell"),
        ("Command Prompt", "Windows Command Prompt (cmd.exe)", "sys:cmd"),
        ("Control Panel", "Windows Control Panel", "sys:control"),
        ("Windows Settings", "System Settings (ms-settings:)", "sys:settings"),
        ("Device Manager", "Windows Device Manager", "sys:devmgmt"),
        ("Registry Editor", "Windows Registry Editor", "sys:regedit"),
        ("Lock Workstation", "Lock Windows session immediately", "sys:lock"),
        ("Restart Explorer", "Restart Windows Explorer shell", "sys:restart_explorer"),
        ("Reindex Search", "Rebuild fastSearch file & app index", "sys:reindex"),
    ];

    for &(name, desc, cmd) in builtins {
        out.push(IndexEntry {
            name: name.to_string(),
            name_lower: name.to_lowercase(),
            path: PathBuf::from(cmd),
            path_display: desc.to_string(),
            kind: EntryKind::System,
            sys_cmd: Some(cmd),
        });
    }
}
