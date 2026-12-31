use laravel::http::{Json, StatusCode}; // Import code from another module, like grabbing tools from a toolbox
use laravel::prelude::*; // Import code from another module, like grabbing tools from a toolbox
use serde::Serialize; // Import code from another module, like grabbing tools from a toolbox

#[derive(Debug, Serialize)] // Attribute macro, like a sticky note giving Rust extra instructions
pub struct ApiResponse<T: Serialize> {
    // Define a struct, like a custom container with labeled fields
    pub success: bool,   // Execute this step, like running the next instruction in the recipe
    pub message: String, // Execute this step, like running the next instruction in the recipe
    pub data: Option<T>, // Execute this step, like running the next instruction in the recipe
    #[serde(skip_serializing_if = "Option::is_none")]
    // Attribute macro, like a sticky note giving Rust extra instructions
    pub meta: Option<serde_json::Value>, // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

impl<T: Serialize> ApiResponse<T> {
    // Execute this step, like running the next instruction in the recipe
    pub fn ok(message: impl Into<String>, data: T) -> (StatusCode, Json<Self>) {
        // Define a function, like a reusable recipe of steps
        (
            // Execute this step, like running the next instruction in the recipe
            StatusCode::OK, // Execute this step, like running the next instruction in the recipe
            Json(Self {
                // Execute this step, like running the next instruction in the recipe
                success: true, // Execute this step, like running the next instruction in the recipe
                message: message.into(), // Execute this step, like running the next instruction in the recipe
                data: Some(data), // Execute this step, like running the next instruction in the recipe
                meta: None,    // Execute this step, like running the next instruction in the recipe
            }), // Execute this step, like running the next instruction in the recipe
        ) // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    pub fn created(message: impl Into<String>, data: T) -> (StatusCode, Json<Self>) {
        // Define a function, like a reusable recipe of steps
        (
            // Execute this step, like running the next instruction in the recipe
            StatusCode::CREATED, // Execute this step, like running the next instruction in the recipe
            Json(Self {
                // Execute this step, like running the next instruction in the recipe
                success: true, // Execute this step, like running the next instruction in the recipe
                message: message.into(), // Execute this step, like running the next instruction in the recipe
                data: Some(data), // Execute this step, like running the next instruction in the recipe
                meta: None,    // Execute this step, like running the next instruction in the recipe
            }), // Execute this step, like running the next instruction in the recipe
        ) // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

impl ApiResponse<()> {
    // Execute this step, like running the next instruction in the recipe
    pub fn error(status: StatusCode, message: impl Into<String>) -> Response {
        // Define a function, like a reusable recipe of steps
        (
            // Execute this step, like running the next instruction in the recipe
            status, // Execute this step, like running the next instruction in the recipe
            Json(Self {
                // Execute this step, like running the next instruction in the recipe
                success: false, // Execute this step, like running the next instruction in the recipe
                message: message.into(), // Execute this step, like running the next instruction in the recipe
                data: None,     // Execute this step, like running the next instruction in the recipe
                meta: None,     // Execute this step, like running the next instruction in the recipe
            }), // Execute this step, like running the next instruction in the recipe
        ) // Execute this step, like running the next instruction in the recipe
            .into_response() // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder
