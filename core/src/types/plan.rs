// Copyright 2026 Alexandre Mahdhaoui
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanupItem {
    pub source: String,
    pub label: String,
    pub path: Option<PathBuf>,
    pub required_markers: Vec<PathBuf>,
    pub bytes: Option<u64>,
    pub commands: Vec<Vec<String>>,
}

impl CleanupItem {
    pub fn known_bytes(&self) -> u64 {
        self.bytes.unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Discovery {
    NotInstalled,
    Found(Vec<CleanupItem>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    FactsUnavailable,
    NotWslRootFilesystem,
    ProtectedPath,
    MissingMarker,
    TrackedByGit,
}

impl Rule {
    pub fn name(self) -> &'static str {
        match self {
            Rule::FactsUnavailable => "facts-unavailable",
            Rule::NotWslRootFilesystem => "not-wsl-root-filesystem",
            Rule::ProtectedPath => "protected-path",
            Rule::MissingMarker => "missing-marker",
            Rule::TrackedByGit => "tracked-by-git",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub rule: Rule,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanEntry {
    pub item: CleanupItem,
    pub refusal: Option<Refusal>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableCleaner {
    pub source: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CleanupPlan {
    pub used_bytes: u64,
    pub entries: Vec<PlanEntry>,
    pub empty: Vec<String>,
    pub unavailable: Vec<UnavailableCleaner>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CleanOutcome {
    Freed(u64),
    Refused(Refusal),
    Failed(String),
}
