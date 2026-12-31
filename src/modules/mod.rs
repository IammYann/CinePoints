pub mod admin; // Declare a submodule, like adding a new chapter to the project
pub mod auth; // Declare a submodule, like adding a new chapter to the project
pub mod base_module; // Declare a submodule, like adding a new chapter to the project
pub mod calculator; // Declare a submodule, like adding a new chapter to the project
pub mod catalogue; // Declare a submodule, like adding a new chapter to the project
pub mod fraud; // Declare a submodule, like adding a new chapter to the project
pub mod playback; // Declare a submodule, like adding a new chapter to the project
pub mod points; // Declare a submodule, like adding a new chapter to the project
pub mod reports; // Declare a submodule, like adding a new chapter to the project
pub mod rewards; // Declare a submodule, like adding a new chapter to the project

use laravel::prelude::*; // Import code from another module, like grabbing tools from a toolbox

pub fn routes(route: &mut Router) {
    // Define a function, like a reusable recipe of steps
    calculator::routes(route); // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder
