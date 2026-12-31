use std::sync::Arc; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::calculator::models::Calculation; // Import code from another module, like grabbing tools from a toolbox
use crate::modules::calculator::repositories::CalculatorRepository; // Import code from another module, like grabbing tools from a toolbox

#[derive(Debug, thiserror::Error)] // Attribute macro, like a sticky note giving Rust extra instructions
pub enum CalculatorError {
    // Execute this step, like running the next instruction in the recipe
    #[error("unsupported operation: {0}")] // Attribute macro, like a sticky note giving Rust extra instructions
    UnsupportedOperation(String), // Execute this step, like running the next instruction in the recipe
    #[error("division by zero is not allowed")] // Attribute macro, like a sticky note giving Rust extra instructions
    DivisionByZero, // Execute this step, like running the next instruction in the recipe
    #[error("calculation not found")] // Attribute macro, like a sticky note giving Rust extra instructions
    NotFound, // Execute this step, like running the next instruction in the recipe
    #[error("internal error: {0}")] // Attribute macro, like a sticky note giving Rust extra instructions
    Internal(String), // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

impl From<laravel::Error> for CalculatorError {
    // Execute this step, like running the next instruction in the recipe
    fn from(err: laravel::Error) -> Self {
        // Define a function, like a reusable recipe of steps
        Self::Internal(err.to_string()) // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

pub struct CalculatorService {
    // Define a struct, like a custom container with labeled fields
    repo: Arc<dyn CalculatorRepository>, // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

impl CalculatorService {
    // Execute this step, like running the next instruction in the recipe
    pub fn new(repo: Arc<dyn CalculatorRepository>) -> Self {
        // Define a function, like a reusable recipe of steps
        Self { repo } // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    pub async fn list(&self) -> Result<Vec<Calculation>, CalculatorError> {
        // Define an async function, like a task that can wait for the database without freezing
        Ok(self.repo.all().await?) // Wait for the async database call, like pausing until the answer comes back
    } // End of the code block, like closing the folder

    pub async fn get(&self, id: i64) -> Result<Calculation, CalculatorError> {
        // Define an async function, like a task that can wait for the database without freezing
        self.repo // Execute this step, like running the next instruction in the recipe
            .find_by_id(id) // Execute this step, like running the next instruction in the recipe
            .await? // Wait for the async database call, like pausing until the answer comes back
            .ok_or(CalculatorError::NotFound) // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    pub async fn calculate(
        // Define an async function, like a task that can wait for the database without freezing
        &self,           // Execute this step, like running the next instruction in the recipe
        operation: &str, // Execute this step, like running the next instruction in the recipe
        left: f64,       // Execute this step, like running the next instruction in the recipe
        right: f64,      // Execute this step, like running the next instruction in the recipe
    ) -> Result<Calculation, CalculatorError> {
        // Execute this step, like running the next instruction in the recipe
        let normalized = operation.trim().to_lowercase(); // Create a variable, like saving a value in a labeled box
        let result = match normalized.as_str() {
            // Create a variable, like saving a value in a labeled box
            "add" | "+" => left + right, // Execute this step, like running the next instruction in the recipe
            "subtract" | "-" => left - right, // Execute this step, like running the next instruction in the recipe
            "multiply" | "*" => left * right, // Execute this step, like running the next instruction in the recipe
            "divide" | "/" => {
                // Execute this step, like running the next instruction in the recipe
                if right == 0.0 {
                    // Conditional check, like asking a yes-or-no question before acting
                    return Err(CalculatorError::DivisionByZero); // Execute this step, like running the next instruction in the recipe
                } // End of the code block, like closing the folder
                left / right // Execute this step, like running the next instruction in the recipe
            } // End of the code block, like closing the folder
            _ => return Err(CalculatorError::UnsupportedOperation(operation.to_string())), // Execute this step, like running the next instruction in the recipe
        }; // End of the code block, like closing the folder

        Ok(self.repo.create(normalized, left, right, result).await?) // Wait for the async database call, like pausing until the answer comes back
    } // End of the code block, like closing the folder

    pub async fn delete(&self, id: i64) -> Result<(), CalculatorError> {
        // Define an async function, like a task that can wait for the database without freezing
        let calculation = self.get(id).await?; // Create a variable, like saving a value in a labeled box
        self.repo.delete(calculation).await?; // Wait for the async database call, like pausing until the answer comes back
        Ok(()) // Return success, like handing back the finished result
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder
