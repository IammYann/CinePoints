use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

use crate::modules::points::service::{create_wallet_for_user, credit_points}; // Grab the tools we need from the toolbox, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `RegisterInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct RegisterInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub name: String,             // Make this visible outside this file, meaning we do this step next
    pub email: String,            // Make this visible outside this file, meaning we do this step next
    pub password: String,         // Make this visible outside this file, meaning we do this step next
    pub timezone: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub referral_code: Option<String>, // Execute this step, like running the next instruction in the recipe
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `LoginInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct LoginInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub email: String,    // Make this visible outside this file, meaning we do this step next
    pub password: String, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Attribute macro, like a sticky note giving Rust extra instructions
pub struct VerifyEmailInput {
    // Define a struct, like a custom container with labeled fields
    pub email: Option<String>,
    pub otp: Option<String>,
    pub token: Option<String>,
} // End of the code block, like closing the folder

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `UpdateProfileInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct UpdateProfileInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub name: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub timezone: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub referral_code: Option<String>, // Execute this step, like running the next instruction in the recipe
} // Close the box for this step, meaning we do this step next

#[derive(serde::Serialize, serde::Deserialize)]
struct PendingRegistration {
    name: String,
    email: String,
    password_hash: String,
    timezone: String,
    referral_code: Option<String>,
    otp: String,
    #[serde(default)]
    attempts: u8,
}

fn b64_encode(input: &[u8]) -> String {
    const TBL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = if chunk.len() > 1 { chunk[1] as usize } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as usize } else { 0 };
        out.push(TBL[b0 >> 2] as char);
        out.push(TBL[((b0 & 3) << 4) | (b1 >> 4)] as char);
        out.push(if chunk.len() > 1 {
            TBL[((b1 & 15) << 2) | (b2 >> 6)] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 { TBL[b2 & 63] as char } else { '=' });
    }
    out
}

fn send_mailtrap_otp(to_email: &str, otp: &str) -> Result<(), String> {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpStream;

    let host = std::env::var("MAIL_HOST").unwrap_or_else(|_| "sandbox.smtp.mailtrap.io".to_string());
    let port = std::env::var("MAIL_PORT").unwrap_or_else(|_| "2525".to_string());
    let user = std::env::var("MAIL_USERNAME").unwrap_or_default();
    let pass = std::env::var("MAIL_PASSWORD").unwrap_or_default();
    let from = std::env::var("MAIL_FROM_ADDRESS").unwrap_or_else(|_| "noreply@token.local".to_string());

    let mut stream = TcpStream::connect(format!("{host}:{port}")).map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
    let mut line = String::new();
    let _ = reader.read_line(&mut line);

    let cmds = [
        "HELO localhost\r\n".to_string(),
        "AUTH LOGIN\r\n".to_string(),
        format!("{}\r\n", b64_encode(user.as_bytes())),
        format!("{}\r\n", b64_encode(pass.as_bytes())),
        format!("MAIL FROM:<{from}>\r\n"),
        format!("RCPT TO:<{to_email}>\r\n"),
        "DATA\r\n".to_string(),
        format!(
            "From: {from}\r\nTo: {to_email}\r\nSubject: Verify your account - OTP Code\r\n\r\nYour verification OTP code is: {otp}\r\n\r\nThis code expires in 15 minutes.\r\n.\r\n"
        ),
        "QUIT\r\n".to_string(),
    ];

    for cmd in cmds {
        stream.write_all(cmd.as_bytes()).map_err(|e| e.to_string())?;
        line.clear();
        let _ = reader.read_line(&mut line);
    }
    Ok(())
}

pub async fn register(req: Request) -> laravel::Result<Response> {
    let input: RegisterInput = req.json()?;

    if !input.email.trim().to_lowercase().ends_with("@gmail.com") {
        return Ok(Response::new(laravel::http::Json(json!({
            "error": "Email must end with @gmail.com"
        })))
        .with_status(400));
    }

    let has_upper = input.password.chars().any(|c| c.is_ascii_uppercase());
    let has_symbol = input.password.chars().any(|c| !c.is_alphanumeric());
    if input.password.len() <= 8 || !has_upper || !has_symbol {
        return Ok(Response::new(laravel::http::Json(json!({
            "error": "Password must be more than 8 characters, include an uppercase letter, and include a symbol"
        })))
        .with_status(400));
    }

    let exists = db::table("users")
        .filter(col("email").eq(input.email.as_str()))
        .select(["id"])
        .first::<i64>()
        .await?
        .is_some();
    if exists {
        return Ok(Response::new(laravel::http::Json(json!({ "error": "Email already registered" }))).with_status(400));
    }

    let tz = input.timezone.unwrap_or_else(|| "UTC".to_string());
    let password_hash = laravel::hash::make(&input.password).await?;

    let mut rand_bytes = [0u8; 4];
    {
        use std::io::Read;
        let mut f = std::fs::File::open("/dev/urandom")?;
        f.read_exact(&mut rand_bytes)?;
    }
    let otp = format!("{:06}", 100_000 + (u32::from_le_bytes(rand_bytes) % 900_000));

    let pending = PendingRegistration {
        name: input.name,
        email: input.email.clone(),
        password_hash: password_hash.as_str().to_string(),
        timezone: tz,
        referral_code: input.referral_code,
        otp: otp.clone(),
        attempts: 0,
    };
    let key = format!("pending_reg:{}", input.email);
    laravel::cache::put(&key, &pending, std::time::Duration::from_secs(900)).await?;

    let to_email = input.email.clone();
    let otp_clone = otp.clone();
    match tokio::task::spawn_blocking(move || send_mailtrap_otp(&to_email, &otp_clone)).await {
        Ok(Ok(())) => tracing::info!(email = %input.email, "OTP email sent to Mailtrap"),
        Ok(Err(e)) => tracing::error!(email = %input.email, error = %e, "Failed to send OTP to Mailtrap"),
        Err(e) => tracing::error!(email = %input.email, error = %e, "Mailtrap task panicked"),
    }

    Ok(Response::new(laravel::http::Json(json!({
        "email": input.email,
        "otp_sent": true,
    }))))
}

