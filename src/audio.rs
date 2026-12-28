\pub fn play(id: String, position: f32, timestamp: u64) -> Option<std::process::Child> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("Failed to get current timestamp")
        .as_millis() as u64;
    let path = dirs::home_dir()
        .expect("Failed to get home directory")
        .join(format!("Music/.mellifluous/{}.mp3", id));
    if !path.exists() {
        eprintln!("Music file not found: {}", path.display());
        return None;
    }
    let lag = now.saturating_sub(timestamp);
    Some(std::process::Command::new("mpv")
        .arg("--no-video")
        .arg(format!("--start={}", position + (lag as f32 / 1000.0)))
        .arg(path)
        .stdin(std::process::Stdio::null())
        .spawn()
        .expect("Failed to play music"))
    
}
pub fn stop(mut process: std::process::Child) {
    process.kill().expect("Failed to stop music");
    process.wait().expect("Failed to wait for music to stop");
    
}