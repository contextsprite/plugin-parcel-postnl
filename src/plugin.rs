wit_bindgen::generate!({ path: "wit", world: "connector" });

use serde_json::{Value, json};
use sprite::host::{plugins, secrets};

use crate::{TRACK, address, code, link, postcode, track};

struct Connector;

export!(Connector);

impl Guest for Connector {
    /// Nothing to bring in: this plugin only answers when asked.
    async fn run() -> Result<(), String> {
        Ok(())
    }

    async fn act(name: String, input: String) -> Result<String, String> {
        if name != "track" {
            return Err(format!("PostNL parcels has no action called {name}"));
        }
        let input: Value = serde_json::from_str(&input).map_err(|_| "the request is not JSON".to_string())?;
        let code = code(input["code"].as_str().or(input["tracking"].as_str()).unwrap_or(""))?;
        // PostNL shows a parcel only with the postcode it goes to.
        let pc = match input["postcode"].as_str().map(postcode).filter(|p| !p.is_empty()) {
            Some(pc) => pc,
            None => postcode(&secrets::get("postcode").unwrap_or_default()),
        };
        if pc.is_empty() {
            return Err("PostNL shows a parcel only with the postcode it goes to, such as 1011 AB".into());
        }
        // Tests point this at a stand-in.
        let base = secrets::get("track_url").filter(|u| !u.is_empty()).unwrap_or(TRACK.into());
        let asked = json!({ "url": address(&base, &code, &pc), "accept": "application/json" });
        let page: Value = serde_json::from_str(&plugins::call("browser".into(), "open".into(), asked.to_string()).await?)
            .map_err(|_| "the Browser plugin gave something that could not be read".to_string())?;
        let found = match page["status"].as_u64() {
            Some(200) => track(&page["json"], &code, &pc),
            Some(404) => None,
            Some(429) => return Err("PostNL says it was asked too often for now; try again in a while".into()),
            Some(403) => return Err("PostNL did not let this through; its page can still be opened by hand".into()),
            other => return Err(format!("PostNL answered {}", other.unwrap_or(0))),
        };
        let out = found.unwrap_or_else(|| {
            json!({ "tracking": code, "carrier": "PostNL", "found": false, "link": link(&code, &pc),
                    "note": "PostNL does not know this code with this postcode, or not yet: a parcel shows up once PostNL has it." })
        });
        Ok(out.to_string())
    }
}
