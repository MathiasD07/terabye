//! What Docker keeps on its side. Never `--force` on an image or a volume: Docker then refuses whatever is still in use.

use scan::docker::Local;
use scan::model::Place;

use crate::Reason;

fn command(place: &Place) -> Option<Vec<&str>> {
    match place {
        Place::Images(names) => Some(
            ["image", "rm"]
                .into_iter()
                .chain(names.iter().map(String::as_str))
                .collect(),
        ),
        Place::Volume(name) => Some(vec!["volume", "rm", name]),
        // Here `--force` only skips the question asked in a terminal.
        Place::BuildCache => Some(vec!["builder", "prune", "--all", "--force"]),
        Place::Files(_) => None,
    }
}

/// A container, even stopped, uses it. Without this check, an image with two names would lose one before the refusal.
fn is_used(docker: &Local, names: &[String]) -> bool {
    names.iter().any(|name| {
        let answer = docker
            .ask(&[
                "ps",
                "--all",
                "--quiet",
                "--filter",
                &format!("ancestor={name}"),
            ])
            .output();
        !answer.is_ok_and(|answer| answer.status.success() && answer.stdout.is_empty())
    })
}

pub fn remove(place: &Place) -> Result<(), Reason> {
    let command = command(place).ok_or(Reason::Changed)?;
    let docker = Local::find().ok_or(Reason::Refused)?;
    if let Place::Images(names) = place
        && is_used(&docker, names)
    {
        return Err(Reason::Used);
    }
    let answer = docker.ask(&command).output().map_err(|_| Reason::Refused)?;
    if answer.status.success() {
        return Ok(());
    }
    let why = String::from_utf8_lossy(&answer.stderr).to_lowercase();
    if why.contains("no such") {
        return Ok(());
    }
    Err(if why.contains("in use") || why.contains("using") {
        Reason::Used
    } else {
        Reason::Refused
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_forces_an_image_or_a_volume() {
        let image = Place::Images(vec!["node:20".into(), "base:1".into()]);
        assert_eq!(
            command(&image),
            Some(vec!["image", "rm", "node:20", "base:1"])
        );
        assert_eq!(
            command(&Place::Volume("shop_pgdata".into())),
            Some(vec!["volume", "rm", "shop_pgdata"])
        );
    }
}
