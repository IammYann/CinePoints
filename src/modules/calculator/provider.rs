use std::sync::Arc; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::calculator::repositories::CalculatorRepositoryPg; // Import code from another module, like grabbing tools from a toolbox
use crate::modules::calculator::services::CalculatorService; // Import code from another module, like grabbing tools from a toolbox

pub fn calculator_service() -> CalculatorService {
    // Define a function, like a reusable recipe of steps
    let repo = Arc::new(CalculatorRepositoryPg); // Create a variable, like saving a value in a labeled box
    CalculatorService::new(repo) // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder
