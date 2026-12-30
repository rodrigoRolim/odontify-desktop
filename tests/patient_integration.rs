use odontify::patient::Patient;

#[test]
fn test_patient_creation() {
    let patient =
        Patient::new(1, String::from("Maria"), 34).expect("Patient creation should succeed");

    assert_eq!(patient.get_name(), "Maria");
    assert_eq!(patient.get_age(), 34);
}

#[test]
fn test_patient_empty_name_creation() {
    // let result = Patient::new(1, String::from(""), 34);
    let result = Patient::new(1, String::from(""), 34).unwrap_err();
    //assert!(result.);
    assert_eq!(result, String::from("Patient name cannot be empty"));

    // match result {
    //     Ok(_) => panic!("Expected an error"),
    //     Err(error) => assert_eq!(error, "Patient name cannot be empty"),
    // }
}
