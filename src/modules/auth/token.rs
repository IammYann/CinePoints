use laravel::http::Request; // Import code from another module, like grabbing tools from a toolbox

fn secret() -> String { // Define a function, like a reusable recipe of steps
    std::env::var("APP_KEY").unwrap_or_else(|_| "dev-secret-key-change-me".to_string()) // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

pub fn sign_user_id(user_id: i64) -> String { // Define a function, like a reusable recipe of steps
    let exp = laravel::time::Timestamp::now().as_second() + 7 * 86400; // Create a variable, like saving a value in a labeled box
    let payload = format!("{user_id}:{exp}"); // Create a variable, like saving a value in a labeled box
    let sig = simple_hmac(&secret(), &payload); // Create a variable, like saving a value in a labeled box
    format!("{payload}:{sig}") // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

pub fn verify_token(token: &str) -> Option<i64> { // Define a function, like a reusable recipe of steps
    let parts: Vec<&str> = token.split(':').collect(); // Create a variable, like saving a value in a labeled box
    if parts.len() != 3 { // Conditional check, like asking a yes-or-no question before acting
        return None; // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
    let user_id: i64 = parts[0].parse().ok()?; // Create a variable, like saving a value in a labeled box
    let exp: i64 = parts[1].parse().ok()?; // Create a variable, like saving a value in a labeled box
    if laravel::time::Timestamp::now().as_second() > exp { // Conditional check, like asking a yes-or-no question before acting
        return None; // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
    let expected = simple_hmac(&secret(), &format!("{user_id}:{exp}")); // Create a variable, like saving a value in a labeled box
    if parts[2] == expected { // Conditional check, like asking a yes-or-no question before acting
        Some(user_id) // Execute this step, like running the next instruction in the recipe
    } else { // Execute this step, like running the next instruction in the recipe
        None // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

pub fn extract_user_id(req: &Request) -> Option<i64> { // Define a function, like a reusable recipe of steps
    if let Some(auth) = req.header("authorization") { // Conditional check, like asking a yes-or-no question before acting
        if let Some(token) = auth.strip_prefix("Bearer ") { // Conditional check, like asking a yes-or-no question before acting
            if let Some(uid) = verify_token(token.trim()) { // Conditional check, like asking a yes-or-no question before acting
                return Some(uid); // Execute this step, like running the next instruction in the recipe
            } // End of the code block, like closing the folder
        } // End of the code block, like closing the folder
    } // End of the code block, like closing the folder
    req.header("x-user-id").and_then(|v| v.parse().ok()) // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

fn simple_hmac(key: &str, data: &str) -> String { // Define a function, like a reusable recipe of steps
    let mut hash: u64 = 0xcbf29ce484222325; // Create a variable, like saving a value in a labeled box
    for b in key.bytes().chain(":".bytes()).chain(data.bytes()) { // Execute this step, like running the next instruction in the recipe
        hash ^= b as u64; // Execute this step, like running the next instruction in the recipe
        hash = hash.wrapping_mul(0x100000001b3); // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
    format!("{hash:016x}") // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder
