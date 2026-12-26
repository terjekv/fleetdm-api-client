use serde::{Deserialize, Serialize};

use crate::models::common::PaginationMeta;

// Run MDM command
#[derive(Serialize)]
pub struct RunCommandRequest {
    pub command: String,
    pub host_ids: Vec<u64>,
}

impl std::fmt::Debug for RunCommandRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunCommandRequest")
            .field("host_ids", &self.host_ids)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Deserialize)]
pub struct RunCommandResponse {
    pub command_uuid: String,
    pub request_type: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub host_ids: Vec<u64>,
}

// Get MDM command results
#[derive(Debug, Deserialize)]
pub struct CommandResultsResponse {
    pub results: Vec<CommandResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub command_uuid: String,
    pub request_type: String,
    pub status: String,
    pub hostname: String,
    /// Zero on UUID-only servers. Prefer the UUID-aware command APIs.
    #[serde(default)]
    pub host_id: u64,
    pub updated_at: String,
    pub result: Option<CommandResultDetail>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommandResultDetail {
    pub data: serde_json::Value,
}

impl std::fmt::Debug for CommandResultDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommandResultDetail")
            .finish_non_exhaustive()
    }
}

// List MDM commands
#[derive(Debug, Deserialize)]
pub struct ListCommandsResponse {
    #[serde(
        alias = "results",
        deserialize_with = "crate::models::common::deserialize_null_default"
    )]
    pub commands: Vec<Command>,
    #[serde(default)]
    pub meta: Option<PaginationMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Command {
    pub command_uuid: String,
    pub request_type: String,
    pub status: String,
    pub hostname: String,
    /// Zero on UUID-only servers. Prefer the UUID-aware command APIs.
    #[serde(default)]
    pub host_id: u64,
    #[serde(default)]
    pub created_at: String,
    pub updated_at: String,
}

#[deprecated(note = "use PaginationMeta")]
pub type ListMeta = PaginationMeta;

impl RunCommandResponse {
    pub fn command_uuid(&self) -> &str {
        &self.command_uuid
    }

    pub fn request_type(&self) -> &str {
        &self.request_type
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn host_ids(&self) -> &[u64] {
        &self.host_ids
    }
}

impl CommandResult {
    pub fn command_uuid(&self) -> &str {
        &self.command_uuid
    }

    pub fn request_type(&self) -> &str {
        &self.request_type
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn hostname(&self) -> &str {
        &self.hostname
    }

    pub fn host_id(&self) -> u64 {
        self.host_id
    }

    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }

    pub fn result(&self) -> Option<&CommandResultDetail> {
        self.result.as_ref()
    }
}

impl Command {
    pub fn command_uuid(&self) -> &str {
        &self.command_uuid
    }

    pub fn request_type(&self) -> &str {
        &self.request_type
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn hostname(&self) -> &str {
        &self.hostname
    }

    pub fn host_id(&self) -> u64 {
        self.host_id
    }

    pub fn created_at(&self) -> &str {
        &self.created_at
    }

    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
}

impl ListCommandsResponse {
    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    pub fn meta(&self) -> Option<&PaginationMeta> {
        self.meta.as_ref()
    }
}

impl CommandResultsResponse {
    pub fn results(&self) -> &[CommandResult] {
        &self.results
    }
}

#[derive(Serialize)]
pub(crate) struct EnqueueCommand<'a> {
    pub command: String,
    pub host_uuids: &'a [String],
}

/// Fleet's acknowledgement of a Base64-encoded command.
#[derive(Debug, Deserialize)]
pub struct CommandReceipt {
    command_uuid: Option<String>,
    request_type: Option<String>,
    platform: Option<String>,
    #[serde(
        default,
        deserialize_with = "crate::models::common::deserialize_null_default"
    )]
    failed_uuids: Vec<String>,
}

impl CommandReceipt {
    /// Identifier for subsequent result requests, if assigned.
    pub fn command_uuid(&self) -> Option<&str> {
        self.command_uuid.as_deref()
    }
    /// Platform-specific command type, if assigned.
    pub fn request_type(&self) -> Option<&str> {
        self.request_type.as_deref()
    }
    /// Device platform reported by Fleet.
    pub fn platform(&self) -> Option<&str> {
        self.platform.as_deref()
    }
    /// Targets for which Fleet could not enqueue the command.
    pub fn failed_uuids(&self) -> &[String] {
        &self.failed_uuids
    }
}

/// Command list or result entry using Fleet's enrollment identifiers.
#[derive(Clone, Deserialize)]
pub struct MdmCommand {
    host_uuid: String,
    hostname: String,
    command_uuid: String,
    request_type: String,
    status: String,
    command_status: Option<String>,
    updated_at: String,
    result: Option<String>,
    payload: Option<String>,
}

impl MdmCommand {
    /// Enrollment identifier of the target.
    pub fn host_uuid(&self) -> &str {
        &self.host_uuid
    }
    /// Hostname reported by Fleet.
    pub fn hostname(&self) -> &str {
        &self.hostname
    }
    /// Fleet command identifier.
    pub fn command_uuid(&self) -> &str {
        &self.command_uuid
    }
    /// Platform-specific command type.
    pub fn request_type(&self) -> &str {
        &self.request_type
    }
    /// Device-reported status.
    pub fn status(&self) -> &str {
        &self.status
    }
    /// Normalized lifecycle status when supplied.
    pub fn command_status(&self) -> Option<&str> {
        self.command_status.as_deref()
    }
    /// Last update in the server's original format.
    pub fn updated_at(&self) -> &str {
        &self.updated_at
    }
    /// Encoded device result. May contain sensitive data.
    pub fn result(&self) -> Option<&str> {
        self.result.as_deref()
    }
    /// Encoded command body, only returned when available.
    pub fn payload(&self) -> Option<&str> {
        self.payload.as_deref()
    }
}

/// A page of command history or results.
#[derive(Clone, Deserialize)]
pub struct MdmCommands {
    #[serde(deserialize_with = "crate::models::common::deserialize_null_default")]
    results: Vec<MdmCommand>,
    count: Option<u64>,
    meta: Option<PaginationMeta>,
}

impl MdmCommands {
    /// Command records in server order.
    pub fn results(&self) -> &[MdmCommand] {
        &self.results
    }
    /// Pending count when supported by the requested filter.
    pub fn count(&self) -> Option<u64> {
        self.count
    }
    /// Pagination metadata when listing command history.
    pub fn meta(&self) -> Option<&PaginationMeta> {
        self.meta.as_ref()
    }
}
