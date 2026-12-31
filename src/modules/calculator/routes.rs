use laravel::prelude::*; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::calculator::handlers::calculator_handler; // Import code from another module, like grabbing tools from a toolbox

pub fn routes(route: &mut Router) {
    // Define a function, like a reusable recipe of steps
    route.get("/calculations", calculator_handler::index); // Execute this step, like running the next instruction in the recipe
    route.post("/calculations", calculator_handler::store); // Execute this step, like running the next instruction in the recipe
    route.get("/calculations/{id}", calculator_handler::show); // Execute this step, like running the next instruction in the recipe
    route.delete("/calculations/{id}", calculator_handler::destroy); // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder
