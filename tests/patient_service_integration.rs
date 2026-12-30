use odontify::in_memory_patient_repository::InMemoryPatientRepository;
use odontify::patient_service::PatientService;
use odontify::repository_error::RepositoryError;

// 1. Registrar um paciente
#[test]
fn test_patient_registration_succeed() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);
    let id: u32 = 1;
    let name: String = String::from("Rodrigo");
    let age: u8 = 18;

    let result = patient_service.register(id, name, age);

    assert!(result.is_ok());
}

#[test]
fn test_patient_registration_empty_name() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);
    let id: u32 = 1;
    let name: String = String::from("");
    let age: u8 = 19;

    let result = patient_service.register(id, name, age);

    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        RepositoryError::Validation(String::from("Patient name cannot be empty"))
    );
}

#[test]
fn test_patient_registration_invalid_age() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);
    let id: u32 = 1;
    let name: String = String::from("Rodrigo");
    let age: u8 = 0;

    let result = patient_service.register(id, name, age);

    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        RepositoryError::Validation(String::from("Patient age cannot be zero"))
    )
}

#[test]
fn test_patient_already_exist() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);
    let id: u32 = 1;
    let name: String = String::from("Rodrigo");
    // let name_2: String = String::from("Maria");
    let age: u8 = 20;

    let result = patient_service.register(id, name.clone(), age);

    assert!(result.is_ok());

    let patient = patient_service.find(id).unwrap().unwrap();
    assert_eq!(patient.get_name(), String::from("Rodrigo"));
    assert_eq!(patient.get_age(), age);

    let result = patient_service.register(id, name, age);

    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), RepositoryError::AlreadyExists)
}

#[test]
fn test_find_inexistent_patient() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);

    let result = patient_service.register(1, String::from("Rodrigo"), 35);
    assert!(result.is_ok());

    let result = patient_service.find(2).unwrap();

    assert!(result.is_none());
}

#[test]
fn test_find_existent_patient() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);

    let result = patient_service.register(1, String::from("Maria"), 23);
    assert!(result.is_ok());

    let result = patient_service.find(1).unwrap().unwrap();

    assert_eq!(result.get_id(), 1);
}

#[test]
fn test_update_age_with_zero() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);
    let id: u32 = 1;

    let result = patient_service.register(id.clone(), String::from("Rodrigo"), 45);

    assert!(result.is_ok());

    let result = patient_service.update_age(id, 0);

    assert!(result.is_err());

    let patient = patient_service.find(1).unwrap().unwrap();

    assert_eq!(patient.get_age(), 45);
}

#[test]
fn test_valid_update_age() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);
    let id: &u32 = &1;

    let result = patient_service.register(*id, String::from("Rodrigo"), 45);

    assert!(result.is_ok());

    let result = patient_service.update_age(*id, 34);
    assert!(result.is_ok());

    let patient = patient_service.find(1).unwrap().unwrap();

    assert_eq!(patient.get_age(), 34);
}

#[test]
fn test_patient_remotation() {
    let repository = InMemoryPatientRepository::new();
    let mut patient_service = PatientService::new(repository);

    let first_registered_patient = patient_service.register(1, String::from("Ronaldo"), 34);

    assert!(first_registered_patient.is_ok());

    let second_registered_patient = patient_service.register(1, String::from("Mario"), 32);

    assert!(second_registered_patient.is_err());
    assert_eq!(
        second_registered_patient.unwrap_err(),
        RepositoryError::AlreadyExists
    )
}

#[test]
fn test_update_no_recorded_patient() {
    // Patient -> Entidade e validação dos dados
    let repository = InMemoryPatientRepository::new(); // implementação em memoria do contrato de persistência PatientRepository
    let mut patient_service = PatientService::new(repository); // regras de negócio independente de implementação de armazenamento

    let patient = patient_service.update_age(999, 56);

    assert!(patient.is_err());
    assert_eq!(patient.unwrap_err(), RepositoryError::NotFound);
}
