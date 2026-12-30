use crate::{
    patient::{self, Patient},
    patient_repository::PatientRepository,
    repository_error::RepositoryError,
};
use rusqlite::Connection;

pub struct SqlitePatientRepository {
    connection: Connection,
}

impl SqlitePatientRepository {
    pub fn new(connection: Connection) -> Self {
        Self { connection }
    }
}

impl PatientRepository for SqlitePatientRepository {
    fn register(&mut self, patient: Patient) -> Result<(), RepositoryError> {
        self.connection
            .execute(
                "INSERT INTO patients (id, name, age) VALUES (?1, ?2, ?3)",
                rusqlite::params![patient.get_id(), patient.get_name(), patient.get_age()],
            )
            .map_err(|error| RepositoryError::Database(error.to_string()))?;

        Ok(())
    }

    fn find(&self, id: u32) -> Result<Option<Patient>, RepositoryError> {
        // SELECT id, name, age
        // FROM patients
        // WHERE id = ?1

        let result = self.connection.query_row(
            "SELECT id, name, age FROM patients WHERE id = ?1",
            rusqlite::params![id],
            |row| {
                // Extrair campos da linha
                let id = row.get(0)?;
                let name = row.get(1)?;
                let age = row.get(2)?;

                Ok((id, name, age))
            },
        );

        match result {
            Ok((patient_id, name, age)) => {
                let patient =
                    Patient::new(patient_id, name, age).map_err(RepositoryError::Validation)?;

                Ok(Some(patient))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(RepositoryError::Database(error.to_string())),
        }
    }

    fn remove(&mut self, id: u32) -> Result<Option<Patient>, RepositoryError> {
        let Some(patient) = self.find(id)? else {
            return Ok(None);
        };

        let affected_rows = self
            .connection
            .execute("DELETE FROM patients WHERE id = ?1", [id])
            .map_err(|error| RepositoryError::Database(error.to_string()))?;

        if affected_rows > 0 {
            return Ok(Some(patient));
        }

        Ok(None)
    }

    fn update(&mut self, patient: &Patient) -> Result<(), RepositoryError> {
        let result = self
            .connection
            .execute(
                "UPDATE patients SET name = ?1, age = ?2 WHERE id = ?3",
                rusqlite::params![patient.get_name(), patient.get_age(), patient.get_id()],
            )
            .map_err(|error| RepositoryError::Database(error.to_string()))?;

        if result == 0 {
            return Err(RepositoryError::NotFound);
        }

        Ok(())
    }
}

#[cfg(test)] // esse módulo só é compilado durante os testes
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn setup() -> SqlitePatientRepository {
        let connection = Connection::open_in_memory().unwrap();

        connection
            .execute(
                "CREATE TABLE patients (
                    id INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    age INTEGER NOT NULL
                )",
                [],
            )
            .unwrap();

        SqlitePatientRepository::new(connection)
    }

    #[test]
    fn test_register_and_find_patient() {
        let mut repository = setup();

        let patient = Patient::new(1, String::from("joão"), 30).unwrap();
        let patient_id = patient.get_id();

        let registration_result = repository.register(patient.clone());

        assert!(registration_result.is_ok());

        let found_patient = repository.find(patient_id).unwrap();

        assert_eq!(found_patient, Some(patient));
    }

    #[test]
    fn test_update_patient() {
        let mut repository = setup();

        let mut patient = Patient::new(1, String::from("João"), 30).unwrap();
        let patient_id = patient.get_id();

        let registration_result = repository.register(patient.clone());

        assert!(registration_result.is_ok());

        patient.set_age(35).unwrap();

        let updated_result = repository.update(&patient);

        assert!(updated_result.is_ok());

        let updated_patient = repository.find(patient_id).unwrap();

        assert_eq!(updated_patient, Some(patient));
    }

    #[test]
    fn test_remove_patient() {
        let mut repository = setup();

        let patient = Patient::new(1, String::from("João"), 30).unwrap();
        let patient_id = patient.get_id();

        let registration_result = repository.register(patient.clone());

        assert!(registration_result.is_ok());

        let removed_patient = repository.remove(patient_id).unwrap();

        assert_eq!(removed_patient, Some(patient));

        let searched_patient = repository.find(patient_id).unwrap();

        assert!(searched_patient.is_none());
    }

    #[test]
    fn test_find_nonexistent_patient() {}
}
