use std::error::Error;

mod market_research_agent;  // Declare the module

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    market_research_agent::market_research_agent::run().await?;
    Ok(())
}
