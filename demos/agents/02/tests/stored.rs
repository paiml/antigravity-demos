//! The client on an answer that Google prints in its documentation. It is not recorded by us.

const DONE: &str = include_str!("../../../../app/agent/tests/google-antigravity-agent.txt");

#[test]
fn an_answer_has_an_id() {
    let json = DONE.split_once('\n').expect("two parts").1;
    let answer: client::Answer = serde_json::from_str(json).expect("answer");
    assert!(answer.id.starts_with("v1_"));
}
