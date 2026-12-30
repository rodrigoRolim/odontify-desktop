use crate::{
    patient::Patient, patient_repository::PatientRepository, repository_error::RepositoryError,
};

pub struct PatientService<R: PatientRepository> {
    // trait bound
    repository: R,
}

impl<R: PatientRepository> PatientService<R> {
    // metodos do PatientService são implementados pelo tipo generico R que satisfaz o contrato PatientRepository
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn register(&mut self, id: u32, name: String, age: u8) -> Result<(), RepositoryError> {
        let patient = Patient::new(id, name, age).map_err(RepositoryError::Validation)?;

        self.repository.register(patient)?;

        Ok(()) // () é tipo um void no javascript, mas é um tipo unitário do rust, ele possui um valor possível ()
    }
    // &self recebe um referencia imutável ao PatientService
    pub fn find(&self, id: u32) -> Result<Option<Patient>, RepositoryError> {
        self.repository.find(id)
    }

    pub fn remove(&mut self, id: u32) -> Result<Option<Patient>, RepositoryError> {
        self.repository.remove(id)
    }

    pub fn update_age(&mut self, id: u32, new_age: u8) -> Result<(), RepositoryError> {
        // if let Some(patient) = &mut self.repository.find(id)? {
        //     patient.set_age(new_age)?;
        //     self.repository.update(&patient)?;
        //     return Ok(());
        // }

        // Err(String::from(""))

        let mut patient = self.repository.find(id)?.ok_or(RepositoryError::NotFound)?;

        patient
            .set_age(new_age)
            .map_err(RepositoryError::Validation)?;

        self.repository.update(&patient)?;

        Ok(())
    }
}
