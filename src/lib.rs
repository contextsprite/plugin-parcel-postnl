//! Where a parcel is, from PostNL. PostNL has no open service for this,
//! so the plugin opens PostNL's own track and trace through the Browser
//! plugin. This half reads what comes back and keeps what is worth
//! saying; it is plain Rust and is tested natively. Names, addresses and
//! contact details in PostNL's answer are never passed on.

use serde_json::{Value, json};

#[cfg(target_arch = "wasm32")]
mod plugin;

pub const SOURCE: &str = "PostNL";
pub const TRACK: &str = "https://jouw.postnl.nl/track-and-trace/api/trackAndTrace/";

/// A tracking code as PostNL wants it: no spaces, upper case.
pub fn code(text: &str) -> Result<String, String> {
    let code: String = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    if code.len() < 6 || code.len() > 40 || !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("give the parcel's tracking code, the letters and digits PostNL sent".into());
    }
    Ok(code)
}

/// A Dutch postcode without its space, or nothing if it is not one.
pub fn postcode(text: &str) -> String {
    let pc: String = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase();
    let (digits, letters) = pc.split_at(pc.len().min(4));
    if pc.len() == 6 && digits.chars().all(|c| c.is_ascii_digit()) && letters.chars().all(|c| c.is_ascii_alphabetic()) {
        pc
    } else {
        String::new()
    }
}

pub fn link(code: &str, postcode: &str) -> String {
    format!("https://jouw.postnl.nl/track-and-trace/{code}-NL-{postcode}")
}

/// The address the parcel's status is read from.
pub fn address(base: &str, code: &str, postcode: &str) -> String {
    format!("{base}{code}-NL-{postcode}?language=en")
}

/// What PostNL knows of a parcel; None when it knows nothing of the code
/// with that postcode.
pub fn track(answer: &Value, code: &str, postcode: &str) -> Option<Value> {
    let colli = answer["colli"].as_object()?;
    let parcel = colli.get(code).or_else(|| colli.values().next())?;
    let mut events: Vec<&Value> = parcel["observations"]
        .as_array()
        .map(|o| o.iter().filter(|o| o.is_object()).collect())
        .unwrap_or_default();
    events.sort_by_key(|o| o["observationDate"].as_str().unwrap_or("").to_string());
    let mut out = json!({
        "tracking": code,
        "carrier": SOURCE,
        "delivered": parcel["isDelivered"].as_bool().unwrap_or(false),
        "status": parcel["statusPhase"]["message"].as_str().unwrap_or("").trim(),
        "at_pickup_point": parcel["isAtRetailLocation"].as_bool().unwrap_or(false),
        "events": events.iter().rev().take(8).rev().map(|o| json!({ "time": o["observationDate"], "status": o["description"] })).collect::<Vec<_>>(),
        "link": link(code, postcode),
        "source": SOURCE,
    });
    if let Some(at) = parcel["deliveryDate"].as_str() {
        out["delivered_at"] = json!(at);
    }
    if let Some(last) = events.last() {
        out["updated"] = last["observationDate"].clone();
    }
    if let (Some(from), Some(to)) = (parcel["eta"]["start"].as_str(), parcel["eta"]["end"].as_str()) {
        out["window"] = json!({ "from": from, "to": to });
        // For a line of text: "between 09:40 and 11:40".
        if from.len() >= 16 && to.len() >= 16 {
            out["window"]["day"] = json!(from[..10]);
            out["window"]["from_time"] = json!(from[11..16]);
            out["window"]["to_time"] = json!(to[11..16]);
        }
    }
    Some(out)
}
