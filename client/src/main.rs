use std::io::{Write, 
    stdin,
    stdout};

use dotenv::dotenv;
use rig::{
    client::{CompletionClient, ProviderClient},
    completion::Prompt,
    providers::anthropic,
};
use tokio::{
    // io::stdin, 
    join, spawn, sync::mpsc::channel};
use tokio::{io::{self, AsyncBufReadExt, BufReader}, sync::mpsc};

#[tokio::main]
async fn main() {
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

        let agent = claude
            .agent(anthropic::CLAUDE_4_OPUS)
            .preamble("You are helpful")
            .temperature(0.7)
            .build();
        // println!("waiting");
        while let Some(user_input) = rx.recv().await {
            let response = agent.prompt(user_input.clone()).await.unwrap();
            println!("{response:?}");
        }

        
    });

    let _res = join!(claude_handle, user_io_handle);
}
