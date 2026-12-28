pub fn play(id: String) -> Option<std::process::Child> {
    let path = dirs::home_dir()
        .expect("Failed to get home directory")
        .join(format!("Music/.mellifluous/{}.mp3", id));
    if !path.exists() {
        eprintln!("Music file not found: {}", path.display());
        return None;
    }
    Some(std::process::Command::new("mpv")
        .arg("--no-video")
        .arg(path)
        .stdin(std::process::Stdio::null())
        .spawn()
        .expect("Failed to play music"))
    
}
pub fn stop(mut process: std::process::Child) {
    process.kill().expect("Failed to stop music");
    process.wait().expect("Failed to wait for music to stop");
    
}