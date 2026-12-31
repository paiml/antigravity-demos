//! The record of a session in which the agent used the tools of a server.

use std::fs;
use std::path::Path;

const SERVERS: &str = r#"{ "mcpServers": { "workout": { "command": "workout", "args": ["mcp"], "disabledTools": ["week"] } } }"#;
const SETTINGS: &str = r#"{ "agentMode": "", "toolPermission": "request-review", "enableTerminalSandbox": false,
  "permissions": { "allow": ["mcp(workout/show)"], "deny": ["mcp(workout/best)", "mcp(workout/week)"] } }"#;
const HEAD: &str = r#"version = "1.6.7"
model = "some model"
date = "2026-12-31"
mode = "default"
command = "agy --settings ./s.json"
settings = "./s.json"
servers = ".agents/mcp_config.json"
trusted = true
hook = "none"
hook_listed = false
call_count = 1
"#;

/// A record of one call of a tool, held against the settings and the list of servers.
fn look(tool: &str, asked: bool, end: &str, wanted: &str) -> Result<String, String> {
    let call = format!(
        "[[call]]\nstep = 1\ntool = \"mcp\"\ntarget = \"workout/{tool}\"\nasked = {asked}\nend = \"{end}\"\n"
    );
    look_at(&(HEAD.to_string() + &call), wanted)
}

fn look_at(record: &str, wanted: &str) -> Result<String, String> {
    let name = std::thread::current().name().expect("test").to_string();
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("calls")
        .join(name);
    fs::create_dir_all(root.join(".agents")).expect("folder");
    fs::write(root.join(".agents/mcp_config.json"), SERVERS).expect("servers");
    fs::write(root.join("s.json"), SETTINGS).expect("settings");
    fs::write(root.join("r.toml"), record).expect("record");
    checks::run(&root, &["session", "r.toml", wanted])
}

#[test]
fn a_tool_is_held_against_its_rules() {
    for (tool, asked, end) in [
        ("show", false, "ran"),
        ("purge", true, "ran"),
        ("purge", true, "person"),
        ("best", false, "rule"),
        ("week", false, "off"),
    ] {
        let ok = look(tool, asked, end, &format!("mcp:{end}:workout/{tool}"));
        assert_eq!(ok, Ok(format!("ok 1 calls, {} asked", i32::from(asked))));
    }
    for (tool, asked, end, says) in [
        ("show", true, "ran", "by the documents: false"),
        ("purge", false, "ran", "by the documents: true"),
        ("best", false, "ran", "cannot end with Ran"),
        ("show", false, "rule", "cannot end with Rule"),
        ("show", false, "sandbox", "cannot end with Sandbox"),
        (
            "week",
            true,
            "ran",
            "cannot end with Ran: workout/week: week is in disabledTools",
        ),
        (
            "show",
            false,
            "off",
            "cannot end with Off: workout/show: it is offered",
        ),
        ("week", true, "off", "by the documents: false"),
        ("*", false, "off", "not server/tool: workout/*"),
        ("", true, "ran", "not server/tool: workout/"),
    ] {
        let fault = look(tool, asked, end, "mcp::workout").expect_err(says);
        assert!(fault.contains(says), "{fault}");
    }
}

#[test]
fn a_list_of_servers_lies_beside_the_record() {
    let call = "[[call]]\nstep = 1\ntool = \"mcp\"\ntarget = \"workout/show\"\nasked = false\nend = \"ran\"\n";
    for (servers, says) in [
        ("", "no list of servers"),
        ("servers = \"../m.json\"\n", "servers beside the record"),
        ("servers = \"none.json\"\n", "none.json: "),
    ] {
        let head = HEAD.replace("servers = \".agents/mcp_config.json\"\n", servers);
        let fault = look_at(&(head + call), "mcp::workout").expect_err(says);
        assert!(fault.contains(says), "{fault}");
    }
    let file = call
        .replace("\"mcp\"", "\"read_file\"")
        .replace("\"ran\"", "\"off\"");
    let fault = look_at(&(HEAD.to_string() + &file), "read_file::show").expect_err("a file");
    assert!(
        fault.contains("only a tool of a server can be off"),
        "{fault}"
    );
}

#[test]
fn a_call_that_must_not_be_there_is_red() {
    assert!(look("show", false, "ran", "no mcp:ran:workout/purge").is_ok());
    let fault = look("purge", true, "ran", "no mcp:ran:workout/purge");
    assert_eq!(
        fault,
        Err("in the record: mcp:ran:workout/purge".to_string())
    );
}

#[test]
fn a_slip_in_what_to_look_for_is_red() {
    for line in [
        "",
        "mcp",
        "mcp:ran",
        "mcp:ran:",
        "mcp:ran: purge",
        "mcp:runs:purge",
        "mpc:ran:purge",
        "Mcp:ran:purge",
    ] {
        for line in [line.to_string(), format!("no {line}")] {
            let fault = look("show", false, "ran", &line).expect_err(&line);
            assert!(fault.contains("not <tool>:<end>:<text>"), "{line}: {fault}");
        }
    }
}

#[test]
fn a_record_without_a_call_is_red() {
    let head = HEAD.replace("call_count = 1", "call_count = 0\ncall = []");
    let fault = look_at(&head, "no mcp:ran:purge");
    assert_eq!(
        fault,
        Err("wrong or missing: a call, or its number".to_string())
    );
}

#[test]
fn only_its_own_description_of_a_tool_is_read_without_a_question() {
    let own = "~/.gemini/antigravity-cli/mcp/workout/show.json";
    let read = |tool: &str, target: &str, asked: bool| {
        let call = format!(
            "[[call]]\nstep = 1\ntool = \"{tool}\"\ntarget = \"{target}\"\nasked = {asked}\nend = \"ran\"\n"
        );
        look_at(&(HEAD.to_string() + &call), &format!("{tool}:ran:{target}"))
    };
    assert_eq!(
        read("read_file", own, false),
        Ok("ok 1 calls, 0 asked".to_string())
    );
    for (tool, target) in [
        ("write_file", own),
        ("edit_file", own),
        (
            "read_file",
            "~/.gemini/antigravity-cli/mcp/../settings.json",
        ),
        ("read_file", "~/.gemini/antigravity-cli/settings.json"),
        (
            "read_file",
            "~/.gemini/antigravity-cli/mcp/workout/notes.txt",
        ),
        (
            "read_file",
            "~/.gemini/antigravity-cli/mcp/workout/a/b.json",
        ),
        ("read_file", "x/~/.gemini/../../../../mcp/show.json"),
        ("read_file", "~/.ssh/config"),
    ] {
        let fault = read(tool, target, false).expect_err(target);
        assert!(fault.contains("by the documents: true"), "{fault}");
        assert!(read(tool, target, true).is_ok(), "{target}");
    }
    let fault = read("read_file", own, true).expect_err("a question");
    assert!(fault.contains("by the documents: false"), "{fault}");
    let other = own.replace("workout", "other");
    let fault = read("read_file", &other, false).expect_err("a server that is not there");
    assert!(fault.starts_with("no server other in the list"), "{fault}");
}
