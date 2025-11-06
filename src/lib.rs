pub mod cli;
pub mod config;

pub async fn run() -> anyhow::Result<()> {
    println!("Hello from the library!");
    Ok(())
}