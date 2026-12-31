use laravel::prelude::*; // Import code from another module, like grabbing tools from a toolbox

#[laravel::input] // Attribute macro, like a sticky note giving Rust extra instructions
#[validate(anyone)] // Attribute macro, like a sticky note giving Rust extra instructions
pub struct StoreCalculationRequest {
    // Define a struct, like a custom container with labeled fields
    #[validate(required)] // Attribute macro, like a sticky note giving Rust extra instructions
    pub operation: String, // Execute this step, like running the next instruction in the recipe
    pub left_operand: f64,  // Execute this step, like running the next instruction in the recipe
    pub right_operand: f64, // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder
