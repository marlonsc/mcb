//!
//! **Documentation**: [docs/modules/server.md](../../../../../docs/modules/server.md)
//!
//! Session handler implementation.

use std::sync::Arc;

use mcb_domain::ports::AgentSessionServiceInterface;
use mcb_domain::ports::MemoryServiceInterface;
use rmcp::ErrorData as McpError;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use validator::Validate;

use super::{create, get, list, update};
use crate::args::{SessionAction, SessionArgs};
use crate::handlers::memory::summarize_session;

/// Handler for agent session MCP tool operations.
///
/// Supports creating, updating, listing, and summarizing agent sessions.
#[derive(Clone)]
pub struct SessionHandler {
    agent_service: Arc<dyn AgentSessionServiceInterface>,
    memory_service: Arc<dyn MemoryServiceInterface>,
}

handler_new!(SessionHandler {
    agent_service: Arc<dyn AgentSessionServiceInterface>,
    memory_service: Arc<dyn MemoryServiceInterface>,
});

impl SessionHandler {
    /// Handle a session tool request.
    ///
    /// # Errors
    /// Returns an error when argument validation fails.
    #[tracing::instrument(skip_all)]
    pub async fn handle(
        &self,
        Parameters(args): Parameters<SessionArgs>,
    ) -> Result<CallToolResult, McpError> {
        args.validate()
            .map_err(|_| McpError::invalid_params("invalid arguments", None))?;

        match args.action {
            SessionAction::Create => create::create_session(&self.agent_service, &args).await,
            SessionAction::Get => get::get_session(&self.agent_service, &args).await,
            SessionAction::Update => update::update_session(&self.agent_service, &args).await,
            SessionAction::List => list::list_sessions(&self.agent_service, &args).await,
            SessionAction::Summarize => {
                summarize_session(self.memory_service.as_ref(), &args).await
            }
        }
    }
}
