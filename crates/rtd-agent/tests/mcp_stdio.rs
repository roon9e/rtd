//! End-to-end MCP server test over stdio: `initialize` and `tools/list` need no
//! network, so this runs the real binary hermetically.

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn mcp_stdio_initializes_and_lists_tools() {
    let exe = env!("CARGO_BIN_EXE_rtd-tgmcp");
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn rtd-tgmcp");
    {
        let stdin = child.stdin.as_mut().expect("stdin");
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
        )
        .expect("write initialize");
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
        )
        .expect("write notification");
        writeln!(stdin, r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#)
            .expect("write tools/list");
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().expect("wait");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("protocolVersion"), "stdout: {stdout}");
    assert!(stdout.contains("help.getConfig"), "stdout: {stdout}");
    assert!(stdout.contains("tools"), "stdout: {stdout}");
    assert!(
        stdout.contains("messages.sendRichMessage"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("messages.editRichMessage"),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("media.sendMarkdownFile"),
        "stdout: {stdout}"
    );
}
