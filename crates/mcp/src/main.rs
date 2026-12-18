#[cfg(target_os = "macos")]
mod server;

#[cfg(target_os = "macos")]
fn main() -> anyhow::Result<()> {
    server::run()
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::io::Result<()> {
    Err(std::io::Error::other("Draftline MCP requires macOS"))
}
