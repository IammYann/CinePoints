use serde::Serialize; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::calculator::models::Calculation; // Import code from another module, like grabbing tools from a toolbox

#[derive(Debug, Serialize)] // Attribute macro, like a sticky note giving Rust extra instructions
pub struct CalculationResource {
    // Define a struct, like a custom container with labeled fields
    pub id: u64,            // Execute this step, like running the next instruction in the recipe
    pub operation: String,  // Execute this step, like running the next instruction in the recipe
    pub left_operand: f64,  // Execute this step, like running the next instruction in the recipe
    pub right_operand: f64, // Execute this step, like running the next instruction in the recipe
    pub result: f64,        // Execute this step, like running the next instruction in the recipe
    pub created_at: String, // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

impl From<Calculation> for CalculationResource {
    // Execute this step, like running the next instruction in the recipe
    fn from(model: Calculation) -> Self {
        // Define a function, like a reusable recipe of steps
        Self {
            // Execute this step, like running the next instruction in the recipe
            id: model.id,               // Execute this step, like running the next instruction in the recipe
            operation: model.operation, // Execute this step, like running the next instruction in the recipe
            left_operand: model.left_operand, // Execute this step, like running the next instruction in the recipe
            right_operand: model.right_operand, // Execute this step, like running the next instruction in the recipe
            result: model.result,       // Execute this step, like running the next instruction in the recipe
            created_at: model.created_at.to_string(), // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder
