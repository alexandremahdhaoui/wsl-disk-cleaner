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

mod cleanup_source;
mod command_runner;
mod path_facts;
mod usage_source;

pub use cleanup_source::CleanupSource;
pub use command_runner::CommandRunner;
pub use path_facts::PathFacts;
pub use usage_source::UsageSource;

#[cfg(test)]
pub use cleanup_source::MockCleanupSource;
#[cfg(test)]
pub use command_runner::MockCommandRunner;
#[cfg(test)]
pub use path_facts::MockPathFacts;
#[cfg(test)]
pub use usage_source::MockUsageSource;

pub type PortError = Box<dyn std::error::Error + Send + Sync>;
