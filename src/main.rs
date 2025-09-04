use commit_nudge::nudge::run_once;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    run_once().await
}