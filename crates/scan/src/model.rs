//! What the scan returns to the screen. Same names as `src/model/types.ts`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    /// Recreated on its own.
    Safe,
    Check,
    /// May lose something.
    Careful,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Tech {
    Rust,
    Node,
    Docker,
    Xcode,
    Android,
    Php,
    Python,
    Ai,
    Apps,
    Macos,
    /// Languages without a section of their own.
    Code,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    RustBuild,
    RustToolchain,
    CargoRegistry,
    NodeModules,
    NodeCache,
    WebBuild,
    TestBrowsers,
    DockerImage,
    DockerCache,
    DockerVolume,
    DockerDatabase,
    DerivedData,
    SimulatorApps,
    Simulator,
    DeviceSupport,
    GradleCache,
    Emulator,
    Vendor,
    ComposerCache,
    ProjectLog,
    Venv,
    PipCache,
    AiCache,
    AiHistory,
    AiModel,
    AppCache,
    AppUpdate,
    AppLeftover,
    AppClones,
    MacInstaller,
    MacLogs,
    CrashReport,
    /// The build of another language.
    CodeBuild,
    /// What another language downloaded.
    CodeCache,
}

impl Kind {
    pub fn tech(self) -> Tech {
        match self {
            Self::RustBuild | Self::RustToolchain | Self::CargoRegistry => Tech::Rust,
            Self::NodeModules | Self::NodeCache | Self::WebBuild | Self::TestBrowsers => Tech::Node,
            Self::DockerImage | Self::DockerCache | Self::DockerVolume | Self::DockerDatabase => {
                Tech::Docker
            }
            Self::DerivedData | Self::SimulatorApps | Self::Simulator | Self::DeviceSupport => {
                Tech::Xcode
            }
            Self::GradleCache | Self::Emulator => Tech::Android,
            Self::Vendor | Self::ComposerCache | Self::ProjectLog => Tech::Php,
            Self::Venv | Self::PipCache => Tech::Python,
            Self::AiCache | Self::AiHistory | Self::AiModel => Tech::Ai,
            Self::AppCache | Self::AppUpdate | Self::AppLeftover | Self::AppClones => Tech::Apps,
            Self::MacInstaller | Self::MacLogs | Self::CrashReport => Tech::Macos,
            Self::CodeBuild | Self::CodeCache => Tech::Code,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Removal {
    Delete,
    Trash,
    Admin,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub enum Note {
    /// A build is writing to it.
    Building,
    /// A running program comes from there, or works in it.
    Running {
        #[serde(skip_serializing_if = "Option::is_none")]
        by: Option<String>,
    },
    Open {
        app: String,
    },
    Database {
        engine: String,
    },
    Apparent {
        bytes: u64,
    },
    MobileFormats {
        bytes: u64,
    },
    Orphans {
        count: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Part {
    pub name: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Item {
    pub id: String,
    pub tech: Tech,
    pub kind: Kind,
    pub name: String,
    /// The path shown on screen, with `~` for the home folder.
    pub path: String,
    pub bytes: u64,
    pub level: Level,
    pub removal: Removal,
    /// Days since the last change, when known.
    pub idle: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree: Option<String>,
    pub notes: Vec<Note>,
    pub parts: Vec<Part>,
    /// The automatic rule that takes care of this item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<RuleName>,
    /// What is really deleted, kept in the engine: the screen only gives an identifier.
    #[serde(skip)]
    pub place: Place,
    /// The app that uses this item: it stays as long as the app is open.
    #[serde(skip)]
    pub owner: Option<App>,
}

impl Item {
    /// A build or a program is using it: nothing deletes it.
    pub fn is_locked(&self) -> bool {
        self.notes
            .iter()
            .any(|note| matches!(note, Note::Building | Note::Running { .. }))
    }
}

/// The cleanups that can run on their own. None targets what cannot be recreated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RuleName {
    Rust,
    Docker,
    Simulators,
    Caches,
    Sleepers,
}

impl RuleName {
    /// Packages nobody has touched for three months.
    const ASLEEP: u32 = 90;

    pub fn of(kind: Kind, level: Level, idle: Option<u32>) -> Option<Self> {
        match kind {
            Kind::RustBuild => Some(Self::Rust),
            Kind::DockerCache | Kind::DockerImage if level == Level::Safe => Some(Self::Docker),
            Kind::SimulatorApps => Some(Self::Simulators),
            Kind::NodeCache
            | Kind::ComposerCache
            | Kind::PipCache
            | Kind::GradleCache
            | Kind::CargoRegistry
            | Kind::CodeCache
                if level == Level::Safe =>
            {
                Some(Self::Caches)
            }
            Kind::NodeModules | Kind::Vendor | Kind::Venv | Kind::CodeBuild
                if idle.is_some_and(|idle| idle >= Self::ASLEEP) =>
            {
                Some(Self::Sleepers)
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Files(Vec<PathBuf>),
    /// Every name of a Docker image, or its code if it has none.
    Images(Vec<String>),
    Volume(String),
    BuildCache,
}

impl Place {
    /// The files to delete; none for what Docker keeps on its side.
    pub fn files(&self) -> &[PathBuf] {
        match self {
            Self::Files(files) => files,
            _ => &[],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub name: String,
    /// `com.vendor.app`
    pub id: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Project {
    pub id: String,
    pub path: String,
    pub idle: u32,
    pub unpushed: u32,
    pub worktrees: usize,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Disk {
    pub total: u64,
    pub free: u64,
}
