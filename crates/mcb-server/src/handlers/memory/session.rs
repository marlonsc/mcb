//!
//! **Documentation**: [docs/modules/server.md](../../../../../docs/modules/server.md)
//!
use mcb_domain::entities::memory::OriginContext;
use mcb_domain::ports::{CreateSessionSummaryInput, SessionSummaryManager};
use mcb_domain::value_objects::SessionId;
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde::Deserialize;

use crate::args::{MemoryArgs, SessionArgs};
use crate::error_mapping::{safe_internal_error, to_contextual_tool_error};
use crate::formatter::ResponseFormatter;
use crate::utils::json::json_map;
use crate::utils::mcp::{
    OriginContextInput, OriginPayloadFields, resolve_org_id, resolve_origin_context, str_vec,
    tool_error,
};

/// Payload for storing a session summary in memory.
#[derive(Deserialize, Default)]
#[serde(default)]
struct SessionSummaryPayload {
    session_id: Option<String>,
    topics: Vec<String>,
    decisions: Vec<String>,
    next_steps: Vec<String>,
    key_files: Vec<String>,
    project_id: Option<String>,
    parent_session_id: Option<String>,
    repo_path: Option<String>,
    worktree_id: Option<String>,
    operator_id: Option<String>,
    machine_id: Option<String>,
    agent_program: Option<String>,
    model_id: Option<String>,
    delegated: Option<bool>,
}

/// Store a summary using the memory tool's typed payload.
#[tracing::instrument(skip_all)]
pub(super) async fn store_session(
    memory_service: &dyn SessionSummaryManager,
    args: &MemoryArgs,
) -> Result<CallToolResult, McpError> {
    let Some(data) = &args.data else {
        return Ok(tool_error("Missing data payload for session summary"));
    };
    let payload = SessionSummaryPayload::deserialize(data)
        .map_err(|_| McpError::invalid_params("invalid data", None))?;
    let Some(session_id) = args
        .session_id
        .or_else(|| payload.session_id.as_deref().map(SessionId::from))
    else {
        return Ok(tool_error("Missing session_id for session summary"));
    };
    let origin = resolve_origin_context(&OriginContextInput {
        org_id: args.org_id.as_deref(),
        project_id_args: args.project_id.as_deref(),
        project_id_payload: payload.project_id.as_deref(),
        session_from_args: Some(&session_id.to_string()),
        parent_session_from_data: payload.parent_session_id.as_deref(),
        tool_name_args: Some("memory"),
        repo_id_args: args.repo_id.as_deref(),
        repo_path_payload: payload.repo_path.as_deref(),
        worktree_id_payload: payload.worktree_id.as_deref(),
        operator_id_payload: payload.operator_id.as_deref(),
        machine_id_payload: payload.machine_id.as_deref(),
        agent_program_payload: payload.agent_program.as_deref(),
        model_id_payload: payload.model_id.as_deref(),
        delegated_payload: payload.delegated,
        require_project_id: true,
        ..Default::default()
    })?;
    create_summary(memory_service, session_id, origin, payload).await
}

/// Create or fetch a summary using the session tool's origin and fields.
#[tracing::instrument(skip_all)]
pub(in crate::handlers) async fn summarize_session(
    memory_service: &dyn SessionSummaryManager,
    args: &SessionArgs,
) -> Result<CallToolResult, McpError> {
    let Some(data) = json_map(&args.data) else {
        return get_session(memory_service, args.org_id.as_deref(), args.session_id).await;
    };
    let Some(session_id) = args.session_id else {
        return Ok(tool_error("Missing session_id"));
    };
    let payload = OriginPayloadFields::extract(data);
    let origin = resolve_origin_context(&OriginContextInput {
        org_id: args.org_id.as_deref(),
        project_id_args: args.project_id.as_deref(),
        session_from_args: Some(&session_id.to_string()),
        parent_session_from_args: args.parent_session_id.as_deref(),
        tool_name_args: Some("session"),
        worktree_id_args: args.worktree_id.as_deref(),
        require_project_id: true,
        ..payload.to_input()
    })?;
    let summary = SessionSummaryPayload {
        topics: str_vec(data, "topics"),
        decisions: str_vec(data, "decisions"),
        next_steps: str_vec(data, "next_steps"),
        key_files: str_vec(data, "key_files"),
        ..Default::default()
    };
    create_summary(memory_service, session_id, origin, summary).await
}

async fn create_summary(
    memory_service: &dyn SessionSummaryManager,
    session_id: SessionId,
    origin_context: OriginContext,
    payload: SessionSummaryPayload,
) -> Result<CallToolResult, McpError> {
    let (Some(org), Some(project)) = (&origin_context.org_id, &origin_context.project_id) else {
        return Err(safe_internal_error("summary", &"missing origin scope"));
    };
    match memory_service
        .create_session_summary(CreateSessionSummaryInput {
            project_id: project.clone(),
            org_id: org.clone(),
            session_id,
            topics: payload.topics,
            decisions: payload.decisions,
            next_steps: payload.next_steps,
            key_files: payload.key_files,
            origin_context: Some(origin_context),
        })
        .await
    {
        Ok(summary_id) => ResponseFormatter::json_success(&serde_json::json!({
            "summary_id": summary_id,
            "session_id": session_id,
        })),
        Err(e) => Ok(to_contextual_tool_error(e)),
    }
}

/// Retrieves a session summary from the memory service.
#[tracing::instrument(skip_all)]
pub(super) async fn get_session(
    memory_service: &dyn SessionSummaryManager,
    org_id: Option<&str>,
    session_id: Option<SessionId>,
) -> Result<CallToolResult, McpError> {
    let Some(session_id) = session_id else {
        return Ok(tool_error("Missing session_id"));
    };
    let org_id = resolve_org_id(org_id);
    match memory_service
        .get_session_summary(&org_id, &session_id)
        .await
    {
        Ok(Some(summary)) => ResponseFormatter::json_success(&serde_json::json!({
            "session_id": summary.session_id,
            "topics": summary.topics,
            "decisions": summary.decisions,
            "next_steps": summary.next_steps,
            "key_files": summary.key_files,
            "created_at": summary.created_at,
        })),
        Ok(None) => Ok(tool_error("Session summary not found")),
        Err(e) => Ok(to_contextual_tool_error(e)),
    }
}
