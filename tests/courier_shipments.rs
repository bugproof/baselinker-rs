use baselinker::requests::courier_shipments::{
    delete_courier_package::DeleteCourierPackage, get_courier_fields::GetCourierFieldsResponse,
};
use serde_json::{from_value, json};

#[test]
fn delete_courier_package_accepts_an_omitted_force_delete() {
    let request: DeleteCourierPackage = from_value(json!({
        "courier_code": "example",
        "package_number": "001234"
    }))
    .unwrap();

    assert_eq!(request.package_number.as_deref(), Some("001234"));
    assert_eq!(request.package_id, None);
    assert_eq!(request.force_delete, None);
}

#[test]
fn delete_courier_package_parses_optional_boolean_encodings() {
    for (value, expected) in [
        (json!(null), None),
        (json!(false), Some(false)),
        (json!(true), Some(true)),
        (json!(0), Some(false)),
        (json!(1), Some(true)),
        (json!("0"), Some(false)),
        (json!("1"), Some(true)),
        (json!("False"), Some(false)),
        (json!("TRUE"), Some(true)),
    ] {
        let request: DeleteCourierPackage = from_value(json!({
            "courier_code": "example",
            "package_id": 42,
            "force_delete": value
        }))
        .unwrap();

        assert_eq!(request.force_delete, expected, "force_delete = {value}");
    }
}

#[test]
fn delete_courier_package_rejects_invalid_force_delete() {
    let result = from_value::<DeleteCourierPackage>(json!({
        "courier_code": "example",
        "package_id": 42,
        "force_delete": "unknown"
    }));

    assert!(result.is_err());
}

#[test]
fn get_courier_fields_reads_optional_fields_and_package_defaults() {
    let response: GetCourierFieldsResponse = from_value(json!({
        "status": "SUCCESS",
        "multi_packages": "1",
        "fields": [
            {"id": "note", "name": "Delivery note", "type": "text"}
        ],
        "package_fields": [{
            "id": "size", "name": "Size", "type": "select",
            "options": {"s": "Small", "l": "Large"},
            "default": "s"
        }]
    }))
    .unwrap();

    assert!(response.multi_packages);
    let note = &response.fields[0];
    assert_eq!(note.field_type, "text");
    assert!(note.options.is_none());
    assert!(note.value.is_none());

    let size = &response.package_fields[0];
    assert_eq!(size.package_field_type, "select");
    assert_eq!(size.package_field_default.as_deref(), Some("s"));
    assert_eq!(size.options.as_ref().unwrap()["s"], "Small");
}

#[test]
fn get_courier_fields_rejects_invalid_multi_packages() {
    let result = from_value::<GetCourierFieldsResponse>(json!({
        "status": "SUCCESS",
        "multi_packages": 2,
        "fields": [],
        "package_fields": []
    }));

    assert!(result.is_err());
}
