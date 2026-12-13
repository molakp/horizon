//! Opt-in offline play with the player's own game files: no Microsoft account, no session, a
//! local player name (the game derives vanilla's offline UUID from it). Single player, LAN and
//! offline-mode servers only: an online-mode server still asks the game for a session it doesn't
//! have, so nothing here gets around Mojang's or Microsoft's authentication.
//!
//! Turned on by `HORIZON_LAUNCHER_OFFLINE=1`, or by an `offline-play.txt` file in the launcher's
//! data folder. Its first `name:` line (or `HORIZON_LAUNCHER_OFFLINE_NAME`) is the player name;
//! without one the game keeps a generated `PlayerNNNNN` in `horizon-player.txt`.
//! The game's files must already be prepared from the player's own install: this mode downloads
//! nothing from Mojang (that stays an owner's).
use std::path::{Path, PathBuf};
use std::process::Command;

pub const ENV: &str = "HORIZON_LAUNCHER_OFFLINE";
pub const NAME_ENV: &str = "HORIZON_LAUNCHER_OFFLINE_NAME";
pub const FILE: &str = "offline-play.txt";
pub const NOTICE: &str =
    "Playing offline with your own game files: single player, LAN and offline-mode servers only.";

/// The file that turns the mode on, in the launcher's data folder.
pub fn file() -> PathBuf {
    crate::backend::data_dir().join(FILE)
}

/// Whether Play skips the account check this time.
pub fn enabled() -> bool {
    enabled_with(std::env::var_os(ENV).as_deref(), &file())
}

fn enabled_with(env: Option<&std::ffi::OsStr>, file: &Path) -> bool {
    match env.and_then(std::ffi::OsStr::to_str) {
        Some("1") => true,
        Some("0") => false,
        _ => file.is_file(),
    }
}

/// The player name asked for, when it is a valid one.
pub fn name() -> Option<String> {
    let env = std::env::var(NAME_ENV).ok();
    let text = std::fs::read_to_string(file()).ok();
    name_from(env.as_deref(), text.as_deref())
}

fn name_from(env: Option<&str>, file_text: Option<&str>) -> Option<String> {
    env.map(str::trim)
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            file_text?.lines().find_map(|line| {
                line.trim_end_matches('\r')
                    .strip_prefix("name:")
                    .map(|n| n.trim().to_owned())
            })
        })
        .filter(|n| valid_name(n))
}

/// A name vanilla accepts for an offline player, kept to the characters every server takes.
fn valid_name(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// The game's command for an offline launch: no session reaches it, only the local name.
pub fn mark(cmd: &mut Command) {
    cmd.env_remove("HORIZON_SESSION_FILE")
        .env_remove("HORIZON_ACCOUNT_SESSIONS");
    if let Some(name) = name() {
        cmd.env("HORIZON_PLAYER_NAME", name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn env_wins_over_the_file_and_the_file_turns_it_on() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE);
        assert!(!enabled_with(None, &file));
        assert!(enabled_with(Some(OsStr::new("1")), &file));
        std::fs::write(&file, "").unwrap();
        assert!(enabled_with(None, &file));
        assert!(!enabled_with(Some(OsStr::new("0")), &file));
    }

    #[test]
    fn name_comes_from_env_then_file_and_bad_names_are_dropped() {
        assert_eq!(
            name_from(Some("Steve"), Some("name:Alex")).as_deref(),
            Some("Steve")
        );
        assert_eq!(
            name_from(None, Some("# me\nname: Alex\r\n")).as_deref(),
            Some("Alex")
        );
        assert_eq!(name_from(Some("bad name"), None), None);
        assert_eq!(name_from(None, Some("name:WayTooLongForMinecraft")), None);
        assert_eq!(name_from(None, None), None);
    }
}
