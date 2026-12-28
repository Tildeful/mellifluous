// Mellifluous commands HAVE to be formatted as:
// mellifluous-player <function> [<id>] mellifluous-end
// where <function> is a string and <id> is an optional string.
// this is why we have a modulescript to generate commands so you dont have to worry about formatting them correctly.
// there is, of course, nothing stopping you from writing commands yourself, but make sure to check formatting.

mod display;
mod config;
mod audio;

#[derive(Debug, PartialEq)]
enum PlayerCommand {
    Play { id: String, position: f32, timestamp: u64 },
    Stop,
}

fn parse(line: &str) -> Option<PlayerCommand> {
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
    let mut buf = String::new();
    let mut audio_process: Option<std::process::Child> = None;
    loop {
        buf.clear();
        let eof = std::io::stdin().read_line(&mut buf).expect("Failed to read input");
        if eof == 0 {
            break;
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