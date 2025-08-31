pub mod market_research_agent {
    use rig::providers::openai;
    use rig::client::CompletionClient;
    use std::error::Error;
    use std::io::{self, Write};
    use rig::completion::Message;
    use rig::streaming::StreamingCompletion;
    use futures::StreamExt;
    pub async fn run() -> Result<(), Box<dyn Error>> {
        // Prompt user
        print!(" *** MARKET RESEARCH: AI AGENT ***\n");
        print!("Enter your industry: ");
        io::stdout().flush()?;

        let mut industry = String::new();
        io::stdin().read_line(&mut industry)?;
        let industry = industry.trim();

        print!("Enter your region: ");
        io::stdout().flush()?;

        let mut region = String::new();
        io::stdin().read_line(&mut region)?;
        let region = region.trim();

        print!("Enter your target audience: ");
        io::stdout().flush()?;

        let mut target_audience = String::new();
        io::stdin().read_line(&mut target_audience)?;
        let target_audience = target_audience.trim();

        // Get API key and create client
        let api_key = std::env::var("OPENAI_API_KEY")?;
        let client = openai::Client::new(&api_key);

        let prompt = format!(
            "Provide a detailed summary of the {} industry in {} for {}. Include market size, segments, growth drivers, barriers, and macro trends.",
            industry, region, target_audience
        );

        // Create agent with preamble
        // Create agent with the system prompt in the preamble
        let market_agent = client
        .agent("gpt-4o")
        .preamble("You are a helpful market research assistant.")
        .build();

        // Create chat history with just the user message
        let chat_history = vec![Message::user(prompt)];

        // Use streaming API with the user message
        let streaming_response = market_agent.stream_completion(Message::user(""), chat_history).await?;
        // Get the stream and process it
        let stream = streaming_response.stream().await?;
        let mut full_response = String::new();

        // Process the stream
        let mut stream = Box::pin(stream);
        // Process the stream
        while let Some(chunk_result) = stream.next().await {
            match chunk_result {
                Ok(chunk) => {
                    // Print each chunk as it arrives
                    match chunk {
                        rig::completion::AssistantContent::Text(text) => {
                            // Print the text content
                            print!("{}", text.text);
                            full_response.push_str(&text.text);
                            io::stdout().flush()?;
                        }
                        _ => {} // Handle other variants if needed
                    }
    
                }
                Err(e) => {
                    eprintln!("\nError receiving chunk: {}", e);
                    break;
                }
            }
        }
        
        println!("\n\n--- Full Response ---\n{}", full_response);

        Ok(())
    }
}
