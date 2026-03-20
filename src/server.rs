use std::sync::Arc;

use rmcp::{
    RoleServer, ServerHandler,
    handler::server::{router::prompt::PromptRouter, tool::ToolRouter, wrapper::Parameters},
    model::{
        AnnotateAble, CallToolResult, Content, GetPromptRequestParams, GetPromptResult,
        Implementation, ListPromptsResult, ListResourcesResult, PaginatedRequestParams,
        PromptMessage, PromptMessageRole, RawResource, ReadResourceRequestParams,
        ReadResourceResult, ResourceContents, ServerCapabilities, ServerInfo,
    },
    prompt, prompt_handler, prompt_router, service::RequestContext, tool, tool_handler,
    tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;
use tracing::info;

use crate::database::DatabaseClient;
use crate::error::LadybugError;
use crate::prompts;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct QueryParams {
    /// Cypher query to execute on the `LadybugDB` graph database
    pub query: String,
}

#[derive(Clone)]
pub struct LadybugServer {
    db: Arc<DatabaseClient>,
    tool_router: ToolRouter<Self>,
    prompt_router: PromptRouter<Self>,
}

#[tool_router]
impl LadybugServer {
    /// Use this to execute a Cypher query on the `LadybugDB` database
    #[tool(name = "query")]
    async fn query_tool(
        &self,
        Parameters(params): Parameters<QueryParams>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        info!("Executing query tool");
        match self.db.execute(&params.query) {
            Ok(result) => Ok(CallToolResult::success(vec![Content::text(result)])),
            Err(e) => Ok(CallToolResult::error(vec![Content::text(e.to_string())])),
        }
    }
}

fn prompt_result(description: &str, text: &str) -> GetPromptResult {
    GetPromptResult::new(vec![PromptMessage::new_text(
        PromptMessageRole::User,
        text,
    )])
    .with_description(description)
}

#[prompt_router]
impl LadybugServer {
    /// Core prompt for starting work with `LadybugDB` - emphasizes schema-first approach
    #[prompt(name = "ladybugdb-initial-prompt")]
    async fn initial_prompt(&self) -> Result<GetPromptResult, rmcp::ErrorData> {
        Ok(prompt_result(
            "Core prompt for starting work with LadybugDB",
            prompts::INITIAL_PROMPT,
        ))
    }

    /// Complete reference for `LadybugDB` data types and complex types
    #[prompt(name = "data-types-guide")]
    async fn data_types_prompt(&self) -> Result<GetPromptResult, rmcp::ErrorData> {
        Ok(prompt_result("Complete data types reference", prompts::DATA_TYPES))
    }

    /// Guide for using JSON extension and JSON functions in `LadybugDB`
    #[prompt(name = "json-guide")]
    async fn json_prompt(&self) -> Result<GetPromptResult, rmcp::ErrorData> {
        Ok(prompt_result("JSON extension usage guide", prompts::JSON_GUIDE))
    }

    /// Reference for built-in functions: string, aggregation, date/time, type conversion
    #[prompt(name = "functions-guide")]
    async fn functions_prompt(&self) -> Result<GetPromptResult, rmcp::ErrorData> {
        Ok(prompt_result("Built-in functions reference", prompts::FUNCTIONS_GUIDE))
    }

    /// Key differences between `LadybugDB` Cypher and Neo4j Cypher
    #[prompt(name = "neo4j-differences")]
    async fn neo4j_prompt(&self) -> Result<GetPromptResult, rmcp::ErrorData> {
        Ok(prompt_result("Key differences from Neo4j", prompts::NEO4J_DIFFERENCES))
    }

    /// Query examples, workflows, and error handling tips
    #[prompt(name = "examples-guide")]
    async fn examples_prompt(&self) -> Result<GetPromptResult, rmcp::ErrorData> {
        Ok(prompt_result("Query examples and workflows", prompts::EXAMPLES_GUIDE))
    }
}

#[tool_handler]
#[prompt_handler]
impl ServerHandler for LadybugServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_prompts().enable_resources().enable_tools().build())
            .with_server_info(
                Implementation::new("mcp-server-ladybug", env!("CARGO_PKG_VERSION")),
            )
            .with_instructions(
                "LadybugDB MCP Server - Query your LadybugDB graph database with Cypher",
            )
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, rmcp::ErrorData> {
        info!("Listing resources");
        let resource = RawResource::new("ladybug://schema", "Database Schema")
            .with_description(
                "Current schema of the LadybugDB database including node and relationship tables",
            )
            .with_mime_type("text/plain")
            .no_annotation();
        Ok(ListResourcesResult::with_all_items(vec![resource]))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, rmcp::ErrorData> {
        let uri = request.uri.as_str();
        info!("Reading resource: {uri}");

        if uri == "ladybug://schema" {
            let schema = self
                .db
                .get_schema()
                .map_err(|e| rmcp::ErrorData::internal_error(e.to_string(), None))?;
            Ok(ReadResourceResult::new(vec![ResourceContents::text(
                schema,
                "ladybug://schema",
            )]))
        } else {
            Err(LadybugError::UnknownResource(uri.to_string()).into())
        }
    }
}

impl LadybugServer {
    pub fn new(db_path: &str, max_rows: usize, max_chars: usize) -> Result<Self, LadybugError> {
        let db = Arc::new(DatabaseClient::new(db_path, max_rows, max_chars)?);
        Ok(Self {
            db,
            tool_router: Self::tool_router(),
            prompt_router: Self::prompt_router(),
        })
    }
}
