use calculator_engine::VectorMind;

#[test]
fn vector_mind_evaluation_set() {
    let model = VectorMind::new();
    let cases = [
        ("sqrt 144", "12"),
        ("2 ^ 8", "256"),
        ("10 / 0", "undefined"),
        ("binary place values", "powers of two"),
        ("hexadecimal digits", "powers of sixteen"),
        ("what is a derivative", "local change"),
        ("what is an integral", "accumulates"),
        ("tell me a joke", "domain-locked"),
    ];
    for (prompt, expected) in cases {
        let response = model.reply(prompt);
        assert!(response.to_lowercase().contains(&expected.to_lowercase()), "prompt={prompt:?}, response={response:?}, expected={expected:?}");
    }
}

#[test]
fn vector_mind_is_deterministic_for_fixed_prompts() {
    let model = VectorMind::new();
    assert_eq!(model.reply("explain math patterns"), model.reply("explain math patterns"));
}
