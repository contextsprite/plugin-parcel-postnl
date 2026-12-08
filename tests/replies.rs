//! A reply shaped as PostNL sends it.

use serde_json::json;
use sprite_connector_parcel_postnl::*;

#[test]
fn a_delivered_parcel_is_read_without_personal_details() {
    let answer = json!({ "colli": { "3SYX1234": {
        "isDelivered": true, "statusPhase": { "message": " Shipment delivered " },
        "eta": { "start": "2030-01-09T09:40:00+01:00", "end": "2030-01-09T11:40:00+01:00" },
        "deliveryDate": "2030-01-09T10:02:00+01:00",
        "recipient": { "names": { "personName": "Someone" } }, "deliveryAddress": { "street": "Street 1" },
        "observations": [
            { "observationDate": "2030-01-09T08:49:35+01:00", "description": "Driver is en route" },
            { "observationDate": "2030-01-09T06:09:05+01:00", "description": "Sorted" },
            "not an event" ] } } });
    let out = track(&answer, "3SYX1234", "1011AB").unwrap();
    assert_eq!(out["delivered"], true);
    assert_eq!(out["status"], "Shipment delivered");
    assert_eq!(out["delivered_at"], "2030-01-09T10:02:00+01:00");
    assert_eq!(out["window"]["from_time"], "09:40");
    assert_eq!(out["window"]["to_time"], "11:40");
    assert_eq!(
        out["events"],
        json!([{ "time": "2030-01-09T06:09:05+01:00", "status": "Sorted" }, { "time": "2030-01-09T08:49:35+01:00", "status": "Driver is en route" }])
    );
    assert_eq!(out["updated"], "2030-01-09T08:49:35+01:00");
    assert_eq!(out["link"], "https://jouw.postnl.nl/track-and-trace/3SYX1234-NL-1011AB");
    let text = out.to_string();
    assert!(!text.contains("Someone") && !text.contains("Street"), "{text}");
}

#[test]
fn nothing_known_is_nothing() {
    assert!(track(&json!({ "colli": {} }), "X", "1011AB").is_none());
    assert!(track(&json!({}), "X", "1011AB").is_none());
}

#[test]
fn codes_postcodes_and_the_address_asked() {
    assert_eq!(code(" 3syx sl01 ").unwrap(), "3SYXSL01");
    assert!(code("3S/../x").is_err());
    assert_eq!(postcode("1011 ab"), "1011AB");
    assert_eq!(postcode("B-1000"), "");
    assert_eq!(postcode("10111A"), "");
    assert_eq!(
        address(TRACK, "3SYX1", "1011AB"),
        "https://jouw.postnl.nl/track-and-trace/api/trackAndTrace/3SYX1-NL-1011AB?language=en"
    );
}
