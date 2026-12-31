use std::future::Future; // Import code from another module, like grabbing tools from a toolbox
use std::pin::Pin; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::calculator::models::Calculation; // Import code from another module, like grabbing tools from a toolbox

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>; // Execute this step, like running the next instruction in the recipe

pub trait CalculatorRepository: Send + Sync {
    // Execute this step, like running the next instruction in the recipe
    fn all(&self) -> BoxFuture<'_, laravel::Result<Vec<Calculation>>>; // Define a function, like a reusable recipe of steps
    fn find_by_id(&self, id: i64) -> BoxFuture<'_, laravel::Result<Option<Calculation>>>; // Define a function, like a reusable recipe of steps
    fn create(
        // Define a function, like a reusable recipe of steps
        &self,              // Execute this step, like running the next instruction in the recipe
        operation: String,  // Execute this step, like running the next instruction in the recipe
        left_operand: f64,  // Execute this step, like running the next instruction in the recipe
        right_operand: f64, // Execute this step, like running the next instruction in the recipe
        result: f64,        // Execute this step, like running the next instruction in the recipe
    ) -> BoxFuture<'_, laravel::Result<Calculation>>; // Execute this step, like running the next instruction in the recipe
    fn delete(&self, calculation: Calculation) -> BoxFuture<'_, laravel::Result<()>>; // Define a function, like a reusable recipe of steps
} // End of the code block, like closing the folder
