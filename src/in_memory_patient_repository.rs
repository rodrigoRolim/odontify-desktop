use crate::patient::Patient;
use crate::patient_repository::PatientRepository;
use crate::repository_error::RepositoryError;

use std::collections::HashMap;

pub struct InMemoryPatientRepository {
    patients: HashMap<u32, Patient>,
}

impl InMemoryPatientRepository {
    pub fn new() -> Self {
        Self {
            patients: HashMap::new(),
        }
    }
}
impl PatientRepository for InMemoryPatientRepository {
    fn find(&self, id: u32) -> Result<Option<Patient>, RepositoryError> {
        Ok(self.patients.get(&id).cloned())
    }

    fn register(&mut self, patient: Patient) -> Result<(), RepositoryError> {
        let id = patient.get_id();

        if self.patients.contains_key(&id) {
            return Err(RepositoryError::AlreadyExists);
        }

        self.patients.insert(id, patient);

        Ok(())
    }

    fn remove(&mut self, id: u32) -> Result<Option<Patient>, RepositoryError> {
        Ok(self.patients.remove(&id))
    }

    fn update(&mut self, patient: &Patient) -> Result<(), RepositoryError> {
        let id = patient.get_id();

        let stored_patient = self
            .patients
            .get_mut(&id)
            .ok_or(RepositoryError::NotFound)?;

        *stored_patient = patient.clone();

        Ok(())
    }
}
