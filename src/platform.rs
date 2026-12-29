use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub fn os_name() -> &'static str { "linux" }

#[cfg(target_os = "macos")]
pub fn os_name() -> &'static str { "mac" }

#[cfg(target_os = "windows")]
pub fn os_name() -> &'static str { "windows" }

fn sober_is_running() -> bool {
    let Ok(output) = std::process::Command::new("flatpak")
    .args(["ps", "--columns=application"])
    .output()
    else {
        return false;
    };
    String::from_utf8_lossy(&output.stdout).contains("Sober")
}

pub fn roblox_is_running() -> bool {
    if os_name() == "linux" {
        sober_is_running()
    } else if os_name() == "mac" {
        let Ok(output) = std::process::Command::new("pgrep")
        .args(["-x", "RobloxPlayer"])
        .output()
        else {
            eprintln!("Error: pgrep failed. this is probably a quirk with your mac. sorry /shrug");
            return false;
        };
        String::from_utf8(output.stdout).unwrap_or("".to_string()).len() >= 1
    } else {
        let Ok(output) = std::process::Command::new("tasklist").output()
        else {
            eprintln!("Error: tasklist failed. this is probably a quirk with your computer (maybe a debloat script removed it?)");
            return false;
        };
        String::from_utf8_lossy(&output.stdout).contains("RobloxPlayerBeta")
    }
}

pub fn log_dir() -> Option<PathBuf> {
    match os_name() {
        "windows" => {
            Some(dirs::data_local_dir()?.join("Roblox/logs"))
        }
        "mac" => {
            Some(dirs::home_dir()?.join("Library/Logs/Roblox"))
        }
        "linux" => {
            Some(dirs::home_dir()?.join(".var/app/org.vinegarhq.Sober/data/sober/appData/logs"))
        }
        _ => {
            None
        }

    }
}