use crate::patient::Patient;
use crate::repository_error::RepositoryError;

pub trait PatientRepository {
    fn find(&self, id: u32) -> Result<Option<Patient>, RepositoryError>;
    fn register(&mut self, patient: Patient) -> Result<(), RepositoryError>;
    fn remove(&mut self, id: u32) -> Result<Option<Patient>, RepositoryError>;
    fn update(&mut self, patient: &Patient) -> Result<(), RepositoryError>;
}
