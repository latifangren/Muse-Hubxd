use std::{ffi::OsStr, path::Path};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use super::ProfileRow;

pub(super) fn profile_process_status(row: &ProfileRow, is_running: bool) -> &'static str {
    if is_running {
        "active"
    } else if row.storage_kind == "existing" {
        "not_tracked"
    } else {
        "closed"
    }
}

pub(super) fn row_matches_process(system: &System, row: &ProfileRow) -> bool {
    if row.storage_kind == "managed" {
        return row
            .last_known_pid
            .and_then(|pid| u32::try_from(pid).ok())
            .map(Pid::from_u32)
            .and_then(|pid| system.process(pid))
            .is_some_and(|process| {
                is_chrome_process(process.name())
                    && matches_profile_process(
                        process.cmd(),
                        Path::new(&row.data_dir_path),
                        "Default",
                        false,
                    )
            });
    }
    let Some(root) = row.user_data_root_path.as_deref().map(Path::new) else {
        return false;
    };
    system.processes().values().any(|process| {
        is_chrome_process(process.name())
            && matches_profile_process(process.cmd(), root, &row.chrome_profile_directory, true)
    })
}

fn is_chrome_process(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_ascii_lowercase();
    name.contains("chrome") || name.contains("chromium")
}

pub(super) fn process_matches_profile(
    pid: Pid,
    user_data_root: &Path,
    profile_directory: &str,
    require_profile_directory: bool,
) -> bool {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    system.process(pid).is_some_and(|process| {
        is_chrome_process(process.name())
            && matches_profile_process(
                process.cmd(),
                user_data_root,
                profile_directory,
                require_profile_directory,
            )
    })
}

fn matches_profile_process(
    command: &[std::ffi::OsString],
    user_data_root: &Path,
    profile_directory: &str,
    require_profile_directory: bool,
) -> bool {
    let expected_root = user_data_root.to_string_lossy();
    let has_matching_root = command.iter().any(|argument| {
        argument
            .to_string_lossy()
            .strip_prefix("--user-data-dir=")
            .is_some_and(|actual| {
                actual
                    .trim_matches('"')
                    .eq_ignore_ascii_case(expected_root.as_ref())
            })
    });
    let has_matching_profile = command.iter().any(|argument| {
        argument
            .to_string_lossy()
            .strip_prefix("--profile-directory=")
            .is_some_and(|actual| actual.trim_matches('"') == profile_directory)
    });
    has_matching_root && (!require_profile_directory || has_matching_profile)
}
