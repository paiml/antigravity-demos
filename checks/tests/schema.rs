use serde_json::{Value, json};
use std::fs;
use std::path::Path;

fn schema() -> Value {
    json!({
        "type": "object", "additionalProperties": false, "required": ["count", "sets"],
        "properties": {
            "count": {"type": "integer", "description": "how many"},
            "sets": {"type": "array", "items": {
                "type": "object", "additionalProperties": false, "required": ["kg", "unit"],
                "properties": {"kg": {"type": "number"}, "unit": {"type": "string", "enum": ["kg"]}},
            }},
        },
    })
}

fn right() -> Value {
    json!({"count": 1, "sets": [{"kg": 80.5, "unit": "kg"}]})
}

fn check(name: &str, schema: &str, right: &str) -> Result<String, String> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("schema-{name}"));
    fs::create_dir_all(&root).expect("folder");
    fs::write(root.join("schema.json"), schema).expect("schema");
    fs::write(root.join("right.json"), right).expect("right");
    checks::run(&root, &["schema", "schema.json", "right.json"])
}

#[test]
fn a_schema_that_drifts_from_the_tool_is_red() {
    let run = json!({"structured_output": right()});
    for good in [right(), run] {
        let said = check("good", &schema().to_string(), &good.to_string());
        assert_eq!(said, Ok("ok schema".to_string()));
    }
    for (place, value, reason) in [
        ("/required", json!(["sets"]), "answer.count: not required"),
        (
            "/additionalProperties",
            json!(true),
            "answer: the schema lets",
        ),
        ("/properties", json!([]), "answer: not an object"),
        (
            "/properties/count/type",
            json!("text"),
            "answer.count: 1 does not",
        ),
        (
            "/properties/count",
            json!({"typo": 1}),
            "answer.count: typo is not",
        ),
        (
            "/properties/sets/items/properties/unit/enum",
            json!(["lb"]),
            "answer.sets[0].unit: ",
        ),
    ] {
        let mut wrong = schema();
        *wrong.pointer_mut(place).expect(place) = value;
        let red = check("drift", &wrong.to_string(), &right().to_string()).expect_err(reason);
        assert!(red.starts_with(reason), "{red}");
    }
    for (wrong, reason) in [
        (
            json!({"count": 1.5, "sets": [{"kg": 1, "unit": "kg"}]}),
            "answer.count: 1.5",
        ),
        (json!({"count": 1, "sets": []}), "answer.sets: not a list"),
        (json!({"count": 1}), "answer.sets: missing"),
        (
            json!({"count": 1, "sets": [{"kg": 1, "unit": "kg"}], "x": 1}),
            "answer.x: not in",
        ),
        (json!([]), "answer: not an object"),
    ] {
        let red = check("drift", &schema().to_string(), &wrong.to_string()).expect_err(reason);
        assert!(red.starts_with(reason), "{red}");
    }
}

#[test]
fn no_schema_and_no_json_are_red() {
    assert!(check("none", "{", "{}").is_err());
    assert!(check("none", "{}", "Sure!").is_err());
    assert!(checks::run(Path::new("."), &["schema", "lost.json", "lost.json"]).is_err());
}
