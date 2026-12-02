use crate::indexer::IndexEntry;
use std::path::Path;
use std::process::Command;

pub fn launch_entry(entry: &IndexEntry) -> Result<String, String> {
    if let Some(sys) = entry.sys_cmd {
        return run_system_cmd(sys);
    }
    open_with_shell(&entry.path)
}

pub fn open_with_shell(path: &Path) -> Result<String, String> {
    Command::new("cmd")
        .args(["/C", "start", "", &path.to_string_lossy()])
        .spawn()
        .map(|_| format!("Launched {}", path.display()))
        .map_err(|e| format!("Failed to launch: {e}"))
}

pub fn reveal_in_explorer(path: &Path) -> Result<String, String> {
    Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn()
        .map(|_| format!("Revealed {}", path.display()))
        .map_err(|e| format!("Explorer failed: {e}"))
}

pub fn run_powershell_command(cmd: &str) -> Result<String, String> {
    Command::new("cmd")
        .args(["/C", "start", "powershell", "-NoExit", "-Command", cmd])
        .spawn()
        .map(|_| format!("Executed: {cmd}"))
        .map_err(|e| format!("Shell error: {e}"))
}

pub fn open_url(url: &str) -> Result<String, String> {
    Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn()
        .map(|_| format!("Opened {url}"))
        .map_err(|e| format!("Failed to open URL: {e}"))
}

fn run_system_cmd(cmd: &str) -> Result<String, String> {
    match cmd {
        "sys:fastnotepad" => {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    let candidate = dir.join("fastNotepad.exe");
                    if candidate.exists() {
                        return Command::new(candidate)
                            .spawn()
                            .map(|_| "Launched fastNotepad".to_string())
                            .map_err(|e| e.to_string());
                    }
                }
            }
            Command::new("notepad")
                .spawn()
                .map(|_| "Launched Notepad".to_string())
                .map_err(|e| e.to_string())
        }
        "sys:taskmgr" => spawn_simple("taskmgr", &[]),
        "sys:powershell" => spawn_simple("cmd", &["/C", "start", "powershell"]),
        "sys:cmd" => spawn_simple("cmd", &["/C", "start", "cmd"]),
        "sys:control" => spawn_simple("control", &[]),
        "sys:settings" => open_url("ms-settings:"),
        "sys:devmgmt" => spawn_simple("cmd", &["/C", "start", "devmgmt.msc"]),
        "sys:regedit" => spawn_simple("cmd", &["/C", "start", "regedit"]),
        "sys:lock" => spawn_simple("rundll32.exe", &["user32.dll,LockWorkStation"]),
        "sys:restart_explorer" => {
            let _ = Command::new("taskkill").args(["/F", "/IM", "explorer.exe"]).status();
            spawn_simple("explorer.exe", &[])
        }
        _ => Ok(String::new()),
    }
}

fn spawn_simple(bin: &str, args: &[&str]) -> Result<String, String> {
    Command::new(bin)
        .args(args)
        .spawn()
        .map(|_| format!("Executed {bin}"))
        .map_err(|e| format!("Failed {bin}: {e}"))
}
