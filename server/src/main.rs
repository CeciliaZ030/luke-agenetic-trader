use std::sync::Arc;

use rmcp::{
    ErrorData as McpError,
    ServiceExt,
    // handler::server::tool::ToolCallContext,
    handler::server::router::tool::ToolRouter,
    model::*,
    tool,
    tool_handler,
    tool_router,
    transport::stdio,
};
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct Counter {
    counter: Arc<Mutex<i32>>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Counter {
    fn new() -> Self {
        Self {
            counter: Arc::new(Mutex::new(0)),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Increment the counter by 1")]
    async fn increment(&self) -> Result<CallToolResult, McpError> {
        let mut counter = self.counter.lock().await;
        *counter += 1;
        Ok(CallToolResult::success(vec![Content::text(
            counter.to_string(),
        )]))
    }

    #[tool(description = "Get the current counter value")]
    async fn get(&self) -> Result<CallToolResult, McpError> {
        let counter = self.counter.lock().await;
        Ok(CallToolResult::success(vec![Content::text(
            counter.to_string(),
        )]))
    }
}

// Implement the server handler
#[tool_handler]
impl rmcp::ServerHandler for Counter {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some("A simple calculator".into()),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}

// Run the server
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // // **** Example 1 ****
    // // https://crates.io/crates/rmcp
    // let transport = (stdin(), stdout());
    // let service = Counter::new();
    // let server = service.serve(transport).await?;
    // // request
    // let roots = server.list_roots().await?;
    // // or send notification
    // // server.notify_cancelled(...).await?;
    // let quit_reason = server.waiting().await?;
    // // or cancel it
    // // let quit_reason = server.cancel().await?;

    // **** Example 2 ****
    // https://github.com/modelcontextprotocol/rust-sdk/tree/main/crates/rmcp
    // Create and run the server with STDIO transport
    let service = Counter::new().serve(stdio()).await.inspect_err(|e| {
        println!("Error starting server: {}", e);
    })?;
    service.waiting().await?;

    Ok(())
}
