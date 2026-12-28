mod audio;

#[derive(Debug, PartialEq)]
enum PlayerCommand {
    Play { id: String, position: f32, timestamp: u64 },
    Stop,
}

fn parse(line: &str) -> Option<PlayerCommand> {
    if line.contains("[FLog::SingleSurfaceApp] leaveUGCGameInternal") {
        return Some(PlayerCommand::Stop);
    }
    if !dirs::config_dir().expect("Failed to get config directory").join("mellifluous").exists() {
        std::fs::create_dir_all(dirs::config_dir().expect("Failed to get config directory").join("mellifluous")).expect("Failed to create mellifluous config directory");
    }
    let mut exceptions = String::new();
    if dirs::config_dir().expect("Failed to get config directory").join("mellifluous/exceptions.txt").exists() {
        exceptions = std::fs::read_to_string(dirs::config_dir().expect("Failed to get config directory").join("mellifluous/exceptions.txt")).expect("Failed to read mellifluous exceptions file");
    }
    let (_, line) = line.split_once("mellifluous-player")?;
    let line = match line.split_once("mellifluous-end") {
        Some((line, _)) => line.trim(),
        None => {
            eprintln!("Mellifluous command is missing the mellifluous-end tag. Contact the maps owner to fix this. \nIf you are the map owner, please fix your mellifluous command or consider using the modulescript to generate commands for you. \nRegular music will still play.");
            return None;
        }
    };

    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() {
        ["play", id, position, timestamp] => {
            if exceptions.lines().any(|exception| id.contains(exception)) {
                eprintln!("{} is in the exceptions list. Regular music will play. You can remove the ID from ~/.config/mellifluous/exceptions.txt to resume custom music.", id);
                return None;
            }
            if id.contains("..") || id.contains('/') || id.contains('\\') {
                eprintln!("CRITICAL WARNING: INVALID ID: {} CONTAINS CHARACTERS THAT COULD BE USED FOR PATH TRAVERSAL.", id); 
                return None;
            }
            let position: f32 = position.parse().ok()?;
            if !position.is_finite() || position < 0.0 { return None;}
            let timestamp = timestamp.parse().ok()?;
            Some(PlayerCommand::Play { id: id.to_string(), position, timestamp })
        },
        ["stop"] => Some(PlayerCommand::Stop),
        _ => None,
    }
}

fn main() {
    if !dirs::home_dir().expect("Failed to get home directory").join("Music/.mellifluous").exists() {
        std::fs::create_dir_all(dirs::home_dir().expect("Failed to get home directory").join("Music/.mellifluous")).expect("Failed to create Music/.mellifluous directory");
    }
    let mut buf = String::new();
    let mut audio_process: Option<std::process::Child> = None;
    loop {
        buf.clear();
        match std::io::stdin().read_line(&mut buf) {
            Ok(0) => break, // EOF
            Ok(_) => (),
            Err(e) => {
                if e.kind() == std::io::ErrorKind::InvalidData {
                    continue;
                } else {
                    break;
                }
            }
        }

        if let Some(command) = parse(&buf) {
            let process_finished = match audio_process.as_mut() {
                Some(process) => process.try_wait().expect("Failed to check if music is still playing").is_some(),
                None => false,
            };
            if process_finished {
                audio_process = None;
            }
            match command {
                PlayerCommand::Play { id, position, timestamp } => {
                    if audio_process.is_some() {
                        eprintln!("Music is already playing. To prevent abuse, only the current track will be allowed to play until it is stopped.");
                        continue;
                    }
                    audio_process = audio::play(id, position, timestamp);
                },
                PlayerCommand::Stop => {
                    if audio_process.is_some() {
                        audio::stop(audio_process.take().unwrap());
                    } else {
                        eprintln!("No music is currently playing.");
                    }
                }
            }
        }
    }
    if let Some(process) = audio_process.take() {
        audio::stop(process);
    }
}

#[test]
fn rejects_negative_position() {
    let input = "mellifluous-player play test -5 1798000000000 mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn rejects_nan_position() {
    let input = "mellifluous-player play test NaN 1798000000000 mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn accepts_position_zero() {
    let input = "mellifluous-player play test 0 1798000000000 mellifluous-end";
    assert_eq!(parse(input), Some(PlayerCommand::Play { id: "test".to_string(), position: 0.0, timestamp: 1798000000000 }));
}

#[test]
fn rejects_negative_timestamp() {
    let input = "mellifluous-player play test 0 -1798000000000 mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn rejects_nan_timestamp() {
    let input = "mellifluous-player play test 0 NaN mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn accepts_realisitc_log() {
    let input = "[ROBLOX LOG] [WEIRD OUTPUT OR WHATEVER ROBLOX DOES IDK] mellifluous-player play test 0 1798000000000 mellifluous-end [ROBLOX LOG] [WEIRD OUTPUT OR WHATEVER ROBLOX DOES IDK]";
    assert_eq!(parse(input), Some(PlayerCommand::Play { id: "test".to_string(), position: 0.0, timestamp: 1798000000000 }));
}

#[test]
fn rejects_infinite_position() {
    let input = "mellifluous-player play test inf 1798000000000 mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn rejects_infinite_timestamp() {
    let input = "mellifluous-player play test 0 inf mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn rejects_bad_id() {
    let input = "mellifluous-player play ../test 0 1798000000000 mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn accepts_ordinary_command() {
    let input = "mellifluous-player play test 0 1798000000000 mellifluous-end";
    assert_eq!(parse(input), Some(PlayerCommand::Play { id: "test".to_string(), position: 0.0, timestamp: 1798000000000 }));
}

#[test]
fn rejects_no_id() {
    let input = "mellifluous-player play 0 1798000000000 mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn rejects_no_end_tag() {
    let input = "mellifluous-player play test 0 1798000000000";
    assert_eq!(parse(input), None);
}

#[test]
fn rejects_no_start_tag() {
    let input = "play test 0 1798000000000 mellifluous-end";
    assert_eq!(parse(input), None);
}

#[test]
fn accepts_stop() {
    let input = "mellifluous-player stop mellifluous-end";
    assert_eq!(parse(input), Some(PlayerCommand::Stop));
}

#[test]
fn stops_on_game_exit() {
    let input = "info: Roblox: 2026-12-28T02:58:40.210Z,22.210901,a11cb6c0,6 [FLog::SingleSurfaceApp] leaveUGCGameInternal";
    assert_eq!(parse(input), Some(PlayerCommand::Stop));
}