use dotenv::dotenv;
use rig::{
    client::{CompletionClient, ProviderClient},
    // completion::Prompt,
    providers::anthropic,
};
use rmcp::{
    model::CallToolRequestParam,
    service::ServiceExt,
    transport::{ConfigureCommandExt, TokioChildProcess},
    // ClientHandler
};
use tokio::{
    io::{self, AsyncBufReadExt, BufReader},
    process::Command,
};
use tokio::{
    // io::stdin,
    join,
    spawn,
    sync::mpsc::channel,
};

// #[derive(Clone, Debug, Default)]
// pub struct SamplingDemoClient;

// impl ClientHandler for SamplingDemoClient {

// }

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    let (tx, mut rx) = channel(100);
    let user_io_handle = spawn(async move {
        // let mut user_input = String::new();
        // println!("uinput");
        // loop {
        //     user_input.clear();
        //     print!("What would you like to do today? ");
        //     let _ = stdout().flush();
        //     stdin()
        //         .read_line(&mut user_input)
        //         .expect("Did not enter a correct string");
        //     if user_input.contains("exit") {
        //         break;
        //     }

        //     // println!("{s}");
        //     // if let Some('\n') = s.chars().next_back() {
        //     //     s.pop();
        //     // }
        //     // if let Some('\r') = s.chars().next_back() {
        //     //     s.pop();
        //     // }
        //     // println!("You typed: {}", s);

        //     tx.send(user_input.clone()).await.unwrap();
        // }

        let stdin = BufReader::new(io::stdin());
        let mut lines = stdin.lines();

        while let Ok(Some(line)) = lines.next_line().await {
            if line.contains("exit") {
                break;
            }
            if tx.send(line).await.is_err() {
                break;
            }
        }
    });

    let claude_handle = spawn(async move {
        let claude = anthropic::Client::from_env();

        let _agent = claude
            .agent(anthropic::CLAUDE_4_OPUS)
            .preamble("You are helpful")
            .temperature(0.7)
            .build();
        while let Some(user_input) = rx.recv().await {
            println!("{user_input:?}");
            // let response = agent.prompt(user_input.clone()).await.unwrap();
            // println!("{response:?}");
        }
    });

    let _res = join!(claude_handle, user_io_handle);

    // let servers_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    //     .parent()
    //     .expect("CARGO_MANIFEST_DIR is not set")
    //     .join("servers");
    // let client = SamplingDemoClient;
    //  let client = client
    let service = ()
        .serve(TokioChildProcess::new(Command::new("cargo")
            .configure(
                |cmd| {
                    cmd.arg("run")
                        .arg("--bin")
                        .arg("server")
            //             .arg("--example")
            //             .arg("servers_sampling_stdio")
            //             .current_dir(servers_dir)
                    ;
                },
            )
        )?)
        .await
    //     // .inspect_err(|e| {
    //     //     tracing::error!("client error: {:?}", e);
    //     // })
        ?;

    // Get server information
    let server_info = service.peer_info();
    println!("Connected to server: {server_info:#?}");

    // List available tools
    let tools = service.list_tools(Default::default()).await?;
    println!("Available tools: {tools:#?}");

    // Call a tool
    let result = service
        .call_tool(CallToolRequestParam {
            name: "increment".into(),
            arguments: None,
        })
        .await?;
    println!("Result: {result:#?}");

    // Gracefully close the connection
    service.cancel().await?;

    Ok(())
}
