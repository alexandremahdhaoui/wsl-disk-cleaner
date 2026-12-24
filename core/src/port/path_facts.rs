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

use std::path::{Path, PathBuf};

use super::PortError;

#[cfg_attr(test, mockall::automock)]
pub trait PathFacts: Send + Sync {
    fn canonical(&self, path: &Path) -> Result<PathBuf, PortError>;
    fn device(&self, path: &Path) -> Result<u64, PortError>;
    fn exists(&self, path: &Path) -> bool;
    fn tracked_files(&self, path: &Path) -> Result<usize, PortError>;
    fn size(&self, path: &Path) -> Result<u64, PortError>;
    fn root_used_bytes(&self) -> Result<u64, PortError>;
}
