//! Docker, through its own command: images and volumes without a container, build cache. Never a remote Docker, never started on purpose.

use std::os::unix::net::UnixStream;
use std::path::Path;

use serde::Deserialize;

use crate::mac::{Mac, output};
use crate::model::{Item, Kind, Level, Note, Place, Project, Removal, RuleName};

const MIN: u64 = 20_000_000;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Usage {
    #[serde(default)]
    images: Option<Vec<Image>>,
    #[serde(default)]
    volumes: Option<Vec<Volume>>,
    #[serde(default)]
    build_cache: Option<Vec<Cache>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Image {
    #[serde(rename = "ID")]
    id: String,
    containers: String,
    repository: String,
    tag: String,
    unique_size: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Volume {
    name: String,
    links: String,
    size: String,
    #[serde(default)]
    labels: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Cache {
    size: String,
    #[serde(default)]
    in_use: serde_json::Value,
    #[serde(default)]
    shared: serde_json::Value,
}

/// "477.4MB" in bytes; Docker counts in thousands.
fn bytes(text: &str) -> u64 {
    let split = text
        .find(|letter: char| letter.is_ascii_alphabetic())
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let scale = match unit.to_ascii_uppercase().as_str() {
        "KB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        "TB" => 1e12,
        _ => 1.0,
    };
    number
        .trim()
        .parse::<f64>()
        .map_or(0, |number| (number * scale) as u64)
}

/// Docker writes its yes and no as text or as a boolean.
fn yes(value: &serde_json::Value) -> bool {
    value
        .as_bool()
        .unwrap_or_else(|| value.as_str() == Some("true"))
}

/// The database engine a volume's name gives away.
fn engine(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    [
        ("postgres", "PostgreSQL"),
        ("pgsql", "PostgreSQL"),
        ("pgdata", "PostgreSQL"),
        ("mariadb", "MariaDB"),
        ("mysql", "MySQL"),
        ("mongo", "MongoDB"),
        ("redis", "Redis"),
        ("elastic", "Elasticsearch"),
        ("clickhouse", "ClickHouse"),
    ]
    .iter()
    .find(|(hint, _)| name.contains(hint))
    .map(|(_, engine)| *engine)
}

fn label<'a>(labels: &'a str, key: &str) -> Option<&'a str> {
    labels
        .split(',')
        .find_map(|label| label.strip_prefix(key)?.strip_prefix('='))
}

/// A Docker on this Mac, already running.
pub struct Local {
    command: &'static str,
    host: String,
}

impl Local {
    pub fn find() -> Option<Self> {
        let places = [
            "/usr/local/bin/docker",
            "/opt/homebrew/bin/docker",
            "/Applications/Docker.app/Contents/Resources/bin/docker",
        ];
        let command = places.into_iter().find(|path| Path::new(path).exists())?;
        let host = output(
            command,
            &[
                "context",
                "inspect",
                "--format",
                "{{.Endpoints.docker.Host}}",
            ],
        )
        .trim()
        .to_owned();
        UnixStream::connect(host.strip_prefix("unix://")?).ok()?;
        Some(Self { command, host })
    }

    /// The address is always given: switching Docker in the meantime sends nothing elsewhere.
    pub fn ask(&self, args: &[&str]) -> std::process::Command {
        let mut command = std::process::Command::new(self.command);
        command
            .args(["--host", &self.host])
            .args(args)
            .stdin(std::process::Stdio::null());
        command
    }
}

/// Docker's answer, if it is running; it takes a second to count.
pub fn ask(mac: &Mac) -> Option<Usage> {
    let docker = is_running(mac).then(Local::find)??;
    let answer = docker
        .ask(&["system", "df", "-v", "--format", "json"])
        .output()
        .ok()?;
    serde_json::from_slice(&answer.stdout).ok()
}

fn item(kind: Kind, name: &str, size: u64, level: Level, place: Place) -> Item {
    Item {
        id: format!("{kind:?}:{name}"),
        tech: kind.tech(),
        kind,
        name: name.to_owned(),
        path: name.to_owned(),
        bytes: size,
        level,
        removal: Removal::Delete,
        idle: None,
        project: None,
        worktree: None,
        notes: Vec::new(),
        parts: Vec::new(),
        rule: RuleName::of(kind, level, None),
        place,
        owner: None,
    }
}

/// One line per image, even with several names: removing only one would give nothing back.
fn images(images: Vec<Image>) -> Vec<Item> {
    let mut by_id: Vec<(Image, Vec<String>)> = Vec::new();
    for image in images.into_iter().filter(|image| image.containers == "0") {
        let name =
            (image.repository != "<none>").then(|| format!("{}:{}", image.repository, image.tag));
        match by_id.iter_mut().find(|(known, _)| known.id == image.id) {
            Some((_, names)) => names.extend(name),
            None => by_id.push((image, name.into_iter().collect())),
        }
    }
    let line = |(image, names): (Image, Vec<String>)| {
        let size = bytes(&image.unique_size);
        match names.first().cloned() {
            Some(name) => item(
                Kind::DockerImage,
                &name,
                size,
                Level::Check,
                Place::Images(names),
            ),
            None => {
                let short: String = image
                    .id
                    .trim_start_matches("sha256:")
                    .chars()
                    .take(12)
                    .collect();
                item(
                    Kind::DockerImage,
                    &short,
                    size,
                    Level::Safe,
                    Place::Images(vec![image.id]),
                )
            }
        }
    };
    by_id.into_iter().map(line).collect()
}

pub fn items(usage: Usage, projects: &[Project]) -> Vec<Item> {
    let images = images(usage.images.unwrap_or_default());
    let volumes = usage
        .volumes
        .unwrap_or_default()
        .into_iter()
        .filter(|volume| volume.links == "0")
        .map(|volume| {
            let engine = engine(&volume.name);
            let mut item = item(
                if engine.is_some() {
                    Kind::DockerDatabase
                } else {
                    Kind::DockerVolume
                },
                &volume.name,
                bytes(&volume.size),
                Level::Careful,
                Place::Volume(volume.name.clone()),
            );
            item.notes.extend(engine.map(|engine| Note::Database {
                engine: engine.to_owned(),
            }));
            item.project = label(&volume.labels, "com.docker.compose.project")
                .and_then(|name| projects.iter().find(|project| project.id == name))
                .map(|project| project.id.clone());
            item
        });
    let cache = usage
        .build_cache
        .unwrap_or_default()
        .iter()
        .filter(|cache| !yes(&cache.in_use) && !yes(&cache.shared))
        .map(|cache| bytes(&cache.size))
        .sum();
    images
        .into_iter()
        .chain(volumes)
        .chain([item(
            Kind::DockerCache,
            "Docker",
            cache,
            Level::Safe,
            Place::BuildCache,
        )])
        .filter(|item| item.bytes >= MIN)
        .collect()
}

/// The running programs are enough to tell if Docker is on; without it, nothing to show.
fn is_running(mac: &Mac) -> bool {
    mac.processes.iter().any(|command| {
        command.contains("OrbStack")
            || command.contains("com.docker.backend")
            || command.contains("colima")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const USAGE: &str = r#"{"Images":[
        {"ID":"sha256:5a00baf9c46beeb6e69a","Containers":"0","Repository":"<none>","Tag":"<none>","UniqueSize":"1.5GB"},
        {"ID":"sha256:aa","Containers":"0","Repository":"node","Tag":"20","UniqueSize":"477.4MB"},
        {"ID":"sha256:aa","Containers":"0","Repository":"base","Tag":"1","UniqueSize":"477.4MB"},
        {"ID":"sha256:bb","Containers":"2","Repository":"used","Tag":"1","UniqueSize":"9GB"}],
      "Volumes":[
        {"Name":"shop_pgdata","Links":"0","Size":"3.9GB","Labels":"a=b,com.docker.compose.project=shop"},
        {"Name":"shop_uploads","Links":"0","Size":"2GB","Labels":""},
        {"Name":"live_mysql","Links":"1","Size":"5GB","Labels":""}],
      "BuildCache":[{"Size":"6GB","InUse":"false","Shared":"false"},{"Size":"1GB","InUse":"true","Shared":"false"}]}"#;

    fn found() -> Vec<Item> {
        let shop = Project {
            id: "shop".into(),
            path: "~/shop".into(),
            idle: 0,
            unpushed: 0,
            worktrees: 0,
        };
        items(
            serde_json::from_str(USAGE).expect("Docker's answer"),
            &[shop],
        )
    }

    #[test]
    fn never_shows_what_a_container_uses() {
        let names: Vec<String> = found().into_iter().map(|item| item.name).collect();
        assert_eq!(
            names,
            [
                "5a00baf9c46b",
                "node:20",
                "shop_pgdata",
                "shop_uploads",
                "Docker"
            ]
        );
    }

    #[test]
    fn an_image_with_two_names_counts_once_and_keeps_both() {
        let place = |name: &str| {
            found()
                .into_iter()
                .find(|item| item.name == name)
                .expect("image")
                .place
        };
        assert_eq!(
            place("node:20"),
            Place::Images(vec!["node:20".into(), "base:1".into()])
        );
        assert_eq!(
            place("5a00baf9c46b"),
            Place::Images(vec!["sha256:5a00baf9c46beeb6e69a".into()])
        );
    }

    #[test]
    fn a_volume_always_needs_care() {
        let items = found();
        assert!(
            items
                .iter()
                .filter(|item| matches!(item.kind, Kind::DockerVolume | Kind::DockerDatabase))
                .all(|item| item.level == Level::Careful)
        );
        let base = items
            .iter()
            .find(|item| item.name == "shop_pgdata")
            .expect("volume");
        assert_eq!(
            base.notes,
            [Note::Database {
                engine: "PostgreSQL".into()
            }]
        );
        assert_eq!(base.project.as_deref(), Some("shop"));
    }

    #[test]
    fn reads_docker_sizes() {
        assert_eq!(bytes("477.4MB"), 477_400_000);
        assert_eq!(bytes("0B"), 0);
        assert_eq!(found().last().map(|item| item.bytes), Some(6_000_000_000));
    }
}
