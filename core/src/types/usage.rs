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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Volume {
    Wsl,
    Windows,
}

impl Volume {
    pub fn label(self) -> &'static str {
        match self {
            Volume::Wsl => "WSL",
            Volume::Windows => "Windows",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SizeNode {
    pub name: String,
    pub path: String,
    pub bytes: u64,
    pub children: Vec<SizeNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskImage {
    pub path: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeUsage {
    pub volume: Volume,
    pub capacity_bytes: u64,
    pub used_bytes: u64,
    pub walked_bytes: u64,
    pub tree: Vec<SizeNode>,
    pub disk_images: Vec<DiskImage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageNote {
    pub label: String,
    pub bytes: u64,
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeReport {
    pub usage: VolumeUsage,
    pub notes: Vec<UsageNote>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanFailure {
    pub source: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScanResult {
    pub reports: Vec<VolumeReport>,
    pub failures: Vec<ScanFailure>,
}
