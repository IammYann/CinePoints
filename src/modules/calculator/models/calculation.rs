use laravel::model::model; // Import code from another module, like grabbing tools from a toolbox
use laravel::time::Timestamp; // Import code from another module, like grabbing tools from a toolbox

#[model] // Attribute macro, like a sticky note giving Rust extra instructions
pub struct Calculation {
    // Define a struct, like a custom container with labeled fields
    pub id: u64,               // Execute this step, like running the next instruction in the recipe
    pub operation: String,     // Execute this step, like running the next instruction in the recipe
    pub left_operand: f64,     // Execute this step, like running the next instruction in the recipe
    pub right_operand: f64,    // Execute this step, like running the next instruction in the recipe
    pub result: f64,           // Execute this step, like running the next instruction in the recipe
    pub created_at: Timestamp, // Execute this step, like running the next instruction in the recipe
    pub updated_at: Timestamp, // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder
