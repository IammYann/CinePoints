use laravel::model::create; // Import code from another module, like grabbing tools from a toolbox
use laravel::prelude::*; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::calculator::models::Calculation; // Import code from another module, like grabbing tools from a toolbox
use crate::modules::calculator::repositories::calculator_repository::{
    // Import code from another module, like grabbing tools from a toolbox
    BoxFuture,
    CalculatorRepository, // Execute this step, like running the next instruction in the recipe
}; // End of the code block, like closing the folder

pub struct CalculatorRepositoryPg; // Define a struct, like a custom container with labeled fields

impl CalculatorRepository for CalculatorRepositoryPg {
    // Execute this step, like running the next instruction in the recipe
    fn all(&self) -> BoxFuture<'_, laravel::Result<Vec<Calculation>>> {
        // Define a function, like a reusable recipe of steps
        Box::pin(async move {
            // Execute this step, like running the next instruction in the recipe
            Calculation::query() // Execute this step, like running the next instruction in the recipe
                .latest(Calculation::created_at) // Execute this step, like running the next instruction in the recipe
                .get() // Execute this step, like running the next instruction in the recipe
                .await // Wait for the async database call, like pausing until the answer comes back
        }) // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    fn find_by_id(&self, id: i64) -> BoxFuture<'_, laravel::Result<Option<Calculation>>> {
        // Define a function, like a reusable recipe of steps
        Box::pin(async move { Calculation::find(id).await }) // Wait for the async database call, like pausing until the answer comes back
    } // End of the code block, like closing the folder

    fn create(
        // Define a function, like a reusable recipe of steps
        &self,              // Execute this step, like running the next instruction in the recipe
        operation: String,  // Execute this step, like running the next instruction in the recipe
        left_operand: f64,  // Execute this step, like running the next instruction in the recipe
        right_operand: f64, // Execute this step, like running the next instruction in the recipe
        result: f64,        // Execute this step, like running the next instruction in the recipe
    ) -> BoxFuture<'_, laravel::Result<Calculation>> {
        // Execute this step, like running the next instruction in the recipe
        Box::pin(async move {
            // Execute this step, like running the next instruction in the recipe
            create!(Calculation {
                // Execute this step, like running the next instruction in the recipe
                operation,     // Execute this step, like running the next instruction in the recipe
                left_operand,  // Execute this step, like running the next instruction in the recipe
                right_operand, // Execute this step, like running the next instruction in the recipe
                result,        // Execute this step, like running the next instruction in the recipe
            }) // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
        }) // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    fn delete(&self, calculation: Calculation) -> BoxFuture<'_, laravel::Result<()>> {
        // Define a function, like a reusable recipe of steps
        Box::pin(async move { calculation.delete().await }) // Wait for the async database call, like pausing until the answer comes back
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder
