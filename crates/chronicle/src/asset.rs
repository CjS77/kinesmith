//! Asset paths: a `file` or `terminal` event's `path` points into the `assets/` folder beside the chronicle (spec §3).

use std::path::{Component, Path};

use crate::{ChronicleFault, Event, EventKind};

/// The asset path an event refers to, if it is a kind that has one.
pub(crate) fn asset_path(event: &Event) -> Option<&str> {
    match &event.kind {
        EventKind::File(file) => Some(&file.path),
        EventKind::Terminal(terminal) => Some(&terminal.path),
        _ => None,
    }
}

/// Refuses a path that is not relative, does not start with `assets`, or has a `..` component.
pub(crate) fn check_shape(line: usize, path: &str) -> Result<(), ChronicleFault> {
    let mut components = Path::new(path).components();
    let in_assets = components.next() == Some(Component::Normal("assets".as_ref()));
    let escapes = components.any(|c| c == Component::ParentDir);
    if in_assets && !escapes {
        Ok(())
    } else {
        Err(ChronicleFault::new(
            line,
            format!("the path \"{path}\" must be relative, inside assets/, and without \"..\""),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refusal(path: &str) -> String {
        check_shape(2, path).unwrap_err().message
    }

    fn expected(path: &str) -> String {
        format!("the path \"{path}\" must be relative, inside assets/, and without \"..\"")
    }

    #[test]
    fn accepts_a_path_inside_assets() {
        assert!(check_shape(2, "assets/a.pdf").is_ok());
        assert!(check_shape(2, "assets/deep/a.cast").is_ok());
    }

    #[test]
    fn refuses_an_absolute_path() {
        assert_eq!(refusal("/assets/a.pdf"), expected("/assets/a.pdf"));
    }

    #[test]
    fn refuses_a_path_outside_assets() {
        assert_eq!(refusal("other/a.pdf"), expected("other/a.pdf"));
        assert_eq!(refusal("./assets/a.pdf"), expected("./assets/a.pdf"));
    }

    #[test]
    fn refuses_a_parent_escape() {
        assert_eq!(refusal("assets/../secret.txt"), expected("assets/../secret.txt"));
    }

    #[test]
    fn the_fault_names_the_path_on_its_line() {
        assert_eq!(
            check_shape(7, "/etc/passwd").unwrap_err(),
            ChronicleFault::new(7, expected("/etc/passwd"))
        );
    }
}
