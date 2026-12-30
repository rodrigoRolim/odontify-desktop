// os módulos são privadas por padrão no rust
// pub pública os modulos, struct, functions, variables etc
// A visibilidade de uma função não torna automaticamente públicos os tipos que ela utiliza.

use std::collections::HashMap;

// trait
pub trait Printable {
    fn print(&self);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patient {
    pub id: u32,
    pub name: String,
    pub age: u8,
}
impl Printable for Patient {
    fn print(&self) {
        println!("Patient: {}", self.get_name());
        println!("Age: {}", self.get_age());
    }
}

impl Patient {
    pub fn new(id: u32, name: String, age: u8) -> Result<Patient, String> {
        if name.is_empty() {
            return Err(String::from("Patient name cannot be empty"));
        }

        if age == 0 {
            return Err(String::from("Patient age cannot be zero"));
        }

        Ok(Patient { id, name, age })
    }
    pub fn get_id(&self) -> u32 {
        self.id
    }
    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn get_age(&self) -> u8 {
        self.age
    }
    pub fn set_age(&mut self, new_age: u8) -> Result<(), String> {
        if new_age == 0 {
            return Err(String::from("Patient age cannot be zero"));
        }
        self.age = new_age;
        // () semelhante a void do typescript
        Ok(())
    }
}

pub fn validate_age(age: u8) -> Result<u8, String> {
    if age == 0 {
        return Err(String::from("invalid age"));
    }

    Ok(age)
}

fn validate_name(name: String) -> Result<String, String> {
    if name.trim().is_empty() {
        return Err(String::from("Patient name cannot be empty"));
    }

    Ok(name)
}
fn validate_patient(id: u32, name: String, age: u8) -> Result<Patient, String> {
    let age: u8 = validate_age(age)?;
    let name: String = validate_name(name)?;

    Ok(Patient { id, name, age })
}
fn register_patient(
    patients: &mut HashMap<u32, Patient>,
    id: u32,
    name: String,
    age: u8,
) -> Result<(), String> {
    if patients.contains_key(&id) {
        return Err(String::from("Patient already registered"));
    }

    let patient = validate_patient(id, name, age)?;

    patients.insert(id, patient);

    Ok(())
}

fn remove_patient_hash(patients: &mut HashMap<u32, Patient>, id: u32) -> Option<Patient> {
    patients.remove(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_patient() -> Patient {
        Patient {
            id: 1,
            name: String::from("Rodrigo"),
            age: 30,
        }
    }

    #[test]
    fn test_validate_age_success() {
        let result = validate_age(30);

        assert_eq!(result, Ok(30));
    }

    #[test]
    fn test_validate_error() {
        let result = validate_age(0);

        assert!(result.is_err());
    }

    #[test]
    fn test_validate_name_success() {
        let result = validate_name(String::from("Rodrigo"));

        assert_eq!(result, Ok(String::from("Rodrigo")));
    }

    #[test]
    fn test_validate_name_error() {
        let result = validate_name(String::from(""));

        assert!(result.is_err());
    }

    #[test]
    fn test_validate_name_spaces() {
        let result = validate_name(String::from("    "));

        assert!(result.is_err());
        assert_eq!(result, Err(String::from("Patient name cannot be empty")))
    }

    #[test]
    fn test_register_patient_success() {
        let mut patients: HashMap<u32, Patient> = HashMap::new();
        let result = register_patient(&mut patients, 1, String::from("Rodrigo"), 34);

        assert!(result.is_ok());
        assert_eq!(result, Ok(()));
        assert_eq!(patients.len(), 1);
    }

    #[test]
    fn test_register_patient_already_registered() {
        let mut patients: HashMap<u32, Patient> = HashMap::new();

        register_patient(&mut patients, 1, String::from("Rodrigo"), 34).unwrap();
        let result = register_patient(&mut patients, 1, String::from("Maria"), 34);

        assert!(result.is_err());
        assert_eq!(result, Err(String::from("Patient already registered")));
        assert_eq!(patients.len(), 1);
        assert_eq!(patients.get(&1).unwrap().name, String::from("Rodrigo"))
    }

    #[test]
    fn test_remove_patient_success() {
        let mut patients: HashMap<u32, Patient> = HashMap::new();
        let patient = create_test_patient();

        patients.insert(1, patient);

        let result = remove_patient_hash(&mut patients, 1);

        assert_eq!(patients.len(), 0);
        assert_eq!(result.unwrap().id, 1)
    }

    #[test]
    fn test_remove_patient_from_empty_hash() {
        let mut patients: HashMap<u32, Patient> = HashMap::new();
        let result = remove_patient_hash(&mut patients, 1);

        assert!(result.is_none());
    }
}
