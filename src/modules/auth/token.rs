use laravel::http::{Json, Request, Response}; // Import code from another module, like grabbing tools from a toolbox
use serde_json::json;

fn secret() -> String {
    // Define a function, like a reusable recipe of steps
    let key = std::env::var("APP_KEY").expect("APP_KEY must be set");
    assert!(!key.trim().is_empty(), "APP_KEY must not be empty");
    key
} // End of the code block, like closing the folder

pub fn sign_user_id(user_id: i64) -> String {
    // Define a function, like a reusable recipe of steps
    let exp = laravel::time::Timestamp::now().as_second() + 7 * 86400; // Create a variable, like saving a value in a labeled box
    let payload = format!("{user_id}:{exp}"); // Create a variable, like saving a value in a labeled box
    let sig = simple_hmac(&secret(), &payload); // Create a variable, like saving a value in a labeled box
    format!("{payload}:{sig}") // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

pub fn verify_token(token: &str) -> Option<i64> {
    // Define a function, like a reusable recipe of steps
    let parts: Vec<&str> = token.split(':').collect(); // Create a variable, like saving a value in a labeled box
    if parts.len() != 3 {
        // Conditional check, like asking a yes-or-no question before acting
        return None; // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
    let user_id: i64 = parts[0].parse().ok()?; // Create a variable, like saving a value in a labeled box
    let exp: i64 = parts[1].parse().ok()?; // Create a variable, like saving a value in a labeled box
    if laravel::time::Timestamp::now().as_second() > exp {
        // Conditional check, like asking a yes-or-no question before acting
        return None; // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
    let expected = simple_hmac(&secret(), &format!("{user_id}:{exp}")); // Create a variable, like saving a value in a labeled box
    if parts[2] == expected {
        // Conditional check, like asking a yes-or-no question before acting
        Some(user_id) // Execute this step, like running the next instruction in the recipe
    } else {
        // Execute this step, like running the next instruction in the recipe
        None // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder
} // End of the code block, like closing the folder

pub fn extract_user_id(req: &Request) -> Option<i64> {
    // Define a function, like a reusable recipe of steps
    if let Some(auth) = req.header("authorization") {
        // Conditional check, like asking a yes-or-no question before acting
        if let Some(token) = auth.strip_prefix("Bearer ") {
            // Conditional check, like asking a yes-or-no question before acting
            if let Some(uid) = verify_token(token.trim()) {
                // Conditional check, like asking a yes-or-no question before acting
                return Some(uid); // Execute this step, like running the next instruction in the recipe
            } // End of the code block, like closing the folder
        } // End of the code block, like closing the folder
    } // End of the code block, like closing the folder
    None
} // End of the code block, like closing the folder

pub fn require_user_id(req: &Request) -> Result<i64, Response> {
    extract_user_id(req).ok_or_else(|| {
        Response::new(Json(json!({ "error": "Unauthorized" }))).with_status(laravel::http::StatusCode::UNAUTHORIZED)
    })
}

fn simple_hmac(key: &str, data: &str) -> String {
    hmac_sha256_hex(key.as_bytes(), data.as_bytes())
}

pub fn hmac_sha256_hex(key: &[u8], data: &[u8]) -> String {
    const BLOCK_SIZE: usize = 64;
    let mut k = [0u8; BLOCK_SIZE];
    if key.len() > BLOCK_SIZE {
        let hashed = sha256(key);
        k[..32].copy_from_slice(&hashed);
    } else {
        k[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK_SIZE];
    let mut opad = [0x5cu8; BLOCK_SIZE];
    for i in 0..BLOCK_SIZE {
        ipad[i] ^= k[i];
        opad[i] ^= k[i];
    }

    let mut inner = Vec::with_capacity(BLOCK_SIZE + data.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(data);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(BLOCK_SIZE + 32);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    let mac = sha256(&outer);

    let mut out = String::with_capacity(64);
    for b in mac {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}
