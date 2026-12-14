// Modified for ercode: command-line product branding; upstream interfaces are unchanged.
/// The current ercode CLI version as embedded at compile time.
#[cfg(not(test))]
pub const CODEX_CLI_VERSION: &str = env!("CARGO_PKG_VERSION");

// Render fixtures and their narrow-column truncation should not change with each release.
// Production builds and real CLI integration tests still expose the package version.
#[cfg(test)]
pub const CODEX_CLI_VERSION: &str = "0.0.0";
