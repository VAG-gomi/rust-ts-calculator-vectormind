use calculator_engine::VectorMind;
use serde::Serialize;
use std::sync::Mutex;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum CalculationError {
    #[error("Cannot divide by zero")]
    DivideByZero,
    #[error("Cannot calculate modulo with zero")]
    ModuloByZero,
    #[error("Cannot calculate square root of a negative number")]
    NegativeSquareRoot,
    #[error("Unknown calculator operation")]
    InvalidOperation,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result: f64,
}

#[derive(Default)]
pub struct CalculatorEngine {
    history: Vec<HistoryEntry>,
}

impl CalculatorEngine {
    pub fn add(&mut self, a: f64, b: f64) -> f64 { a + b }
    pub fn subtract(&mut self, a: f64, b: f64) -> f64 { a - b }
    pub fn multiply(&mut self, a: f64, b: f64) -> f64 { a * b }
    pub fn divide(&mut self, a: f64, b: f64) -> Result<f64, CalculationError> {
        if b == 0.0 { Err(CalculationError::DivideByZero) } else { Ok(a / b) }
    }
    pub fn power(&mut self, a: f64, b: f64) -> f64 { a.powf(b) }
    pub fn modulo(&mut self, a: f64, b: f64) -> Result<f64, CalculationError> {
        if b == 0.0 { Err(CalculationError::ModuloByZero) } else { Ok(a % b) }
    }
    pub fn square_root(&mut self, value: f64) -> Result<f64, CalculationError> {
        if value < 0.0 { Err(CalculationError::NegativeSquareRoot) } else { Ok(value.sqrt()) }
    }
    pub fn record(&mut self, expression: String, result: f64) {
        self.history.push(HistoryEntry { expression, result });
    }
    pub fn history(&self) -> &[HistoryEntry] { &self.history }
}

pub mod commands {
use super::*;
use tauri::State;

#[tauri::command]
pub fn calculate(operation: String, a: f64, b: Option<f64>, state: State<'_, Mutex<CalculatorEngine>>) -> Result<f64, String> {
    let mut engine = state.lock().map_err(|_| "Calculator state unavailable".to_string())?;
    let result = match operation.as_str() {
        "add" => Ok(engine.add(a, b.ok_or("Second number required")?)),
        "subtract" => Ok(engine.subtract(a, b.ok_or("Second number required")?)),
        "multiply" => Ok(engine.multiply(a, b.ok_or("Second number required")?)),
        "divide" => engine.divide(a, b.ok_or("Second number required")?),
        "power" => Ok(engine.power(a, b.ok_or("Second number required")?)),
        "modulo" => engine.modulo(a, b.ok_or("Second number required")?),
        "sqrt" => engine.square_root(a),
        _ => Err(CalculationError::InvalidOperation),
    }.map_err(|error| error.to_string())?;
    engine.record(format!("{}({})", operation, a), result);
    Ok(result)
}

#[tauri::command]
pub fn get_history(state: State<'_, Mutex<CalculatorEngine>>) -> Result<Vec<HistoryEntry>, String> {
    let engine = state.lock().map_err(|_| "Calculator state unavailable".to_string())?;
    Ok(engine.history().to_vec())
}

#[tauri::command]
pub fn vector_mind_reply(prompt: String, state: State<'_, Mutex<VectorMind>>) -> Result<String, String> {
    let model = state.lock().map_err(|_| "VectorMind state unavailable".to_string())?;
    Ok(model.reply(&prompt))
}
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::<tauri::Wry>::default()
        .manage(Mutex::new(CalculatorEngine::default()))
        .manage(Mutex::new(VectorMind::new()))
        .invoke_handler(tauri::generate_handler![commands::calculate, commands::get_history, commands::vector_mind_reply])
        .run(tauri::generate_context!())
        .expect("error while running Tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_and_history_work() {
        let mut engine = CalculatorEngine::default();
        assert_eq!(engine.add(10.0, 5.0), 15.0);
        assert_eq!(engine.power(2.0, 3.0), 8.0);
        assert_eq!(engine.square_root(144.0), Ok(12.0));
        engine.record("sqrt(144)".into(), 12.0);
        assert_eq!(engine.history().len(), 1);
    }

    #[test]
    fn domain_errors_are_clean() {
        let mut engine = CalculatorEngine::default();
        assert_eq!(engine.divide(1.0, 0.0), Err(CalculationError::DivideByZero));
        assert_eq!(engine.modulo(1.0, 0.0), Err(CalculationError::ModuloByZero));
        assert_eq!(engine.square_root(-1.0), Err(CalculationError::NegativeSquareRoot));
    }
}
