use thiserror::Error;

mod model;
pub use model::VectorMind;

#[derive(Debug, Error, PartialEq)]
pub enum CalculationError {
    #[error("Cannot divide by zero")]
    DivideByZero,
    #[error("Cannot calculate modulo with zero")]
    ModuloByZero,
    #[error("Cannot calculate square root of a negative number")]
    NegativeSquareRoot,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: f64,
}

#[derive(Default)]
pub struct CalculatorEngine {
    history: Vec<HistoryEntry>,
}

impl CalculatorEngine {
    pub fn add(&self, a: f64, b: f64) -> f64 { a + b }
    pub fn subtract(&self, a: f64, b: f64) -> f64 { a - b }
    pub fn multiply(&self, a: f64, b: f64) -> f64 { a * b }
    pub fn divide(&self, a: f64, b: f64) -> Result<f64, CalculationError> {
        if b == 0.0 { Err(CalculationError::DivideByZero) } else { Ok(a / b) }
    }
    pub fn power(&self, a: f64, b: f64) -> f64 { a.powf(b) }
    pub fn modulo(&self, a: f64, b: f64) -> Result<f64, CalculationError> {
        if b == 0.0 { Err(CalculationError::ModuloByZero) } else { Ok(a % b) }
    }
    pub fn square_root(&self, value: f64) -> Result<f64, CalculationError> {
        if value < 0.0 { Err(CalculationError::NegativeSquareRoot) } else { Ok(value.sqrt()) }
    }
    pub fn record(&mut self, expression: impl Into<String>, result: f64) {
        self.history.push(HistoryEntry { expression: expression.into(), result });
    }
    pub fn history(&self) -> &[HistoryEntry] { &self.history }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_all_operations_and_history() {
        let mut engine = CalculatorEngine::default();
        assert_eq!(engine.add(10.0, 5.0), 15.0);
        assert_eq!(engine.subtract(10.0, 5.0), 5.0);
        assert_eq!(engine.multiply(10.0, 5.0), 50.0);
        assert_eq!(engine.divide(10.0, 5.0), Ok(2.0));
        assert_eq!(engine.power(2.0, 3.0), 8.0);
        assert_eq!(engine.modulo(10.0, 3.0), Ok(1.0));
        assert_eq!(engine.square_root(144.0), Ok(12.0));
        engine.record("10 + 5", 15.0);
        assert_eq!(engine.history().len(), 1);
    }

    #[test]
    fn enforces_requested_error_rules() {
        let engine = CalculatorEngine::default();
        assert_eq!(engine.divide(1.0, 0.0), Err(CalculationError::DivideByZero));
        assert_eq!(engine.modulo(1.0, 0.0), Err(CalculationError::ModuloByZero));
        assert_eq!(engine.square_root(-1.0), Err(CalculationError::NegativeSquareRoot));
    }
}