// Async HTTP/service handler `login`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn login(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let input: LoginInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    #[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `UserRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct UserRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,          // Do this step, meaning we do this step next
        name: String,     // Do this step, meaning we do this step next
        email: String,    // Do this step, meaning we do this step next
        password: String, // Do this step, meaning we do this step next
        timezone: String, // Do this step, meaning we do this step next
        role: String,     // Do this step, meaning we do this step next
        status: String,   // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let user: Option<UserRow> = db::table("users") // Do this step, meaning we do this step next
        .filter(col("email").eq(input.email.as_str())) // Do this step, meaning we do this step next
        .select(["id", "name", "email", "password", "timezone", "role", "status"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let Some(user) = user else {
        // Save this info in a labeled sticky note, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "invalid credentials" }))).with_status(401)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    if !laravel::hash::check(&input.password, &user.password).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "invalid credentials" }))).with_status(401)); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    if user.status == "suspended" {
        return Ok(Response::new(laravel::http::Json(json!({ "error": "Account is suspended" }))).with_status(403));
    }

    let auth_token = crate::modules::auth::token::sign_user_id(user.id); // Create a variable, like saving a value in a labeled box

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "token": auth_token, // Execute this step, like running the next instruction in the recipe
            "user": { // Do this step, meaning we do this step next
                "id": user.id, // Do this step, meaning we do this step next
                "name": user.name, // Do this step, meaning we do this step next
                "email": user.email, // Do this step, meaning we do this step next
                "timezone": user.timezone, // Do this step, meaning we do this step next
                "role": user.role, // Do this step, meaning we do this step next
                "status": user.status, // Do this step, meaning we do this step next
            } // Close the box for this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `profile`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn profile(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `ProfileRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct ProfileRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,          // Do this step, meaning we do this step next
        name: String,     // Do this step, meaning we do this step next
        email: String,    // Do this step, meaning we do this step next
        timezone: String, // Do this step, meaning we do this step next
        role: String,     // Do this step, meaning we do this step next
        status: String,   // Do this step, meaning we do this step next
        ab_group: String, // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let user: Option<ProfileRow> = db::table("users") // Do this step, meaning we do this step next
        .filter(col("id").eq(user_id)) // Do this step, meaning we do this step next
        .select(["id", "name", "email", "timezone", "role", "status", "ab_group"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    match user {
        // Pick the right path based on what happened, meaning we do this step next
        Some(u) => Ok(Response::new(laravel::http::Json(json!(u)))), // Do this step, meaning we do this step next
        None => Ok(Response::new(laravel::http::Json(json!({ "error": "user not found" }))).with_status(404)), // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `update_profile`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn update_profile(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };
    let input: UpdateProfileInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    if let Some(name) = input.name {
        // Ask a yes/no question before moving on, meaning we do this step next
        db::table("users") // Do this step, meaning we do this step next
            .filter(col("id").eq(user_id)) // Do this step, meaning we do this step next
            .update(values! { "name": name.as_str() }) // Do this step, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
    if let Some(tz) = input.timezone {
        // Ask a yes/no question before moving on, meaning we do this step next
        db::table("users") // Do this step, meaning we do this step next
            .filter(col("id").eq(user_id)) // Do this step, meaning we do this step next
            .update(values! { "timezone": tz.as_str() }) // Do this step, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "updated": true })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

pub async fn verify_email(req: Request) -> laravel::Result<Response> {
    let input: VerifyEmailInput = req.json()?;
    let email = input.email.unwrap_or_default().trim().to_string();
    let code = input.otp.or(input.token).unwrap_or_default().trim().to_string();
    let key = format!("pending_reg:{email}");

    let pending: Option<PendingRegistration> = laravel::cache::get(&key).await?;
    let Some(mut p) = pending else {
        return Ok(Response::new(laravel::http::Json(json!({ "error": "Invalid or expired OTP" }))).with_status(400));
    };

    if p.otp != code {
        p.attempts = p.attempts.saturating_add(1);
        if p.attempts >= 5 {
            let _ = laravel::cache::forget(&key).await;
            return Ok(Response::new(laravel::http::Json(
                json!({ "error": "Too many failed OTP attempts. Please register again." }),
            ))
            .with_status(429));
        }
        laravel::cache::put(&key, &p, std::time::Duration::from_secs(900)).await?;
        return Ok(Response::new(laravel::http::Json(json!({ "error": "Invalid OTP code" }))).with_status(400));
    }

    let user_id = db::transaction(async |_| {
        let ab_group = if laravel::time::Timestamp::now().as_second() % 2 == 0 {
            "points"
        } else {
            "control"
        };

        let uid = db::table("users")
            .insert_get_id(
                values! {
                    "name": p.name.as_str(),
                    "email": p.email.as_str(),
                    "password": p.password_hash.as_str(),
                    "timezone": p.timezone.as_str(),
                    "email_verified_at": laravel::time::Timestamp::now(),
                    "status": "active",
                    "role": "user",
                    "ab_group": ab_group,
                },
                "id",
            )
            .await? as i64;

        create_wallet_for_user(uid)
            .await
            .map_err(|e| laravel::Error::msg(e.to_string()))?;

        if let Some(ref_token) = p.referral_code.as_deref().filter(|s| !s.is_empty()) {
            #[derive(db::FromRow)]
            struct InviteRow {
                id: i64,
                referrer_id: i64,
                used_by_user_id: Option<i64>,
            }

            let invite: Option<InviteRow> = db::table("referral_invites")
                .filter(col("token").eq(ref_token))
                .select(["id", "referrer_id", "used_by_user_id"])
                .lock_for_update()
                .first()
                .await?;

            if let Some(inv) = invite {
                if inv.used_by_user_id.is_none() {
                    db::table("referral_invites")
                        .filter(col("id").eq(inv.id))
                        .update(values! {
                            "used_by_user_id": uid,
                            "used_at": laravel::time::Timestamp::now(),
                        })
                        .await?;

                    let ref_id = inv.referrer_id;
                    if ref_id > 0 && ref_id != uid {
                        let month_start = format!("{}-01 00:00:00", laravel::time::Timestamp::now().format("%Y-%m"));
                        let monthly_count = db::table("referrals")
                            .filter(col("referrer_id").eq(ref_id))
                            .filter(col("created_at").ge(month_start.as_str()))
                            .count()
                            .await?;

                        let ref_rule_raw: Option<String> = db::table("reward_rules")
                            .filter(col("code").eq("referral_bonus"))
                            .filter(col("is_active").eq(true))
                            .select(["config_json"])
                            .first()
                            .await
                            .ok()
                            .flatten();
                        let ref_rule = ref_rule_raw.and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
                        let monthly_limit = ref_rule
                            .as_ref()
                            .and_then(|v| {
                                v.get("max_per_month")
                                    .or_else(|| v.get("max_per_day"))
                                    .and_then(|x| x.as_u64())
                            })
                            .unwrap_or(5);

                        if monthly_count < monthly_limit {
                            if let Some(ref_wallet_id) = db::table("wallets")
                                .filter(col("user_id").eq(ref_id))
                                .select(["id"])
                                .first::<i64>()
                                .await?
                            {
                                let ref_pts_raw: Option<String> = db::table("reward_rules")
                                    .filter(col("code").eq("referral_bonus"))
                                    .filter(col("is_active").eq(true))
                                    .select(["config_json"])
                                    .first()
                                    .await
                                    .ok()
                                    .flatten();
                                let ref_pts = ref_pts_raw
                                    .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                                    .and_then(|v| v.get("points").and_then(|x| x.as_i64()))
                                    .unwrap_or(70);
                                let event_id = format!("referral:{ref_id}:{uid}");
                                credit_points(ref_wallet_id, ref_pts, &event_id, "Referral bonus", None, true, 90)
                                    .await
                                    .map_err(|e| laravel::Error::msg(e.to_string()))?;

                                db::table("referrals")
                                    .insert(values! {
                                        "referrer_id": ref_id,
                                        "referred_user_id": uid,
                                        "points_awarded": ref_pts,
                                        "created_at": laravel::time::Timestamp::now(),
                                    })
                                    .await?;
                            }
                        }
                    }
                }
            }
        }

        Ok::<i64, laravel::Error>(uid)
    })
    .await?;

    let _ = laravel::cache::forget(&key).await;
    let auth_token = crate::modules::auth::token::sign_user_id(user_id);

    Ok(Response::new(laravel::http::Json(json!({
        "verified": true,
        "user_id": user_id,
        "token": auth_token,
        "user": {
            "id": user_id,
            "name": p.name,
            "email": p.email,
            "role": "user",
        }
    })))
    .with_status(201))
}
