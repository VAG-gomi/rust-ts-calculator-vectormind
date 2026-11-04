use std::collections::HashMap;

const CORPUS: &[&str] = &[
    "math is a language of patterns and quantities",
    "a square root reverses a square operation",
    "division by zero is undefined because no finite quotient exists",
    "modulo returns the remainder after integer division",
    "a power multiplies a base by itself repeatedly",
    "engineering notation keeps scale visible with powers of ten",
    "computer science uses binary bits and hexadecimal digits",
    "binary place values are powers of two",
    "hexadecimal place values are powers of sixteen",
    "a derivative measures local change",
    "an integral accumulates a quantity over an interval",
    "the local math engine checks domains before it computes",
    "VectorMind explains mathematics and computer science only",
];

#[derive(Debug, Default)]
pub struct VectorMind {
    transitions: HashMap<String, HashMap<String, usize>>,
}

impl VectorMind {
    pub fn new() -> Self {
        let mut model = Self::default();
        for sentence in CORPUS {
            let mut previous = "<s>".to_string();
            for token in sentence.split_whitespace().chain(std::iter::once("</s>")) {
                *model.transitions.entry(previous.clone()).or_default().entry(token.to_string()).or_default() += 1;
                previous = token.to_string();
            }
        }
        model
    }

    pub fn transition_count(&self) -> usize {
        self.transitions.values().map(HashMap::len).sum()
    }

    fn math_domain(prompt: &str) -> bool {
        let lower = prompt.to_lowercase();
        lower.chars().any(|ch| ch.is_ascii_digit())
            || lower.contains("sqrt")
            || lower.contains("square root")
            || lower.contains("binary")
            || lower.contains("hex")
            || lower.contains("derivative")
            || lower.contains("integral")
            || lower.contains("math")
            || lower.contains("mod")
            || lower.contains("power")
            || lower.contains("convert")
    }

    fn simple_binary(prompt: &str) -> Option<(f64, char, f64)> {
        let normalized = prompt.trim().replace("**", "^");
        for op in ['+', '-', '*', '/', '%', '^'] {
            if let Some(index) = normalized[1..].find(op).map(|offset| offset + 1) {
                let left = normalized[..index].trim().parse::<f64>().ok()?;
                let right = normalized[index + 1..].trim().parse::<f64>().ok()?;
                return Some((left, op, right));
            }
        }
        None
    }

    fn generate_concept(&self, seed: &str, limit: usize) -> String {
        let mut words = Vec::new();
        let mut previous = if self.transitions.contains_key(seed) { seed.to_string() } else { "<s>".to_string() };
        for _ in 0..limit {
            let Some(next) = self.transitions.get(&previous).and_then(|choices| choices.iter().max_by(|a, b| a.1.cmp(b.1).then_with(|| a.0.cmp(b.0)))).map(|(word, _)| word.clone()) else { break };
            if next == "</s>" { break; }
            words.push(next.clone());
            previous = next;
        }
        words.join(" ")
    }

    pub fn reply(&self, prompt: &str) -> String {
        if !Self::math_domain(prompt) {
            return "VectorMind Mini is domain-locked: it answers mathematics, engineering, and computer-science number-system questions only.".into();
        }
        let lower = prompt.to_lowercase();
        if lower.contains("sqrt") || lower.contains("square root") {
            let value = lower.split(|ch: char| !ch.is_ascii_digit() && ch != '.' && ch != '-').find_map(|part| part.parse::<f64>().ok());
            return match value {
                Some(value) if value < 0.0 => "Math error: a real square root cannot take a negative input.".into(),
                Some(value) => format!("√({value}) = {}\n\nVectorMind used the inverse-of-squaring rule and checked the real-number domain first.", value.sqrt()),
                None => "Give VectorMind a value, for example: sqrt 144.".into(),
            };
        }
        if let Some((a, op, b)) = Self::simple_binary(&lower.replace(" ", "")) {
            if (op == '/' || op == '%') && b == 0.0 { return "Math error: division or modulo by zero is undefined.".into(); }
            let result = match op { '+' => a + b, '-' => a - b, '*' => a * b, '/' => a / b, '%' => a % b, '^' => a.powf(b), _ => unreachable!() };
            return format!("{a} {op} {b} = {result}\n\nVectorMind computed this with the calculator engine, then generated a concise math explanation.");
        }
        if lower.contains("binary") { return "Binary uses powers of two: 1, 2, 4, 8, 16… Read set bits and add their place values.".into(); }
        if lower.contains("hex") { return "Hexadecimal uses powers of sixteen and digits 0–9 plus A–F. For example, 0xFF = 15×16 + 15 = 255.".into(); }
        if lower.contains("derivative") { return "A derivative measures local change. For xⁿ, the power rule is d(xⁿ)/dx = n·xⁿ⁻¹.".into(); }
        if lower.contains("integral") { return "An integral accumulates area. For xⁿ, ∫xⁿ dx = xⁿ⁺¹/(n+1) + C when n ≠ −1.".into(); }
        format!("Concept note: {}.\n\nModel completion: {}", prompt.trim(), self.generate_concept("math", 14))
    }
}

#[cfg(test)]
mod tests {
    use super::VectorMind;

    #[test]
    fn trains_a_nonempty_next_token_model() {
        let model = VectorMind::new();
        assert!(model.transition_count() > 40);
        assert!(model.reply("what is binary?").contains("powers of two"));
    }

    #[test]
    fn stays_math_only_and_solves() {
        let model = VectorMind::new();
        assert!(model.reply("sqrt 144").contains("12"));
        assert!(model.reply("write a poem").contains("domain-locked"));
        assert!(model.reply("10 / 0").contains("undefined"));
    }
}
