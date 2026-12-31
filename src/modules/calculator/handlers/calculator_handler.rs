use laravel::http::StatusCode; // Import code from another module, like grabbing tools from a toolbox
use laravel::prelude::*; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::base_module::responses::ApiResponse; // Import code from another module, like grabbing tools from a toolbox
use crate::modules::calculator::provider::calculator_service; // Import code from another module, like grabbing tools from a toolbox
use crate::modules::calculator::requests::StoreCalculationRequest; // Import code from another module, like grabbing tools from a toolbox
use crate::modules::calculator::resources::CalculationResource; // Import code from another module, like grabbing tools from a toolbox
use crate::modules::calculator::services::CalculatorError; // Import code from another module, like grabbing tools from a toolbox

pub async fn index() -> Response {
    // Define an async function, like a task that can wait for the database without freezing
    let service = calculator_service(); // Create a variable, like saving a value in a labeled box
    match service.list().await {
        // Wait for the async database call, like pausing until the answer comes back
        Ok(items) => {
            // Return success, like handing back the finished result
            let resources: Vec<CalculationResource> = // Create a variable, like saving a value in a labeled box
                items.into_iter().map(CalculationResource::from).collect(); // Execute this step, like running the next instruction in the recipe
            ApiResponse::ok("Calculations retrieved", resources).into_response() // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
        Err(err) => error_response(err), // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

pub async fn store(Valid(input): Valid<StoreCalculationRequest>) -> Response {
    // Define an async function, like a task that can wait for the database without freezing
    let service = calculator_service(); // Create a variable, like saving a value in a labeled box
    match service // Execute this step, like running the next instruction in the recipe
        .calculate(&input.operation, input.left_operand, input.right_operand) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
    { // Start of a code block, like opening a folder for these steps
        Ok(calculation) => { // Return success, like handing back the finished result
            let resource = CalculationResource::from(calculation); // Create a variable, like saving a value in a labeled box
            ApiResponse::created("Calculation completed", resource).into_response() // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
        Err(err) => error_response(err), // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

pub async fn show(Params(id): Params<i64>) -> Response {
    // Define an async function, like a task that can wait for the database without freezing
    let service = calculator_service(); // Create a variable, like saving a value in a labeled box
    match service.get(id).await {
        // Wait for the async database call, like pausing until the answer comes back
        Ok(calculation) => {
            // Return success, like handing back the finished result
            let resource = CalculationResource::from(calculation); // Create a variable, like saving a value in a labeled box
            ApiResponse::ok("Calculation retrieved", resource).into_response() // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
        Err(err) => error_response(err), // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

pub async fn destroy(Params(id): Params<i64>) -> Response {
    // Define an async function, like a task that can wait for the database without freezing
    let service = calculator_service(); // Create a variable, like saving a value in a labeled box
    match service.delete(id).await {
        // Wait for the async database call, like pausing until the answer comes back
        Ok(()) => ApiResponse::ok("Calculation deleted", ()).into_response(), // Return success, like handing back the finished result
        Err(err) => error_response(err), // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

fn error_response(err: CalculatorError) -> Response {
    // Define a function, like a reusable recipe of steps
    match err {
        // Execute this step, like running the next instruction in the recipe
        CalculatorError::UnsupportedOperation(op) => ApiResponse::error(
            // Execute this step, like running the next instruction in the recipe
            StatusCode::UNPROCESSABLE_ENTITY, // Execute this step, like running the next instruction in the recipe
            format!("Unsupported operation: {op}"), // Execute this step, like running the next instruction in the recipe
        ), // Execute this step, like running the next instruction in the recipe
        CalculatorError::DivisionByZero => {
            // Execute this step, like running the next instruction in the recipe
            ApiResponse::error(StatusCode::UNPROCESSABLE_ENTITY, "Division by zero is not allowed") // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
        CalculatorError::NotFound => {
            // Execute this step, like running the next instruction in the recipe
            ApiResponse::error(StatusCode::NOT_FOUND, "Calculation not found") // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
        CalculatorError::Internal(msg) => {
            // Execute this step, like running the next instruction in the recipe
            tracing::error!("calculator error: {msg}"); // Execute this step, like running the next instruction in the recipe
            ApiResponse::error(StatusCode::INTERNAL_SERVER_ERROR, msg) // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder
